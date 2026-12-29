//! `.star` save-states (#123): an Applesoft program in memory comes back, a state taken in the
//! middle of a run resumes, old `.aws.yaml` files open, broken files are refused, The Mill is in
//! the state, and a dated snapshot survives "save state on exit".

use apple2_cards::themill::Mill;
use apple2_cards::AppliCard;
use apple2_config::{Settings, SlotCardSpec};
use apple2_core::text_screen::text_screen;
use apple2_rust_shell::backend::DefaultBackend;
use apple2_rust_shell::emu::{default_state_path, Command, Emulator};
use apple2_rust_shell::state_io;
use std::path::PathBuf;

fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("apple2-rust-star-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// A //e with an empty slot 6: it goes straight to the Applesoft prompt.
fn settings() -> Settings {
    let mut s = Settings::default();
    s.machine.memory_seed = Some(1);
    s.slots.0[6] = SlotCardSpec::Empty;
    s
}

fn boot(settings: Settings) -> Emulator {
    let mut emu = Emulator::new(settings, Box::new(DefaultBackend), 48_000).unwrap();
    run(&mut emu, 200);
    emu
}

fn run(emu: &mut Emulator, frames: u32) {
    for _ in 0..frames {
        emu.run_frame();
    }
}

fn type_line(emu: &mut Emulator, line: &str) {
    emu.apply(Command::Paste(format!("{line}\r")));
    run(emu, 90);
}

fn screen(emu: &Emulator) -> String {
    text_screen(&emu.machine)
        .iter()
        // 0x7F is the blinking cursor
        .map(|l| l.trim_end_matches([' ', '\u{7f}']))
        .collect::<Vec<_>>()
        .join("\n")
        .trim_end()
        .to_string()
}

/// Clears the screen, types `line` and returns what is on it.
fn output_of(emu: &mut Emulator, line: &str) -> String {
    type_line(emu, "HOME");
    type_line(emu, line);
    screen(emu)
}

fn assert_message(emu: &Emulator, start: &str) {
    let m = emu.status().message;
    assert!(m.starts_with(start), "{m}");
}

#[test]
fn an_applesoft_program_and_its_variables_come_back() {
    let dir = temp_dir("basic");
    let path = dir.join(state_io::snapshot_name(chrono::Local::now().naive_local()));
    let mut emu = boot(settings());
    for line in [
        "NEW",
        "10 A = 42:B$ = \"APPLE\"",
        "20 FOR I = 1 TO 3:S = S + I: NEXT",
        "30 PRINT \"SUM=\";S;\" \";B$",
    ] {
        type_line(&mut emu, line);
    }
    let listing = output_of(&mut emu, "LIST");
    let ran = output_of(&mut emu, "RUN");
    assert!(ran.contains("SUM=6 APPLE"), "{ran}");

    emu.apply(Command::SaveState(path.clone()));
    assert_message(&emu, "State saved");
    assert_eq!(
        emu.status().notice,
        format!(
            "State saved: {}",
            path.file_name().unwrap().to_string_lossy()
        )
    );

    emu.apply(Command::PowerCycle);
    run(&mut emu, 200);
    assert!(!output_of(&mut emu, "LIST").contains("SUM="));

    emu.apply(Command::LoadState(path.clone()));
    assert_message(&emu, "State loaded");
    // variables first: RUN would clear them
    let vars = output_of(&mut emu, "PRINT A;\" \";B$;\" \";S");
    assert!(vars.contains("42 APPLE 6"), "{vars}");
    assert_eq!(output_of(&mut emu, "LIST"), listing);
    assert_eq!(output_of(&mut emu, "RUN"), ran);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_state_taken_in_the_middle_of_a_run_resumes() {
    let dir = temp_dir("mid");
    let path = dir.join("mid.star");
    let mut emu = boot(settings());
    for line in [
        "NEW",
        "10 FOR I = 1 TO 2000:S = S + I: NEXT",
        "20 PRINT \"DONE \";S",
    ] {
        type_line(&mut emu, line);
    }
    type_line(&mut emu, "HOME");
    type_line(&mut emu, "RUN");
    assert!(!screen(&emu).contains("DONE "), "{}", screen(&emu));
    emu.apply(Command::SaveState(path.clone()));
    let saved = emu.machine.save_state();
    run(&mut emu, 900);
    let end = screen(&emu);
    assert!(end.contains("DONE 2001000"), "{end}");

    emu.apply(Command::LoadState(path));
    assert_message(&emu, "State loaded");
    assert_eq!(emu.machine.save_state(), saved);
    run(&mut emu, 900);
    assert_eq!(screen(&emu), end);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_old_aws_yaml_file_still_opens() {
    let dir = temp_dir("aws");
    let path = dir.join("Old.aws.yaml");
    let mut emu = boot(settings());
    type_line(&mut emu, "10 PRINT \"OLD\"");
    emu.apply(Command::SaveState(path.clone()));
    let mut other = boot(settings());
    other.apply(Command::LoadState(path));
    assert_message(&other, "State loaded");
    assert!(output_of(&mut other, "LIST").contains("10  PRINT \"OLD\""));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_broken_file_is_refused_and_the_session_goes_on() {
    let dir = temp_dir("bad");
    let good = dir.join("good.star");
    let mut emu = boot(settings());
    emu.apply(Command::SaveState(good.clone()));
    let text = std::fs::read(&good).unwrap();
    let before = emu.machine.save_state();
    let cases: [(&str, &[u8]); 5] = [
        ("empty.star", b""),
        ("binary.star", &[0xff, 0x00, 0x9f, 0x92]),
        ("text.star", b"this is not a save state\n: ["),
        ("cut.star", &text[..text.len() / 3]),
        ("short.star", &text[..text.len() - 5]),
    ];
    for (name, bytes) in cases {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        emu.apply(Command::LoadState(path));
        assert_message(&emu, "Load state failed: ");
        assert!(emu.status().notice_error, "{name}");
        assert_eq!(emu.machine.save_state(), before, "{name}");
    }
    emu.apply(Command::LoadState(dir.join("missing.star")));
    assert_message(&emu, "Load state failed: ");
    assert!(output_of(&mut emu, "PRINT 6*7").contains("42"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_mill_is_part_of_the_state() {
    const SLOT: u8 = 2;
    let dir = temp_dir("mill");
    let path = dir.join("mill.star");
    let mut s = settings();
    s.slots.0[usize::from(SLOT)] = SlotCardSpec::Module {
        id: "themill".into(),
        options: Default::default(),
    };
    let mut emu = boot(s);
    // let the 6809 run: release HALT and RESET
    let mill = emu.machine.card_mut::<Mill>(SLOT).unwrap();
    mill.io_write(1, 0x80);
    mill.io_write(2, 0x80);
    run(&mut emu, 2);
    emu.apply(Command::SaveState(path.clone()));
    let saved = emu.machine.save_state();

    let mut other = boot(settings());
    other.apply(Command::LoadState(path));
    assert_message(&other, "State loaded");
    assert_eq!(other.machine.save_state(), saved);
    let a = emu.machine.card_mut::<Mill>(SLOT).unwrap();
    let (cpu, running) = (a.cpu().clone(), a.is_running());
    assert!(running);
    let b = other.machine.card_mut::<Mill>(SLOT).expect("The Mill");
    assert_eq!((b.cpu().clone(), b.is_running()), (cpu, running));
    run(&mut emu, 30);
    run(&mut other, 30);
    assert_eq!(other.machine.save_state(), emu.machine.save_state());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn save_state_on_exit_leaves_a_dated_snapshot_alone() {
    let dir = temp_dir("exit");
    let auto = dir.join("auto.aws.yaml");
    let snapshot = dir.join("Save-State-AppleRust-20261229-101500.star");
    let mut s = settings();
    s.storage.save_state_on_exit = true;
    s.storage.savestate_filename = Some(auto.clone());
    let mut emu = boot(s.clone());
    type_line(&mut emu, "10 PRINT \"ONE\"");
    // what the Save state button does with the dated name
    assert!(!state_io::note_used(&mut emu.settings, &snapshot));
    emu.apply(Command::SaveState(snapshot.clone()));
    let bytes = std::fs::read(&snapshot).unwrap();
    type_line(&mut emu, "20 PRINT \"TWO\"");
    assert_eq!(default_state_path(&emu.settings), auto);
    emu.shutdown_state();
    assert_eq!(std::fs::read(&snapshot).unwrap(), bytes);

    let mut next = Emulator::new(s, Box::new(DefaultBackend), 48_000).unwrap();
    next.startup_state();
    assert_message(&next, "State loaded");
    assert!(output_of(&mut next, "LIST").contains("TWO"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_appli_card_is_part_of_the_state() {
    const SLOT: u8 = 5;
    let dir = temp_dir("applicard");
    let path = dir.join("applicard.star");
    let mut s = settings();
    s.slots.0[usize::from(SLOT)] = SlotCardSpec::Module {
        id: "applicard".into(),
        options: Default::default(),
    };
    // its Z80 runs on its own from power on
    let mut emu = boot(s);
    emu.apply(Command::SaveState(path.clone()));
    let z80 = |e: &Emulator| {
        let card = e.machine.card::<AppliCard>(SLOT).expect("Appli-Card");
        card.cpu().save()
    };

    let mut other = boot(settings());
    other.apply(Command::LoadState(path));
    assert_message(&other, "State loaded");
    assert_eq!(z80(&other), z80(&emu));
    run(&mut emu, 30);
    run(&mut other, 30);
    assert_eq!(z80(&other), z80(&emu));
    std::fs::remove_dir_all(dir).unwrap();
}
