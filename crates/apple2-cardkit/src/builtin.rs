//! AppleWin's cards (and the RAM and aux cards of the core). The frontend builds them from their
//! own `SlotCardSpec` variants; here are only the facts the screens, the command line and the
//! save-states share. Uniqueness is `CardManager.cpp:52-131` and `IsSingleInstanceCard` (:367).

use crate::module::{Module, Slots, Unique};

const fn builtin(
    id: &'static str,
    label: &'static str,
    card_names: &'static [&'static str],
    cli_names: &'static [&'static str],
    slots: Slots,
    unique: Unique,
    listed: bool,
) -> Module {
    Module {
        id,
        label,
        card_names,
        cli_names,
        slots,
        unique,
        listed,
        options: &[],
        roms: &[],
        version: 1,
        build: None,
    }
}

pub static EMPTY: Module = builtin(
    "empty",
    "Empty",
    &[],
    &["empty"],
    Slots::ANY,
    Unique::No,
    true,
);

pub static DISK2: Module = builtin(
    "diskii",
    "Disk II",
    &["Disk II"],
    &["diskii", "diskii13"],
    Slots::PERIPHERAL,
    Unique::No,
    true,
);

pub static HDD: Module = builtin(
    "hdc",
    "Hard Disk Controller",
    &["Hard Disk Controller"],
    &["hdc", "hdc-sp", "hdc-bm2", "hdc-bm4"],
    Slots::PERIPHERAL,
    Unique::No,
    true,
);

pub static PRINTER: Module = builtin(
    "parallel",
    "Printer",
    &["Generic Printer"],
    &["parallel"],
    Slots::PERIPHERAL,
    Unique::Machine,
    true,
);

pub static MOUSE: Module = builtin(
    "mouse",
    "Mouse Interface",
    &["Mouse Card"],
    &[],
    Slots::PERIPHERAL,
    Unique::Machine,
    true,
);

pub static LANGUAGE_CARD: Module = builtin(
    "languagecard",
    "Language Card",
    &[],
    &[],
    Slots::ZERO,
    Unique::No,
    true,
);

pub static SATURN: Module = builtin(
    "saturn",
    "Saturn 128K",
    &[],
    &["saturn", "saturn128"],
    Slots::ZERO.or(Slots::PERIPHERAL),
    Unique::No,
    true,
);

pub static SSC: Module = builtin(
    "ssc",
    "Super Serial Card",
    &["Super Serial Card"],
    &["ssc"],
    Slots::PERIPHERAL,
    Unique::Machine,
    true,
);

pub static FOURPLAY: Module = builtin(
    "fourplay",
    "4Play",
    &["4Play"],
    &[],
    Slots::PERIPHERAL,
    Unique::Dialog,
    true,
);

pub static SNESMAX: Module = builtin(
    "snesmax",
    "SNES MAX",
    &["SNES MAX"],
    &[],
    Slots::PERIPHERAL,
    Unique::Dialog,
    true,
);

pub static MOCKINGBOARD: Module = builtin(
    "mockingboard",
    "Mockingboard C",
    &["Mockingboard C"],
    &[],
    Slots::PERIPHERAL,
    Unique::No,
    true,
);

pub static PHASOR: Module = builtin(
    "phasor",
    "Phasor",
    &["Phasor"],
    &[],
    Slots::PERIPHERAL,
    Unique::No,
    true,
);

pub static SAM: Module = builtin(
    "sam",
    "SAM",
    &["SAM"],
    &[],
    Slots::PERIPHERAL,
    Unique::No,
    true,
);

pub static UTHERNET: Module = builtin(
    "uthernet",
    "Uthernet",
    &["Uthernet"],
    &[],
    Slots::PERIPHERAL,
    Unique::Dialog,
    true,
);

pub static UTHERNET2: Module = builtin(
    "uthernet2",
    "Uthernet II",
    &["Uthernet II"],
    &[],
    Slots::PERIPHERAL,
    Unique::Dialog,
    true,
);

pub static VIDHD: Module = builtin(
    "vidhd",
    "VidHD",
    &["VidHD"],
    &["vidhd"],
    Slots::PERIPHERAL,
    Unique::Machine,
    true,
);

pub static Z80: Module = builtin(
    "z80",
    "Z80 SoftCard",
    &["Z80 SoftCard"],
    &["z80", "softcard"],
    Slots::PERIPHERAL,
    Unique::Machine,
    true,
);

pub static COL80: Module = builtin("std80", "80 Column", &[], &[], Slots::AUX, Unique::No, true);

pub static EXT80: Module = builtin(
    "ext80",
    "Extended 80 Column",
    &[],
    &[],
    Slots::AUX,
    Unique::No,
    true,
);

pub static RAMWORKS: Module = builtin(
    "rw3",
    "RamWorks III",
    &[],
    &[],
    Slots::AUX,
    Unique::No,
    true,
);

pub static LANGUAGE_CARD_IIE: Module = builtin(
    "languagecard-iie",
    "Language Card (//e)",
    &[],
    &[],
    Slots::ZERO,
    Unique::No,
    false,
);

pub static CLOCK: Module = builtin(
    "clock",
    "Generic Clock",
    &[],
    &[],
    Slots::PERIPHERAL,
    Unique::No,
    false,
);

pub static ECHO: Module = builtin(
    "echo",
    "Echo II",
    &[],
    &[],
    Slots::PERIPHERAL,
    Unique::No,
    false,
);

pub static MEGA_AUDIO: Module = builtin(
    "megaaudio",
    "MegaAudio",
    &["MEGA Audio"],
    &["megaaudio"],
    Slots::PERIPHERAL,
    Unique::No,
    false,
);

pub static SD_MUSIC: Module = builtin(
    "sdmusic",
    "SD Music",
    &["SD Music"],
    &["sdmusic"],
    Slots::PERIPHERAL,
    Unique::No,
    false,
);

pub static BREAKPOINT: Module = builtin(
    "breakpointcard",
    "Breakpoint card",
    &["Breakpoint"],
    &["breakpointcard"],
    Slots::PERIPHERAL,
    Unique::No,
    false,
);
