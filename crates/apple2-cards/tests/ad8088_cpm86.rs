//! Acceptance of the AD8088 with CP/M-86: a //e Enhanced boots the ProDOS hard disk image, whose
//! STARTUP runs `PR#3` and `BRUN CPM86`, up to the CP/M-86 prompt and a `DIR`.
//!
//! The image is third-party software: `target/conformance-cache/cpu-cards/ad8088/` (never
//! versioned). The test works on a copy. Without the image it ends as BLOCKED, without failing.

use apple2_cards::{Ad8088, Ad8088Ram};
use apple2_core::{Machine, MachineConfig, Model};
use apple2_storage::hdd::{HardDiskCard, HdcMode};
use std::path::PathBuf;

const CARD_SLOT: u8 = 5;

fn image() -> Option<PathBuf> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/conformance-cache/cpu-cards/ad8088/AD8088.CPM86.2mg");
    path.exists().then_some(path)
}

/// The 80-column text page: even columns in aux memory, odd ones in main memory.
fn screen(m: &Machine) -> Vec<String> {
    (0..24u16)
        .map(|row| {
            let base = 0x400 + (row % 8) * 0x80 + (row / 8) * 0x28;
            (0..40u16)
                .flat_map(|col| [m.peek_aux(base + col), m.peek_main(base + col)])
                .map(|b| {
                    let c = b & 0x7F;
                    char::from(if c < 0x20 { c + 0x40 } else { c })
                })
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

fn text(m: &Machine) -> String {
    screen(m).join("\n")
}

/// Runs until `done` accepts the screen, at most `frames` frames.
fn wait(m: &mut Machine, frames: u32, what: &str, done: impl Fn(&[String]) -> bool) {
    for i in 0..frames {
        m.run_frame();
        if i % 10 == 0 && done(&screen(m)) {
            return;
        }
    }
    let cpu = m.card::<Ad8088>(CARD_SLOT).unwrap().cpu();
    panic!(
        "no {what} after {frames} frames; 6502 at {:04X}, 8088 at {:04X}:{:04X}\n{}",
        m.cpu().pc,
        cpu.cs,
        cpu.ip,
        text(m)
    );
}

fn type_line(m: &mut Machine, line: &str) {
    for ch in line.chars().chain(['\r']) {
        while !m.paste(&ch.to_string()) {
            m.run_frame();
        }
        for _ in 0..6 {
            m.run_frame();
        }
    }
}

/// The last non-blank line is a CP/M prompt.
fn prompt(lines: &[String]) -> bool {
    lines
        .iter()
        .rev()
        .find(|l| !l.is_empty())
        .is_some_and(|l| matches!(l.as_str(), "A>" | "C>"))
}

#[test]
fn cpm86_boots_to_the_prompt_and_runs_dir() {
    let Some(source) = image() else {
        eprintln!(
            "BLOCKED: imagem AD8088.CPM86.2mg ausente em target/conformance-cache/cpu-cards/ad8088"
        );
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("cpm86.2mg");
    std::fs::copy(source, &copy).unwrap();

    let model = Model::Apple2eEnhanced;
    let mut m = Machine::new(MachineConfig::for_model(model));
    let card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(m.insert_card(CARD_SLOT, Box::new(card)));
    let mut hdd = HardDiskCard::new(7, model, HdcMode::Default);
    hdd.insert_path(0, &copy).unwrap();
    assert!(m.insert_card(7, Box::new(hdd)));
    m.power_cycle();

    wait(&mut m, 6000, "CP/M-86 prompt", prompt);
    eprintln!("{}", text(&m));

    // Save state in the middle of the session: a blank card takes over from the saved bytes.
    let card = m.card_mut::<Ad8088>(CARD_SLOT).unwrap();
    let state = card.save();
    *card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(card.load(&state));

    type_line(&mut m, "DIR");
    wait(&mut m, 3000, "directory", |lines| {
        prompt(lines) && lines.iter().any(|l| l.contains("CMD"))
    });
    eprintln!("{}", text(&m));
    type_line(&mut m, "HELP DIR");
    wait(&mut m, 3000, "output of HELP.CMD", |lines| {
        lines.iter().any(|l| l.contains("Press ENTER"))
    });
    eprintln!("{}", text(&m));
}
