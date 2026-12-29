//! Acceptance of the Appli-Card (#119): the period STARCPM disk boots to `A>` and runs `DIR`.
//! The disk is third-party software, not versioned: put it in
//! `target/conformance-cache/cpu-cards/applicard/` or point `APPLICARD_DISK` at it. It is read
//! into memory, never written. Run with `--release -- --nocapture` to see the screen.

use apple2_cards::AppliCard;
use apple2_core::text_screen::{decode_char, row_address, text_screen, COLS, ROWS};
use apple2_core::{Machine, MachineConfig, Model};
use apple2_storage::disk2::Disk2Card;
use apple2_storage::image::DiskImage;
use std::path::PathBuf;

/// The text screen, interleaving aux and main memory in 80 columns.
fn screen(m: &Machine) -> Vec<String> {
    let v = &m.board().video;
    if !v.col80 {
        return text_screen(m);
    }
    (0..ROWS)
        .map(|r| {
            let base = row_address(r);
            let code = |a| decode_char(a, true, v.altcharset);
            (0..COLS as u16)
                .flat_map(|c| [code(m.peek_aux(base + c)), code(m.peek_main(base + c))])
                .collect()
        })
        .collect()
}

fn run_until(m: &mut Machine, frames: u32, done: impl Fn(&[String]) -> bool) -> bool {
    for _ in 0..frames / 10 {
        (0..10).for_each(|_| {
            m.run_frame();
        });
        if done(&screen(m)) {
            return true;
        }
    }
    false
}

fn boot(disk: Vec<u8>, slot: u8) -> Machine {
    let mut drive = Disk2Card::new();
    drive.insert_disk(0, DiskImage::from_bytes("starcpm.dsk", disk).unwrap());
    let mut m = Machine::new(MachineConfig::for_model(Model::Apple2eEnhanced));
    assert!(m.insert_card(slot, Box::new(AppliCard::new())));
    assert!(m.insert_card(6, Box::new(drive)));
    m.power_cycle();
    m
}

#[test]
fn starcpm_boots_and_lists_the_directory() {
    let path = std::env::var_os("APPLICARD_DISK")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/conformance-cache/cpu-cards/applicard/STARCPM.DSK")
        });
    let Ok(disk) = std::fs::read(&path) else {
        println!("BLOCKED: disk missing at {}", path.display());
        return;
    };

    let mut m = boot(disk, 4);
    let prompt = |s: &[String]| s.iter().any(|l| l.trim_end() == "A>");
    let up = run_until(&mut m, 3600, prompt);
    println!("{}", screen(&m).join("\n"));
    assert!(up, "no A> prompt");

    for k in b"DIR\r" {
        m.key_press(*k);
        run_until(&mut m, 20, |_| false);
    }
    let listed = run_until(&mut m, 1800, |s| {
        s.iter().any(|l| l.contains("STAR     DOC"))
    });
    println!("{}", screen(&m).join("\n"));
    assert!(listed, "DIR did not list STAR.DOC");
}
