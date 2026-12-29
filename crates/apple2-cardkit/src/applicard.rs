//! PCPI Appli-Card (#119): an extension AppleWin does not have.

use crate::module::{BuildCtx, Module, RomDesc, Slots, Unique};
use apple2_cards::AppliCard;
use apple2_core::Card;

fn build(ctx: &BuildCtx) -> Result<Box<dyn Card>, String> {
    let card =
        AppliCard::with_rom(ctx.rom("boot")).ok_or("PCPI Appli-Card: the ROM must be 2 KB")?;
    Ok(Box::new(card))
}

pub static APPLICARD: Module = Module {
    id: "applicard",
    label: "PCPI Appli-Card",
    card_names: &["Appli-Card"],
    cli_names: &["applicard"],
    slots: Slots::PERIPHERAL,
    unique: Unique::Machine,
    listed: true,
    options: &[],
    roms: &[RomDesc {
        key: "boot",
        name: "Applicard-v9.rom",
        sizes: &[2048],
        bytes: apple2_roms::APPLICARD,
        original: true,
    }],
    version: 1,
    build: Some(build),
};
