//! Second acceptance of the AD8088: ALF's own DOS 3.3 disk, whose programs drive the PROM
//! commands. MEMDISK turns the card memory into a DOS drive and MEMCOPY fills it from a floppy.
//!
//! The disk is third-party software: `target/conformance-cache/cpu-cards/rom-ad8088/` (never
//! versioned). It is read into memory, never written back. Without it the test ends as BLOCKED.

use apple2_cards::{Ad8088, Ad8088Ram};
use apple2_core::text_screen::text_screen;
use apple2_core::{Machine, MachineConfig, Model};
use apple2_storage::disk2::Disk2Card;
use apple2_storage::image::DiskImage;
use std::path::PathBuf;

const CARD_SLOT: u8 = 4;

fn text(m: &Machine) -> String {
    text_screen(m).join("\n")
}

fn settle(m: &mut Machine, frames: u32) {
    for _ in 0..frames {
        m.run_frame();
    }
}

fn type_line(m: &mut Machine, line: &str) {
    for ch in line.chars().chain(['\r']) {
        while !m.paste(&ch.to_string()) {
            m.run_frame();
        }
        settle(m, 4);
    }
}

fn step(m: &mut Machine, line: &str, expect: &str) {
    type_line(m, line);
    for _ in 0..200 {
        settle(m, 10);
        if text(m).contains(expect) {
            eprintln!("> {line}\n{}", text(m));
            return;
        }
    }
    let cpu = m.card::<Ad8088>(CARD_SLOT).unwrap().cpu();
    panic!(
        "after {line:?} no {expect:?}; 6502 at {:04X}, 8088 at {:04X}:{:04X}\n{}",
        m.cpu().pc,
        cpu.cs,
        cpu.ip,
        text(m)
    );
}

#[test]
fn alf_memdisk_and_memcopy_run_on_the_card() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/conformance-cache/cpu-cards/rom-ad8088/ALF_AD8088.dsk");
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!(
            "BLOCKED: disco ALF_AD8088.dsk ausente em {}",
            path.display()
        );
        return;
    };
    let mut m = Machine::new(MachineConfig::for_model(Model::Apple2eEnhanced));
    let card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(m.insert_card(CARD_SLOT, Box::new(card)));
    let mut disk = Disk2Card::new();
    disk.insert_disk(0, DiskImage::from_bytes("alf.dsk", bytes).unwrap());
    assert!(m.insert_card(6, Box::new(disk)));
    m.power_cycle();

    settle(&mut m, 900);
    eprintln!("{}", text(&m));
    step(&mut m, "RUN MEMDISK", "AD8088 SLOT?");
    step(&mut m, "4", "]");
    settle(&mut m, 300);
    // MEMCOPY copies the floppy (slot 6, drive 1) into the memory drive.
    step(&mut m, "HOME", "]");
    step(&mut m, "RUN MEMCOPY", "AD8088 SLOT?");
    step(&mut m, "4", "APPLE DISK SLOT");
    step(&mut m, "", "APPLE DISK DRIVE");
    step(&mut m, "", "WHICH OPERATION?");
    type_line(&mut m, "1");
    settle(&mut m, 300);
    // Save state in the middle of the copy: a blank card takes over from the saved bytes.
    let card = m.card_mut::<Ad8088>(CARD_SLOT).unwrap();
    let state = card.save();
    *card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(card.load(&state));
    settle(&mut m, 6000);
    eprintln!("{}", text(&m));

    // The files are now on the card, and DOS loads and saves them there.
    step(&mut m, "HOME", "]");
    step(&mut m, "CATALOG,S4,D1", "TEST 8088");
    step(&mut m, "", "]");
    step(&mut m, "HOME", "]");
    step(&mut m, "LOAD BENCHMARK,S4", "]");
    step(&mut m, "LIST 10", "PRINT \"2 3 \"");
    step(&mut m, "SAVE FROM CARD", "]");
    step(&mut m, "HOME", "]");
    step(&mut m, "CATALOG", "FROM CARD");
}
