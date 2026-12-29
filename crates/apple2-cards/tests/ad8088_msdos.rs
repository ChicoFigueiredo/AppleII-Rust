//! Acceptance of the AD8088 with MS-DOS 2.0 ("Reboot Camp '83"): a //e Enhanced boots the ProDOS
//! hard disk image, whose STARTUP runs `BRUN MSDOS.BRIDGE`, up to the `C>` prompt; then DIR,
//! CHKDSK, a file written and read back, Zork I under Frotz and GNU Chess, with a save state in
//! the middle.
//!
//! The image is third-party software built locally (see `docs/cartas/ad8088.md`):
//! `target/conformance-cache/cpu-cards/msdos/out/` (never versioned). The test works on a copy.
//! Without the image it ends as BLOCKED, without failing.

use apple2_cards::{Ad8088, Ad8088Ram};
use apple2_core::{Machine, MachineConfig, Model};
use apple2_storage::hdd::{HardDiskCard, HdcMode};
use std::path::{Path, PathBuf};

const CARD_SLOT: u8 = 5;

fn image() -> Option<PathBuf> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/conformance-cache/cpu-cards/msdos/out/AD8088 MSDOS.hdv");
    path.exists().then_some(path)
}

fn machine(disk: &Path) -> Machine {
    let model = Model::Apple2eEnhanced;
    let mut m = Machine::new(MachineConfig::for_model(model));
    let card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(m.insert_card(CARD_SLOT, Box::new(card)));
    let mut hdd = HardDiskCard::new(7, model, HdcMode::Default);
    hdd.insert_path(0, disk).unwrap();
    assert!(m.insert_card(7, Box::new(hdd)));
    m.power_cycle();
    m
}

fn glyph(b: u8) -> char {
    let c = b & 0x7F;
    char::from(if c < 0x20 { c + 0x40 } else { c })
}

/// The 40-column text page of the STARTUP menu.
fn menu(m: &Machine) -> Vec<String> {
    (0..24u16)
        .map(|row| {
            let base = 0x400 + (row % 8) * 0x80 + (row / 8) * 0x28;
            (0..40u16)
                .map(|col| glyph(m.peek_main(base + col)))
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

/// The 80-column text page: even columns in aux memory, odd ones in main memory.
fn screen(m: &Machine) -> Vec<String> {
    (0..24u16)
        .map(|row| {
            let base = 0x400 + (row % 8) * 0x80 + (row / 8) * 0x28;
            (0..40u16)
                .flat_map(|col| [m.peek_aux(base + col), m.peek_main(base + col)])
                .map(glyph)
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

fn text(m: &Machine) -> String {
    screen(m).join("\n")
}

fn show(m: &Machine, title: &str) {
    eprintln!("----- {title} -----\n{}", text(m).trim_end());
}

/// Runs until `done` accepts the screen, at most `frames` frames.
fn wait(m: &mut Machine, frames: u32, what: &str, done: impl Fn(&[String]) -> bool) {
    for i in 0..frames {
        m.run_frame();
        if i % 30 == 0 && done(&screen(m)) {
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

fn type_text(m: &mut Machine, keys: &str) {
    for ch in keys.chars() {
        while !m.paste(&ch.to_string()) {
            m.run_frame();
        }
        for _ in 0..6 {
            m.run_frame();
        }
    }
}

fn type_line(m: &mut Machine, line: &str) {
    type_text(m, line);
    type_text(m, "\r");
}

fn last(lines: &[String]) -> &str {
    lines
        .iter()
        .rev()
        .find(|l| !l.is_empty())
        .map_or("", String::as_str)
}

/// The last non-blank line is the DOS prompt.
fn prompt(lines: &[String]) -> bool {
    last(lines) == "C>"
}

fn has(lines: &[String], s: &str) -> bool {
    lines.iter().any(|l| l.contains(s))
}

/// Types a command and waits for `needle` with the prompt back.
fn run(m: &mut Machine, command: &str, needle: &str) {
    type_line(m, "CLS");
    wait(m, 3000, "cleared screen", |l| prompt(l) && !has(l, needle));
    type_line(m, command);
    wait(m, 20_000, needle, |l| prompt(l) && has(l, needle));
    show(m, command);
}

#[test]
fn msdos_boots_and_runs_programs() {
    let Some(source) = image() else {
        eprintln!(
            "BLOCKED: imagem AD8088 MSDOS.hdv ausente em target/conformance-cache/cpu-cards/msdos/out"
        );
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let copy = dir.path().join("msdos.hdv");
    std::fs::copy(source, &copy).unwrap();
    let mut m = machine(&copy);

    for i in 0.. {
        m.run_frame();
        if i % 30 == 0 && has(&menu(&m), "PRESS ANY KEY TO START MS-DOS") {
            break;
        }
        assert!(i < 6000, "no STARTUP menu\n{}", menu(&m).join("\n"));
    }
    eprintln!("----- menu -----\n{}", menu(&m).join("\n").trim_end());
    type_text(&mut m, " ");
    wait(&mut m, 30_000, "C> prompt", prompt);
    show(&m, "boot");

    run(&mut m, "DIR", "File(s)");
    run(&mut m, "CHKDSK", "bytes free");

    type_line(&mut m, "COPY CON NOTA.TXT");
    type_line(&mut m, "OLA DO APPLE");
    type_line(&mut m, "\u{1a}");
    wait(&mut m, 6000, "file copied", |l| {
        prompt(l) && has(l, "1 File(s) copied")
    });
    show(&m, "COPY CON");

    // Save state in the middle of the session: a second machine takes over.
    let state = m.save_state();
    drop(m);
    let mut m = machine(&copy);
    m.load_state(&state).unwrap();

    run(&mut m, "TYPE NOTA.TXT", "OLA DO APPLE");

    type_line(&mut m, "CD \\FROTZ");
    type_line(&mut m, "FROTZ ZORK1.ZIP");
    wait(&mut m, 30_000, "Zork I", |l| {
        has(l, "West of House") && last(l).starts_with('>')
    });
    show(&m, "Zork I");
    type_line(&mut m, "OPEN MAILBOX");
    wait(&mut m, 30_000, "leaflet", |l| has(l, "leaflet"));
    show(&m, "OPEN MAILBOX");
    type_line(&mut m, "QUIT");
    wait(&mut m, 30_000, "quit question", |l| {
        has(l, "Y is affirmative")
    });
    type_line(&mut m, "Y");
    for _ in 0..600 {
        m.run_frame();
    }
    // Frotz waits for a key before leaving.
    type_text(&mut m, " ");
    wait(&mut m, 6000, "prompt after Zork", prompt);
    show(&m, "after Zork");

    type_line(&mut m, "CD \\GNUCHESS");
    type_line(&mut m, "CHESS");
    wait(&mut m, 60_000, "search depth question", |l| {
        has(l, "Search depth")
    });
    type_line(&mut m, "");
    wait(&mut m, 6000, "opening book question", |l| {
        has(l, "Book [0]")
    });
    type_line(&mut m, "0");
    wait(&mut m, 30_000, "chess board", |l| has(l, "Your move is?"));
    show(&m, "GNU Chess");
    type_line(&mut m, "e2e4");
    // The reply is over when the program asks for the next move under a changed move list.
    wait(&mut m, 60_000, "computer's reply", |l| {
        has(l, "2:") && has(l, "Your move is?")
    });
    show(&m, "GNU Chess after e2e4");
}
