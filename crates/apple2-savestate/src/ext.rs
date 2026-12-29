//! The `AppleII-Rust Extension` block.
//!
//! AppleWin's save-state has no place for everything our machine holds (the scheduler queue, the
//! cards' internal registers where the card has no AppleWin unit, the Rust-side counters...). The
//! writer therefore adds one more sub-map at the end of `Unit: Apple2`'s `State`. AppleWin's
//! loader reads only the keys it knows and logs the rest (`YamlHelper::GetMapRemainder`), so the
//! file stays loadable there; our loader uses the block to resume *exactly* where the machine was.
//!
//! The block holds the whole [`MachineState`] as JSON, deflated and hex-encoded in the same
//! `address: bytes` line format as AppleWin's memory dumps (8-digit addresses, since it can pass
//! 64K), plus the name of the card in every slot so cards AppleWin has no unit for can be recreated,
//! and, for card modules, their id and state version: the loader refuses a module it does not have.
//! The module's [`Card::save`](apple2_core::Card::save) bytes travel in the state's slots.

use crate::yaml::{Map, Writer};
use crate::Error;
use apple2_core::MachineState;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::{Read, Write};

pub const KEY: &str = "AppleII-Rust Extension";
pub const VERSION: u32 = 1;

/// Ceiling for `Length` (the deflated JSON). A real state is a few MiB (an 8 MiB RamWorks deflates
/// to well under 1 MiB); a larger value is a damaged or hostile file (AUD-C-010).
pub const MAX_COMPRESSED_LEN: u64 = 64 * 1024 * 1024;
/// Ceiling for the inflated JSON, so a small zlib stream cannot expand without bound (AUD-C-010).
pub const MAX_JSON_LEN: u64 = 256 * 1024 * 1024;
/// Bytes per `Data` line, as written by [`Writer::memory_wide`].
const BYTES_PER_LINE: u64 = 64;

/// What the block carries.
pub struct Extension {
    pub state: MachineState,
    /// `(slot, Card::name)` of every inserted card.
    pub cards: Vec<(u8, String)>,
    /// Some cards are modules: the state is useless without them.
    pub has_modules: bool,
}

pub fn write(w: &mut Writer, state: &MachineState, cards: &[(u8, String)]) -> Result<(), Error> {
    let json =
        serde_json::to_vec(state).map_err(|e| Error::Unsupported(format!("extension: {e}")))?;
    let mut z = ZlibEncoder::new(Vec::new(), Compression::new(6));
    z.write_all(&json)
        .and_then(|_| z.try_finish())
        .map_err(|e| Error::Unsupported(format!("extension: {e}")))?;
    let mut data = z
        .finish()
        .map_err(|e| Error::Unsupported(format!("extension: {e}")))?;
    let len = data.len();
    data.resize(len.div_ceil(8) * 8, 0);
    w.map(KEY, |w| {
        w.uint("Version", VERSION as u64);
        w.string("Format", "json+zlib");
        w.uint("Length", len as u64);
        w.map("Cards", |w| {
            for (slot, name) in cards {
                w.string(&slot.to_string(), name);
            }
        });
        let modules: Vec<_> = cards
            .iter()
            .filter_map(|(slot, name)| {
                let m = apple2_cardkit::by_card_name(name)?;
                m.build.map(|_| (slot, m))
            })
            .collect();
        if !modules.is_empty() {
            w.map("Modules", |w| {
                for (slot, m) in modules {
                    w.map(&slot.to_string(), |w| {
                        w.string("Id", m.id);
                        w.uint("Version", u64::from(m.version));
                    });
                }
            });
        }
        w.map("Data", |w| w.memory_wide(&data));
    });
    Ok(())
}

/// Reads the block of an `Apple2` unit state, if there is one.
pub fn read(apple2_state: Map) -> Result<Option<Extension>, Error> {
    let Some(m) = apple2_state.sub(KEY) else {
        return Ok(None);
    };
    if m.u32("Version")? != VERSION || m.string("Format")? != "json+zlib" {
        return Ok(None); // written by another version: fall back to the AppleWin units
    }
    // Refused before anything else: a state with a card this version cannot rebuild.
    let modules = m.sub("Modules");
    let has_modules = modules.is_some();
    if let Some(modules) = modules {
        for (slot, _) in modules.entries {
            let entry = modules.need_sub(slot)?;
            let id = entry.string("Id")?;
            let version = entry.u32("Version")?;
            match apple2_cardkit::find(&id) {
                Some(known) if version <= known.version => {}
                Some(known) => {
                    return Err(Error::Unsupported(format!(
                        "slot {slot}: card module '{}' was saved by a newer version (state \
                         version {version}, this program reads {})",
                        known.id, known.version
                    )))
                }
                None => {
                    return Err(Error::Unsupported(format!(
                        "slot {slot} holds the card module '{id}', which this version does not \
                         have"
                    )))
                }
            }
        }
    }
    let len = m.u64("Length")?;
    if len > MAX_COMPRESSED_LEN {
        return Err(Error::Format(format!(
            "{KEY}: Length {len} exceeds the limit of {MAX_COMPRESSED_LEN} bytes"
        )));
    }
    let data = m.need_sub("Data")?;
    // The declared length cannot exceed what the Data block can hold: the buffer is sized by the
    // lines actually present, never by the number the file claims.
    let capacity = (data.entries.len() as u64).saturating_mul(BYTES_PER_LINE);
    if len > capacity {
        return Err(Error::Format(format!(
            "{KEY}: Length {len} is larger than the Data block ({} lines)",
            data.entries.len()
        )));
    }
    let len = len as usize;
    let mut buf = vec![0u8; len.div_ceil(8) * 8];
    data.load_memory(&mut buf)?;
    buf.truncate(len);
    let mut json = Vec::new();
    ZlibDecoder::new(&buf[..])
        .take(MAX_JSON_LEN + 1)
        .read_to_end(&mut json)
        .map_err(|e| Error::Format(format!("{KEY}: {e}")))?;
    if json.len() as u64 > MAX_JSON_LEN {
        return Err(Error::Format(format!(
            "{KEY}: decompressed data exceeds the limit of {MAX_JSON_LEN} bytes"
        )));
    }
    let state: MachineState =
        serde_json::from_slice(&json).map_err(|e| Error::Format(format!("{KEY}: {e}")))?;
    let mut cards = Vec::new();
    if let Some(c) = m.sub("Cards") {
        for (k, _) in c.entries {
            if let (Ok(slot), Ok(name)) = (k.parse::<u8>(), c.string(k)) {
                cards.push((slot, name));
            }
        }
    }
    Ok(Some(Extension {
        state,
        cards,
        has_modules,
    }))
}
