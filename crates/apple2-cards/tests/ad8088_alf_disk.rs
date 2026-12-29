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

fn alf_disk() -> Option<Vec<u8>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/conformance-cache/cpu-cards/rom-ad8088/ALF_AD8088.dsk");
    let bytes = std::fs::read(&path).ok();
    if bytes.is_none() {
        eprintln!(
            "BLOCKED: disco ALF_AD8088.dsk ausente em {}",
            path.display()
        );
    }
    bytes
}

/// An enhanced //e with the card and the ALF disk in slot 6, booted to the prompt.
fn boot(disk_image: Vec<u8>) -> Machine {
    let mut m = Machine::new(MachineConfig::for_model(Model::Apple2eEnhanced));
    let card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(m.insert_card(CARD_SLOT, Box::new(card)));
    let mut disk = Disk2Card::new();
    disk.insert_disk(0, DiskImage::from_bytes("alf.dsk", disk_image).unwrap());
    assert!(m.insert_card(6, Box::new(disk)));
    m.power_cycle();
    settle(&mut m, 900);
    eprintln!("{}", text(&m));
    m
}

/// Replaces the card by a blank one that takes over from the saved state.
fn reload_card(m: &mut Machine) {
    let card = m.card_mut::<Ad8088>(CARD_SLOT).unwrap();
    let state = card.save();
    *card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(card.load(&state));
}

#[test]
fn alf_memdisk_and_memcopy_run_on_the_card() {
    let Some(bytes) = alf_disk() else { return };
    let mut m = boot(bytes);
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
    // Save state in the middle of the copy.
    reload_card(&mut m);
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

/// `FTL` patches Applesoft so that its math runs on the card: transcendental functions are the
/// PROM's, called directly from a program in the card's RAM.
#[test]
fn alf_ftl_runs_applesoft_math_on_the_card() {
    let Some(bytes) = alf_disk() else { return };
    let mut m = boot(bytes);
    // Without FTL, Applesoft is not exact here (manual, page 2-2).
    step(&mut m, "?7^2", "49.0000001");
    step(&mut m, "RUN FTL", "AD8088 SLOT?");
    step(&mut m, "4", "]");
    settle(&mut m, 600);
    reload_card(&mut m);
    for (line, expect) in [
        ("?7^2", "49"),
        ("?LOG(10)", "2.3025850"),
        ("?EXP(1)", "2.718281"),
        ("?SIN(1)", ".84147098"),
        ("?COS(1)", ".5403023"),
        ("?ATN(1)", ".78539816"),
        ("?TAN(1)", "1.557407"),
        ("?SQR(2)", "1.4142135"),
        ("?2^10", "1024"),
        ("?1/3", ".33333333"),
    ] {
        step(&mut m, "HOME", "]");
        step(&mut m, line, expect);
        assert!(!text(&m).contains("49.0000001"), "{}", text(&m));
    }

    step(&mut m, "HOME", "]");
    step(&mut m, "LOAD TEST 8088", "]");
    settle(&mut m, 600);
    // Fewer rounds; no clock card (the program reads one in slot 4) and no printer.
    for line in ["30 N=20:X3=1000", "1910 END", "2010 W=W+1:RETURN"] {
        type_line(&mut m, line);
    }
    step(&mut m, "RUN", "PUISSANCE:");
    settle(&mut m, 300);
    let screen = text(&m);
    eprintln!("{screen}");
    assert!(!screen.contains("ERR"), "{screen}");

    step(&mut m, "HOME", "]");
    step(&mut m, "LOAD BENCHMARK", "]");
    settle(&mut m, 600);
    // Rows are joined: the screen breaks numbers at column 40.
    type_line(&mut m, "RUN");
    let listed = |m: &Machine| {
        let screen: String = text_screen(m).concat();
        let shown = screen.split("RUN").last().unwrap().replace(']', " ");
        shown
            .split_whitespace()
            .filter_map(|w| w.parse().ok())
            .collect::<Vec<u32>>()
    };
    for _ in 0..600 {
        settle(&mut m, 10);
        if listed(&m).last() == Some(&997) {
            break;
        }
    }
    settle(&mut m, 300);
    eprintln!("{}", text(&m));
    let primes: Vec<u32> = (2..1000).filter(|n| (2..*n).all(|d| n % d != 0)).collect();
    assert_eq!(listed(&m), primes, "{}", text(&m));
}
