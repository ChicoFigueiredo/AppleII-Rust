//! [`Module`]: everything the program knows about one kind of card.

use crate::options::{OptionDesc, OptionValue, Options};
use apple2_core::{Card, Model};
use std::collections::BTreeMap;

/// Where a card can go: slots 0-7 and the //e auxiliary slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slots(u16);

impl Slots {
    const AUX_BIT: u16 = 1 << 8;
    /// Slots 1-7.
    pub const PERIPHERAL: Slots = Slots(0xFE);
    pub const ZERO: Slots = Slots(1);
    pub const AUX: Slots = Slots(Self::AUX_BIT);
    pub const ANY: Slots = Slots(0xFF | Self::AUX_BIT);

    pub const fn or(self, other: Slots) -> Slots {
        Slots(self.0 | other.0)
    }

    /// Only the slots of `list` (0-7).
    pub const fn only(list: &[u8]) -> Slots {
        let (mut bits, mut i) = (0, 0);
        while i < list.len() {
            bits |= 1 << (list[i] & 7);
            i += 1;
        }
        Slots(bits)
    }

    pub fn contains(self, slot: usize) -> bool {
        slot < 8 && self.0 & 1 << slot != 0
    }

    pub fn aux(self) -> bool {
        self.0 & Self::AUX_BIT != 0
    }
}

/// How many cards of a module a machine takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unique {
    No,
    /// One: only the slot screen enforces it (AppleWin builds duplicates).
    Dialog,
    /// One: a duplicate's slot is left empty when the machine is built.
    Machine,
}

/// A ROM of a module. The user can replace it with a file of one of `sizes`, through the option
/// [`RomDesc::option_key`]; the frontend reads the file (the core never does).
#[derive(Clone, Copy, Debug)]
pub struct RomDesc {
    /// Identifies the ROM inside the module.
    pub key: &'static str,
    /// File name of the embedded image, for the screens and the ROM report.
    pub name: &'static str,
    pub sizes: &'static [usize],
    pub bytes: &'static [u8],
    /// The card's original ROM; false for one written for this project.
    pub original: bool,
}

impl RomDesc {
    /// `rom-<key>`: the option holding the path of the replacement file.
    pub fn option_key(&self) -> String {
        format!("rom-{}", self.key)
    }
}

/// What [`Module::build`] receives.
pub struct BuildCtx<'a> {
    pub slot: u8,
    pub model: Model,
    module: &'static Module,
    /// Every declared option, validated or defaulted.
    values: BTreeMap<&'static str, OptionValue>,
    roms: &'a BTreeMap<&'static str, Vec<u8>>,
}

impl BuildCtx<'_> {
    fn value(&self, key: &str) -> &OptionValue {
        self.values
            .get(key)
            .unwrap_or_else(|| panic!("{}: option '{key}' is not declared", self.module.id))
    }

    /// Panics if `key` is not a declared `Bool` option (a bug in the module).
    pub fn bool(&self, key: &str) -> bool {
        match self.value(key) {
            OptionValue::Bool(b) => *b,
            v => panic!("{}: '{key}' is {v:?}, not a boolean", self.module.id),
        }
    }

    /// Panics if `key` is not a declared `Int` option.
    pub fn int(&self, key: &str) -> i64 {
        match self.value(key) {
            OptionValue::Int(n) => *n,
            v => panic!("{}: '{key}' is {v:?}, not an integer", self.module.id),
        }
    }

    /// A `Choice` or `Path` option. Panics if `key` is not one.
    pub fn text(&self, key: &str) -> &str {
        match self.value(key) {
            OptionValue::Text(t) => t,
            v => panic!("{}: '{key}' is {v:?}, not text", self.module.id),
        }
    }

    /// The bytes of ROM `key`: the user's replacement if there is one, else the embedded image.
    /// Panics if the module declares no such ROM.
    pub fn rom(&self, key: &str) -> &[u8] {
        match self.roms.get(key) {
            Some(r) => r,
            None => self
                .module
                .roms
                .iter()
                .find(|r| r.key == key)
                .map(|r| r.bytes)
                .unwrap_or_else(|| panic!("{}: ROM '{key}' is not declared", self.module.id)),
        }
    }
}

/// Builds a card. `Err` leaves the slot empty and shows the message.
pub type BuildFn = fn(&BuildCtx) -> Result<Box<dyn Card>, String>;

/// One kind of card.
#[derive(Debug)]
pub struct Module {
    /// Stable identifier: stored in the configuration and in save-states. Never rename.
    pub id: &'static str,
    pub label: &'static str,
    /// [`Card::name`] of the cards it builds (the first one is canonical); empty for cards that
    /// are not slot cards.
    pub card_names: &'static [&'static str],
    /// Names accepted by `-sN <name>`.
    pub cli_names: &'static [&'static str],
    pub slots: Slots,
    pub unique: Unique,
    /// Offered in the slot drop-downs.
    pub listed: bool,
    pub options: &'static [OptionDesc],
    pub roms: &'static [RomDesc],
    /// Version of the [`Card::save`] bytes; bump it when the format changes incompatibly.
    pub version: u32,
    /// `None` for AppleWin's cards, which the frontend builds itself.
    pub build: Option<BuildFn>,
}

impl Module {
    /// The declared options of `options`, validated; bad or unknown entries are reported and
    /// replaced by the default.
    fn values(
        &self,
        options: &Options,
        warnings: &mut Vec<String>,
    ) -> BTreeMap<&'static str, OptionValue> {
        for key in options.keys() {
            let known = self.options.iter().any(|d| d.key == key)
                || self.roms.iter().any(|r| r.option_key() == *key);
            if !known {
                warnings.push(format!("{}: unknown option '{key}'", self.label));
            }
        }
        self.options
            .iter()
            .map(|d| {
                let v = options.get(d.key).and_then(|v| {
                    let ok = d.accept(v);
                    if ok.is_none() {
                        warnings.push(format!(
                            "{}: invalid value for '{}', using the default",
                            self.label, d.key
                        ));
                    }
                    ok
                });
                (d.key, v.unwrap_or_else(|| d.default_value()))
            })
            .collect()
    }

    /// Builds the card for `slot`. `roms` holds the user replacements already read and checked,
    /// by [`RomDesc::key`].
    pub fn create(
        &'static self,
        slot: u8,
        model: Model,
        options: &Options,
        roms: &BTreeMap<&'static str, Vec<u8>>,
        warnings: &mut Vec<String>,
    ) -> Result<Box<dyn Card>, String> {
        let build = self
            .build
            .ok_or_else(|| format!("{}: not built by the module registry", self.label))?;
        if !self.slots.contains(usize::from(slot)) {
            return Err(format!("{}: not allowed in slot {slot}", self.label));
        }
        let ctx = BuildCtx {
            slot,
            model,
            values: self.values(options, warnings),
            module: self,
            roms,
        };
        build(&ctx)
    }
}
