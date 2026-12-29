//! Saved machines: a named configuration of model, memory, cards (with options and ROMs) and
//! disks, one TOML file each in the `machines/` directory beside the settings file in use.
//!
//! `settings.toml` stays the complete live configuration; it only records which saved machine is
//! the current one ([`Settings::current_machine`]). Everything that is not part of the machine
//! (video, sound, input, debugger, interface...) is common to all of them.

use crate::card::SlotCardSpec;
use crate::roms::RomSettings;
use crate::settings::{AuxSettings, DongleType, MachineSettings, RgbCardType, Slots};
use crate::{CardType, Settings, StoreError};
use apple2_cardkit::OptionValue;
use apple2_core::Model;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Directory of the machine files, beside the settings file.
pub const DIR_NAME: &str = "machines";
/// Longest name of a saved machine, in characters.
pub const NAME_MAX: usize = 60;

/// Hardware that lives in the common tables of the settings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Extras {
    /// Which RGB video card is installed, and how it is wired.
    pub rgb_card: RgbCardType,
    pub rgb_card_invert_bit7: bool,
    pub mac_lc_card_dlgr: bool,
    /// Copy-protection dongle in the game connector.
    pub dongle: DongleType,
    /// The SHIFT key wire (its default follows the model).
    pub shift_key_mod: bool,
    /// Size reported by the hard disks.
    pub harddisk_num_blocks: Option<u32>,
}

/// The part of [`Settings`] that belongs to a saved machine.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hardware {
    pub machine: MachineSettings,
    pub roms: RomSettings,
    pub slots: Slots,
    pub aux: AuxSettings,
    pub extras: Extras,
}

impl Hardware {
    /// What `s` would save: `-s7-empty-on-exit` leaves slot 7 empty, as in the settings file.
    pub fn of(s: &Settings) -> Hardware {
        let mut h = Hardware::live(s);
        if s.storage.slot7_empty_on_exit {
            h.slots.0[7] = SlotCardSpec::Empty;
        }
        h
    }

    /// What `s` has in force.
    fn live(s: &Settings) -> Hardware {
        Hardware {
            machine: s.machine.clone(),
            roms: s.roms.clone(),
            slots: s.slots.clone(),
            aux: s.aux.clone(),
            extras: Extras {
                rgb_card: s.video.rgb_card,
                rgb_card_invert_bit7: s.video.rgb_card_invert_bit7,
                mac_lc_card_dlgr: s.video.mac_lc_card_dlgr,
                dongle: s.joystick.dongle,
                shift_key_mod: s.joystick.shift_key_mod,
                harddisk_num_blocks: s.storage.harddisk_num_blocks,
            },
        }
    }

    /// Puts this hardware in `s`, leaving everything common alone.
    pub fn apply(&self, s: &mut Settings) {
        s.machine = self.machine.clone();
        s.roms = self.roms.clone();
        s.slots = self.slots.clone();
        s.aux = self.aux.clone();
        s.video.rgb_card = self.extras.rgb_card;
        s.video.rgb_card_invert_bit7 = self.extras.rgb_card_invert_bit7;
        s.video.mac_lc_card_dlgr = self.extras.mac_lc_card_dlgr;
        s.joystick.dongle = self.extras.dongle;
        s.joystick.shift_key_mod = self.extras.shift_key_mod;
        s.storage.harddisk_num_blocks = self.extras.harddisk_num_blocks;
    }
}

/// `base` where the live value is still the one the command line put there, else the live one.
fn keep<T: Clone + PartialEq>(live: &mut T, base: &T, overlaid: &T) {
    if *live == *overlaid {
        live.clone_from(base);
    }
}

fn keep_slot(live: &mut SlotCardSpec, base: &SlotCardSpec, overlaid: &SlotCardSpec) {
    if *live == *overlaid {
        live.clone_from(base);
        return;
    }
    // The slot changed: a disk given on the command line still does not stay by itself.
    match (live, overlaid) {
        (SlotCardSpec::Disk2 { drives, .. }, SlotCardSpec::Disk2 { drives: o, .. }) => {
            let b = match base {
                SlotCardSpec::Disk2 { drives, .. } => drives.clone(),
                _ => Default::default(),
            };
            for i in 0..drives.len() {
                keep(&mut drives[i].image, &b[i].image, &o[i].image);
                keep(&mut drives[i].connected, &b[i].connected, &o[i].connected);
            }
        }
        (SlotCardSpec::GenericHdd { images, .. }, SlotCardSpec::GenericHdd { images: o, .. }) => {
            let b = match base {
                SlotCardSpec::GenericHdd { images, .. } => images.clone(),
                _ => Default::default(),
            };
            for i in 0..images.len() {
                keep(&mut images[i], &b[i], &o[i]);
            }
        }
        _ => {}
    }
}

/// Command line options count for one run only. `base` is the configuration as loaded,
/// `overlaid` is `base` with the command line on top, `live` is what is in force now: returns
/// `live` with the machine's parts the user did not change put back as they were in `base`.
pub fn without_overrides(live: &Settings, base: &Settings, overlaid: &Settings) -> Settings {
    let mut h = Hardware::live(live);
    let b = Hardware::live(base);
    let o = Hardware::live(overlaid);
    macro_rules! keep_all {
        ($($($field:ident).+),* $(,)?) => {
            $(keep(&mut h.$($field).+, &b.$($field).+, &o.$($field).+);)*
        };
    }
    keep_all!(
        machine.model,
        machine.cpu,
        machine.refresh_rate,
        machine.speed,
        machine.clock_multiplier,
        machine.freeze_f8_rom,
        machine.no_slot_clock,
        machine.custom_rom,
        machine.custom_f8_rom,
        machine.video_rom,
        machine.memory_clear_type,
        machine.memory_seed,
        machine.boot_sector,
        roms,
        aux,
        extras.rgb_card,
        extras.rgb_card_invert_bit7,
        extras.mac_lc_card_dlgr,
        extras.dongle,
        extras.shift_key_mod,
        extras.harddisk_num_blocks,
    );
    for i in 0..8 {
        keep_slot(&mut h.slots.0[i], &b.slots.0[i], &o.slots.0[i]);
    }
    let mut out = live.clone();
    h.apply(&mut out);
    out
}

/// One saved machine, the content of one file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedMachine {
    pub name: String,
    /// The built-in machine this is (so that restoring does not repeat it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builtin: Option<Builtin>,
    /// Which built-in's tip on what to insert applies (a copy keeps it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<Builtin>,
    #[serde(flatten)]
    pub hardware: Hardware,
}

impl SavedMachine {
    pub fn new(name: impl Into<String>, hardware: Hardware) -> SavedMachine {
        SavedMachine {
            name: name.into(),
            builtin: None,
            hint: None,
            hardware,
        }
    }
}

/// The machines that come ready.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Builtin {
    Apple2e,
    RamWorks,
    SoftCard,
    AppliCard,
    Ad8088,
    Mill,
}

fn module(id: &str) -> SlotCardSpec {
    SlotCardSpec::Module {
        id: id.to_string(),
        options: Default::default(),
    }
}

impl Builtin {
    pub const ALL: [Builtin; 6] = [
        Builtin::Apple2e,
        Builtin::RamWorks,
        Builtin::SoftCard,
        Builtin::AppliCard,
        Builtin::Ad8088,
        Builtin::Mill,
    ];

    /// The hardware, with no disk in any drive: third-party disks do not come with the program.
    /// Slots are the ones each card's documents and tests use.
    pub fn hardware(self) -> Hardware {
        let mut s = Settings::default();
        // RamWorks III with 16 banks of 64K = 1 MB
        let ramworks = SlotCardSpec::RamWorksIII { banks: 16 };
        match self {
            Builtin::Apple2e => {}
            Builtin::RamWorks => s.aux.card = ramworks,
            Builtin::SoftCard => {
                s.aux.card = ramworks;
                s.slots.0[4] = SlotCardSpec::Z80;
            }
            Builtin::AppliCard => {
                s.aux.card = ramworks;
                s.slots.0[5] = module("applicard");
            }
            Builtin::Ad8088 => {
                s.slots.0[5] = module("ad8088");
                s.slots.0[7] = SlotCardSpec::new(CardType::GenericHdd);
            }
            Builtin::Mill => {
                // the demonstration uses the ][+ interrupt vector (docs/cartas/the-mill.md)
                s.machine.model = Model::Apple2Plus;
                s.reset_slot0_for_model();
                s.aux.card = SlotCardSpec::Empty;
                s.joystick.shift_key_mod = true;
                // OS-9 needs the map of its daughterboard; the demonstration wants "original"
                s.slots.0[2] = SlotCardSpec::Module {
                    id: "themill".into(),
                    options: [("mapping".to_string(), OptionValue::Text("os9".into()))].into(),
                };
            }
        }
        Hardware::of(&s)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum NameError {
    Empty,
    TooLong,
    /// Control characters.
    BadCharacter,
    Taken,
}

#[derive(Debug)]
pub enum MachineError {
    Name(NameError),
    /// The current machine cannot be deleted.
    Current,
    Store(StoreError),
}

impl std::fmt::Display for MachineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MachineError::Name(e) => write!(f, "invalid name: {e:?}"),
            MachineError::Current => write!(f, "the current machine cannot be deleted"),
            MachineError::Store(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for MachineError {}

impl From<StoreError> for MachineError {
    fn from(e: StoreError) -> Self {
        MachineError::Store(e)
    }
}

impl From<std::io::Error> for MachineError {
    fn from(e: std::io::Error) -> Self {
        MachineError::Store(e.into())
    }
}

/// A file of the machines directory; a damaged one keeps its error and is never touched.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub machine: Result<SavedMachine, String>,
}

impl Entry {
    /// What to call it: the file name when the file cannot be read.
    pub fn name(&self) -> &str {
        self.machine.as_ref().map_or(&self.id, |m| &m.name)
    }
}

/// The file name (without `.toml`) for a machine called `name`.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().flat_map(char::to_lowercase) {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-');
    let device = matches!(out, "con" | "prn" | "aux" | "nul")
        || (out.len() == 4
            && (out.starts_with("com") || out.starts_with("lpt"))
            && out.ends_with(|c: char| c.is_ascii_digit()));
    match out {
        "" => "machine".into(),
        o if device => format!("{o}-machine"),
        o => o.into(),
    }
}

/// An id that stays inside the directory.
fn safe_id(id: &str) -> bool {
    !id.is_empty() && !id.starts_with('.') && !id.contains(['/', '\\', ':'])
}

fn bad_id() -> StoreError {
    std::io::Error::from(std::io::ErrorKind::InvalidInput).into()
}

/// The machines directory.
#[derive(Clone, Debug)]
pub struct MachineStore {
    dir: PathBuf,
}

impl MachineStore {
    pub fn new(dir: impl Into<PathBuf>) -> MachineStore {
        MachineStore { dir: dir.into() }
    }

    /// The directory that goes with the settings file `settings` (so `-conf` has its own).
    pub fn beside(settings: &Path) -> MachineStore {
        MachineStore::new(settings.parent().unwrap_or(Path::new("")).join(DIR_NAME))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.toml"))
    }

    pub fn load(&self, id: &str) -> Result<SavedMachine, StoreError> {
        if !safe_id(id) {
            return Err(bad_id());
        }
        let text = std::fs::read_to_string(self.path(id))?;
        toml::from_str(&text).map_err(StoreError::Parse)
    }

    /// Writes atomically (temp file + rename).
    pub fn save(&self, id: &str, m: &SavedMachine) -> Result<(), StoreError> {
        if !safe_id(id) {
            return Err(bad_id());
        }
        let text = toml::to_string_pretty(m).map_err(StoreError::Serialize)?;
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!("{id}.toml.tmp"));
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, self.path(id))?;
        Ok(())
    }

    /// Every machine file, by name.
    pub fn list(&self) -> Vec<Entry> {
        let Ok(dir) = std::fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut out: Vec<Entry> = dir
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                if path.extension()? != "toml" {
                    return None;
                }
                let id = path.file_stem()?.to_str()?.to_string();
                let machine = self.load(&id).map_err(|e| e.to_string());
                Some(Entry { id, machine })
            })
            .collect();
        out.sort_by_cached_key(|e| (e.name().to_lowercase(), e.id.clone()));
        out
    }

    /// `name` trimmed, if a machine other than `except` may be called so.
    pub fn check_name(&self, name: &str, except: Option<&str>) -> Result<String, NameError> {
        let name = name.trim();
        if name.is_empty() {
            Err(NameError::Empty)
        } else if name.chars().count() > NAME_MAX {
            Err(NameError::TooLong)
        } else if name.chars().any(char::is_control) {
            Err(NameError::BadCharacter)
        } else if self.list().iter().any(|e| {
            Some(e.id.as_str()) != except && e.name().to_lowercase() == name.to_lowercase()
        }) {
            Err(NameError::Taken)
        } else {
            Ok(name.to_string())
        }
    }

    /// `name`, or `name 2`, `name 3`... if taken.
    pub fn free_name(&self, name: &str) -> String {
        let base: String = name.chars().take(NAME_MAX - 4).collect();
        let mut candidate = base.clone();
        let mut n = 1;
        while self.check_name(&candidate, None) == Err(NameError::Taken) {
            n += 1;
            candidate = format!("{base} {n}");
        }
        candidate
    }

    fn free_id(&self, name: &str) -> String {
        let base = slug(name);
        let mut id = base.clone();
        let mut n = 1;
        while self.path(&id).exists() {
            n += 1;
            id = format!("{base}-{n}");
        }
        id
    }

    /// Writes `m` as a new machine and returns its id.
    pub fn create(&self, mut m: SavedMachine) -> Result<String, MachineError> {
        m.name = self.check_name(&m.name, None).map_err(MachineError::Name)?;
        let id = self.free_id(&m.name);
        self.save(&id, &m)?;
        Ok(id)
    }

    /// The id (file name) stays, so the settings keep pointing at the machine.
    pub fn rename(&self, id: &str, name: &str) -> Result<(), MachineError> {
        let mut m = self.load(id)?;
        m.name = self
            .check_name(name, Some(id))
            .map_err(MachineError::Name)?;
        Ok(self.save(id, &m)?)
    }

    /// A copy of `source` (the current machine's live state may differ from its file).
    pub fn duplicate(&self, source: &SavedMachine, name: &str) -> Result<String, MachineError> {
        self.create(SavedMachine {
            name: name.to_string(),
            builtin: None,
            ..source.clone()
        })
    }

    /// Also how the user gets rid of a damaged file.
    pub fn delete(&self, id: &str, current: Option<&str>) -> Result<(), MachineError> {
        if Some(id) == current {
            return Err(MachineError::Current);
        }
        if !safe_id(id) {
            return Err(bad_id().into());
        }
        Ok(std::fs::remove_file(self.path(id))?)
    }

    /// Creates the built-in machines that are not there; `name` gives each its name.
    pub fn restore_builtins(&self, name: impl Fn(Builtin) -> String) -> Result<(), MachineError> {
        let have: Vec<Builtin> = self
            .list()
            .iter()
            .filter_map(|e| e.machine.as_ref().ok()?.builtin)
            .collect();
        for b in Builtin::ALL.into_iter().filter(|b| !have.contains(b)) {
            self.create(SavedMachine {
                name: self.free_name(&name(b)),
                builtin: Some(b),
                hint: Some(b),
                hardware: b.hardware(),
            })?;
        }
        Ok(())
    }

    /// Makes `s.current_machine` point at a machine. The first time, the configuration becomes
    /// the machine `mine` and the built-ins are created. Later, if the id is missing or its file
    /// cannot be read (an older version rewrote the settings, a damaged file...), the machine with
    /// the same hardware is taken, or a new one is made: nothing is overwritten. `true` = `s`
    /// changed and must be saved.
    pub fn adopt(
        &self,
        s: &mut Settings,
        mine: &str,
        builtin_name: impl Fn(Builtin) -> String,
    ) -> Result<bool, MachineError> {
        let first = !self.dir.is_dir();
        let readable = |id| self.load(id).is_ok();
        if !first && s.current_machine.as_deref().is_some_and(readable) {
            return Ok(false);
        }
        let hardware = Hardware::of(s);
        let same = self
            .list()
            .into_iter()
            .find(|e| e.machine.as_ref().is_ok_and(|m| m.hardware == hardware));
        let id = match same {
            Some(e) => e.id,
            None => self.create(SavedMachine::new(self.free_name(mine), hardware))?,
        };
        s.current_machine = Some(id);
        if first {
            self.restore_builtins(builtin_name)?;
        }
        Ok(true)
    }

    /// Writes the live configuration into its machine. A missing or damaged file is left alone.
    pub fn sync(&self, live: &Settings) -> Result<(), StoreError> {
        let Some(id) = live.current_machine.as_deref() else {
            return Ok(());
        };
        let Ok(mut m) = self.load(id) else {
            return Ok(());
        };
        let hardware = Hardware::of(live);
        if m.hardware != hardware {
            m.hardware = hardware;
            self.save(id, &m)?;
        }
        Ok(())
    }

    /// The live configuration with machine `id` in force; `live` is kept in its own machine first.
    pub fn switch(&self, live: &Settings, id: &str) -> Result<Settings, StoreError> {
        if live.current_machine.as_deref() == Some(id) {
            return Ok(live.clone());
        }
        let target = self.load(id)?;
        self.sync(live)?;
        let mut s = live.clone();
        target.hardware.apply(&mut s);
        s.current_machine = Some(id.to_string());
        Ok(s)
    }
}

#[cfg(test)]
mod tests;
