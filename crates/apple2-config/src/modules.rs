//! Card modules in the settings: the user ROM files of a [`SlotCardSpec::Module`]
//! (the core never opens files, ADR 0002).
//!
//! [`SlotCardSpec::Module`]: crate::SlotCardSpec::Module

use crate::roms::{load_rom_file, RomInfo, RomRole, SizeRule};
use apple2_cardkit::{Module, OptionValue, Options};
use std::collections::BTreeMap;
use std::path::Path;

/// The ROMs of one module card.
#[derive(Debug, Default)]
pub struct ModuleRoms {
    /// Replacements read and accepted, by [`apple2_cardkit::RomDesc::key`].
    pub replaced: BTreeMap<&'static str, Vec<u8>>,
    /// Provenance of every ROM of the card (replaced or embedded).
    pub report: Vec<RomInfo>,
    /// Replacements that could not be used: the embedded ROM stays.
    pub warnings: Vec<String>,
}

/// Reads the replacement files named in `options`. A missing or wrong-sized file falls back to the
/// embedded ROM with a warning, as for the system ROMs ([`crate::roms`]).
pub fn module_roms(module: &Module, slot: u8, options: &Options) -> ModuleRoms {
    let mut out = ModuleRoms::default();
    let role = RomRole::Slot(slot);
    for rom in module.roms {
        let path = match options.get(&rom.option_key()) {
            Some(OptionValue::Text(p)) if !p.is_empty() => Some(Path::new(p)),
            _ => None,
        };
        let loaded =
            path.map(|p| load_rom_file(role, p, SizeRule::Exact(rom.sizes)).map(|l| (p, l.bytes)));
        out.report.push(match loaded {
            Some(Ok((p, bytes))) => {
                let info = RomInfo::file(role, p, &bytes);
                out.replaced.insert(rom.key, bytes);
                info
            }
            Some(Err(e)) => {
                let why = format!("{e}; using the embedded {}", rom.name);
                out.warnings.push(why.clone());
                let mut info = RomInfo::embedded(role, rom.name, rom.bytes);
                info.fallback = Some(why);
                info
            }
            None => RomInfo::embedded(role, rom.name, rom.bytes),
        });
    }
    out
}
