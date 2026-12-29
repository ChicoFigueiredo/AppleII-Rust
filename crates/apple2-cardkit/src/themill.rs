//! Stellation Two "The Mill" (6809), issue #120.

use crate::{BuildCtx, Module, OptionDesc, OptionKind, RomDesc, Slots, Unique};
use apple2_cards::themill::{Mapping, Mill};
use apple2_core::Card;

fn build(ctx: &BuildCtx) -> Result<Box<dyn Card>, String> {
    let mapping = match ctx.text("mapping") {
        "os9" => Mapping::Os9,
        _ => Mapping::Original,
    };
    let mut card = Mill::new(ctx.slot, mapping);
    if !card.set_rom(ctx.rom("socket")) {
        return Err("The Mill: the PROM must be a 2716 (2K) or a 2732 (4K)".into());
    }
    Ok(Box::new(card))
}

pub static THE_MILL: Module = Module {
    id: "themill",
    label: "The Mill (6809)",
    card_names: &["The Mill"],
    cli_names: &["themill"],
    slots: Slots::PERIPHERAL,
    unique: Unique::Machine,
    listed: true,
    options: &[OptionDesc {
        key: "mapping",
        label: "Memory map",
        kind: OptionKind::Choice {
            choices: &[("original", "Original"), ("os9", "OS-9 board")],
            default: "original",
        },
    }],
    // The socket ships empty and no PROM of the card is known.
    roms: &[RomDesc {
        key: "socket",
        name: "empty socket",
        sizes: &[0x800, 0x1000],
        bytes: &[],
        original: true,
    }],
    version: 1,
    build: Some(build),
};
