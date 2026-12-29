//! ALF AD8088 (`docs/cartas/ad8088.md`).

use crate::module::{BuildCtx, Module, RomDesc, Slots, Unique};
use crate::options::{OptionDesc, OptionKind};
use apple2_cards::{Ad8088, Ad8088Ram};
use apple2_core::Card;

fn build(ctx: &BuildCtx) -> Result<Box<dyn Card>, String> {
    let ram = match ctx.text("ram") {
        "2k" => Ad8088Ram::Base,
        "8k" => Ad8088Ram::Expanded,
        "ad128k" => Ad8088Ram::Ad128k,
        "ad512k" => Ad8088Ram::Ad512k,
        _ => Ad8088Ram::Plus,
    };
    let card = Ad8088::new(ctx.rom("prom"), ram).ok_or("ALF AD8088: unusable PROM size")?;
    Ok(Box::new(card))
}

pub static AD8088: Module = Module {
    id: "ad8088",
    label: "ALF AD8088",
    card_names: &["ALF AD8088"],
    cli_names: &["ad8088"],
    slots: Slots::PERIPHERAL,
    unique: Unique::Machine,
    listed: true,
    options: &[OptionDesc {
        key: "ram",
        label: "Memory",
        kind: OptionKind::Choice {
            choices: &[
                ("plus", "Plus (CP/M-86)"),
                ("2k", "2K on board"),
                ("8k", "8K on board"),
                ("ad128k", "AD128K"),
                ("ad512k", "AD512K"),
            ],
            default: "plus",
        },
    }],
    roms: &[RomDesc {
        key: "prom",
        name: "AD8088.rom",
        sizes: &[2048, 4096],
        bytes: apple2_roms::AD8088,
        original: false,
    }],
    version: 1,
    build: Some(build),
};
