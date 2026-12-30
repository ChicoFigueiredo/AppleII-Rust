//! Time travel in the program: `REWIND`, `STEPBACK` and `REPLAY` at the debugger (F7).

use apple2_config::card::{PrinterDestination, PrinterSpec};
use apple2_config::{Settings, SlotCardSpec};
use apple2_hostio::capture_channel;
use apple2_printer::capture::CaptureEvent;
use apple2_rewind::state_hash;
use apple2_rust_shell::backend::DefaultBackend;
use apple2_rust_shell::emu::{Command, Emulator};
use apple2_rust_shell::factory::set_thread_capture;
use apple2_rust_shell::keymap::{DbgKey, DebugKey, KeyEvent};

fn settings() -> Settings {
    let mut s = Settings::default();
    s.slots.0[6] = SlotCardSpec::Empty;
    s
}

fn emulator_with(s: Settings, program: &[u8]) -> Emulator {
    let mut e = Emulator::new(s, Box::new(DefaultBackend), 48_000).unwrap();
    for (i, b) in program.iter().enumerate() {
        e.machine.poke(0x300 + i as u16, *b);
    }
    if !program.is_empty() {
        e.machine.cpu_mut().pc = 0x300;
        e.machine.poke(0x400, 0); // the counter of PRINT_LOOP
    }
    e
}

/// 64 times: print "A", click the speaker, wait, count at $0400. Then loops at $0317.
const PRINT_LOOP: [u8; 26] = [
    0xA2, 0x00, 0xA9, 0xC1, 0x8D, 0x90, 0xC0, 0xAD, 0x30, 0xC0, 0xA0, 0x00, 0x88, 0xD0, 0xFD, 0xEE,
    0x00, 0x04, 0xE8, 0xE0, 0x40, 0xD0, 0xEB, 0x4C, 0x17, 0x03,
];

/// Waits for a key, stores it at $0501, counts at $0500.
const KEY_LOOP: [u8; 17] = [
    0xAD, 0x00, 0xC0, 0x10, 0xFB, 0x8D, 0x10, 0xC0, 0x8D, 0x01, 0x05, 0xEE, 0x00, 0x05, 0x4C, 0x00,
    0x03,
];

fn type_line(e: &mut Emulator, line: &str) {
    for c in line.chars() {
        e.apply(Command::Debug(DebugKey::Char(c)));
    }
    e.apply(Command::Debug(DebugKey::plain(DbgKey::Enter)));
}

fn said(e: &Emulator, what: &str) -> bool {
    e.debugger()
        .console
        .lines()
        .any(|l| l.iter().map(|c| c.ch).collect::<String>().contains(what))
}

fn run_until_halted(e: &mut Emulator) -> usize {
    for frame in 1..500 {
        e.run_frame();
        if e.debugger_halted() {
            return frame;
        }
    }
    panic!("the debugger never stopped");
}

fn instr(e: &Emulator) -> u64 {
    e.timeline().expect("recording").instr()
}

#[test]
fn no_history_without_the_debugger() {
    let mut e = emulator_with(settings(), &[]);
    e.run_frame();
    e.apply(Command::Key(KeyEvent::Ascii(b'A')));
    assert!(e.timeline().is_none());
    e.apply(Command::ToggleDebugger);
    assert!(e.timeline().is_some());
    e.apply(Command::ToggleDebugger);
    assert!(e.timeline().is_none());
}

#[test]
fn stepback_undoes_each_trace_exactly() {
    let mut e = emulator_with(settings(), &PRINT_LOOP);
    e.apply(Command::ToggleDebugger);
    let mut states = vec![(e.machine.cpu().pc, state_hash(&e.machine))];
    for _ in 0..6 {
        type_line(&mut e, "T");
        e.run_frame(); // as the program does: the sound so far is taken
        states.push((e.machine.cpu().pc, state_hash(&e.machine)));
    }
    e.apply(Command::Debug(DebugKey::Char(' '))); // the Space key traces too
    e.apply(Command::Step); // and the toolbar's step button
    e.run_frame();
    assert_eq!(instr(&e), 8);
    type_line(&mut e, "STEPBACK 2");
    for (pc, hash) in states.iter().rev().take(6) {
        assert_eq!(e.machine.cpu().pc, *pc);
        assert_eq!(state_hash(&e.machine), *hash);
        type_line(&mut e, "STEPBACK");
    }
    assert!(said(&e, "Back at instruction $"));
    assert!(e.debugger_halted());
}

#[test]
fn rewind_and_replay_after_running_to_a_breakpoint() {
    let mut e = emulator_with(settings(), &PRINT_LOOP);
    e.apply(Command::ToggleDebugger);
    type_line(&mut e, "BPX 317");
    type_line(&mut e, "G");
    assert!(run_until_halted(&mut e) > 3);
    let (head, hash, count) = (instr(&e), state_hash(&e.machine), e.machine.peek(0x400));
    assert_eq!(count, 0x40);
    type_line(&mut e, "REWIND 4000");
    assert_eq!(instr(&e), head - 0x4000);
    assert!(e.machine.peek(0x400) < count);
    type_line(&mut e, "REPLAY");
    assert_eq!(instr(&e), head);
    assert_eq!(state_hash(&e.machine), hash);
    // a key release while in the past does not throw the future away
    type_line(&mut e, "REWIND 100");
    e.apply(Command::Key(KeyEvent::AnyKeyDown(false)));
    e.apply(Command::MouseMove { dx: 3, dy: 1 });
    type_line(&mut e, "REPLAY");
    assert_eq!(state_hash(&e.machine), hash);
}

#[test]
fn a_key_typed_while_running_is_replayed() {
    let mut e = emulator_with(settings(), &KEY_LOOP);
    e.apply(Command::ToggleDebugger);
    let start = state_hash(&e.machine);
    type_line(&mut e, "G");
    for _ in 0..3 {
        e.run_frame();
    }
    e.apply(Command::Key(KeyEvent::Ascii(b'A')));
    for _ in 0..3 {
        e.run_frame();
    }
    e.apply(Command::ToggleDebugger); // F7 while running stops it
    run_until_halted(&mut e);
    assert_eq!(e.machine.peek(0x501), 0xC1);
    let (head, hash) = (instr(&e), state_hash(&e.machine));
    type_line(&mut e, &format!("REWIND {head:X}"));
    assert_eq!(instr(&e), 0);
    assert_eq!(state_hash(&e.machine), start);
    type_line(&mut e, "REPLAY");
    assert_eq!(state_hash(&e.machine), hash);
}

#[test]
fn a_memory_edit_can_be_stepped_back() {
    let mut e = emulator_with(settings(), &PRINT_LOOP);
    e.apply(Command::ToggleDebugger);
    type_line(&mut e, "T 3");
    run_until_halted(&mut e); // "T n" goes on frame by frame
    let hash = state_hash(&e.machine);
    type_line(&mut e, "500:AB");
    assert_eq!(e.machine.peek(0x500), 0xAB);
    type_line(&mut e, "STEPBACK");
    assert_eq!(state_hash(&e.machine), hash);
    // and the history from before the edit still works
    type_line(&mut e, "STEPBACK 3");
    assert_eq!(e.machine.cpu().pc, 0x300);
}

#[test]
fn out_of_range_and_leaving_the_debugger() {
    let mut e = emulator_with(settings(), &PRINT_LOOP);
    e.apply(Command::ToggleDebugger);
    type_line(&mut e, "T 3");
    run_until_halted(&mut e); // "T n" goes on frame by frame
    let hash = state_hash(&e.machine);
    type_line(&mut e, "REWIND 4");
    assert!(said(&e, "Out of range"));
    assert_eq!((instr(&e), state_hash(&e.machine)), (3, hash));
    // F7 twice: a new history
    e.apply(Command::ToggleDebugger);
    e.apply(Command::ToggleDebugger);
    assert_eq!(instr(&e), 0);
    type_line(&mut e, "STEPBACK");
    assert_eq!(state_hash(&e.machine), hash);
}

#[test]
fn memory_write_breakpoints_still_work_after_travelling() {
    let mut e = emulator_with(settings(), &PRINT_LOOP);
    e.apply(Command::ToggleDebugger);
    type_line(&mut e, "BPMW 400");
    // it stops before each INC $400
    for count in 0..2 {
        type_line(&mut e, "G");
        run_until_halted(&mut e);
        assert_eq!(e.machine.peek(0x400), count);
    }
    let (head, hash) = (instr(&e), state_hash(&e.machine));
    type_line(&mut e, "REWIND 300");
    assert_eq!(e.machine.peek(0x400), 0);
    type_line(&mut e, "REPLAY");
    assert_eq!((instr(&e), state_hash(&e.machine)), (head, hash));
    // back from the past, the instruction under the cursor is checked again first
    type_line(&mut e, "G");
    run_until_halted(&mut e);
    assert_eq!(instr(&e), head);
    type_line(&mut e, "G");
    run_until_halted(&mut e);
    assert_eq!(e.machine.peek(0x400), 2);
}

#[test]
fn a_replay_does_not_print_again() {
    let dir = std::env::temp_dir().join(format!("apple2-rewind-print-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Printer.txt");
    let mut s = settings();
    s.slots.0[1] = SlotCardSpec::GenericPrinter(PrinterSpec {
        filename: Some(file.clone()),
        destination: PrinterDestination::VirtualAndFile,
        ..PrinterSpec::default()
    });
    let (tx, printed) = capture_channel();
    set_thread_capture(Some(tx));
    let mut e = emulator_with(s, &PRINT_LOOP);
    set_thread_capture(None);
    e.apply(Command::ToggleDebugger);
    type_line(&mut e, "BPX 317");
    type_line(&mut e, "G");
    run_until_halted(&mut e);
    type_line(&mut e, "REWIND 8000");
    type_line(&mut e, "REPLAY");
    drop(e); // closes the jobs
    let virtual_bytes: usize = printed
        .drain()
        .iter()
        .map(|ev| match ev {
            CaptureEvent::Bytes { data, .. } => data.len(),
            _ => 0,
        })
        .sum();
    assert_eq!(virtual_bytes, 64);
    assert_eq!(std::fs::read(&file).unwrap().len(), 64);
    let _ = std::fs::remove_dir_all(dir);
}

/// The Appli-Card's Z80 runs beside the 6502: it must come back with it.
#[test]
fn a_card_with_its_own_cpu_travels_too() {
    let mut s = settings();
    s.slots.0[5] = SlotCardSpec::Module {
        id: "applicard".into(),
        options: Default::default(),
    };
    let mut e = emulator_with(s, &[]);
    for _ in 0..10 {
        e.run_frame();
    }
    e.apply(Command::ToggleDebugger);
    let start = state_hash(&e.machine);
    type_line(&mut e, "G");
    for _ in 0..20 {
        e.run_frame();
    }
    e.apply(Command::ToggleDebugger);
    run_until_halted(&mut e);
    let (head, hash) = (instr(&e), state_hash(&e.machine));
    assert_ne!(hash, start);
    type_line(&mut e, "REWIND 2000");
    assert_eq!(instr(&e), head - 0x2000);
    type_line(&mut e, "REPLAY");
    assert_eq!(state_hash(&e.machine), hash);
    type_line(&mut e, &format!("REWIND {head:X}"));
    assert_eq!(state_hash(&e.machine), start);
}

/// RamWorks III with 8 MB: the history still holds several points within its 64 MB.
#[test]
fn eight_megabytes_of_ramworks_keep_a_history() {
    let mut s = settings();
    s.aux.card = SlotCardSpec::RamWorksIII { banks: 128 };
    let mut e = emulator_with(s, &PRINT_LOOP);
    e.apply(Command::ToggleDebugger);
    let t = std::time::Instant::now();
    for _ in 0..20 {
        type_line(&mut e, "T");
    }
    eprintln!("8 MB: 20 traced checkpoints in {:?}", t.elapsed());
    type_line(&mut e, "G");
    for _ in 0..200 {
        e.run_frame();
    }
    let tl = e.timeline().unwrap();
    assert!(tl.checkpoint_count() > 2, "{}", tl.checkpoint_count());
    assert!(tl.memory_bytes() <= 64 << 20, "{}", tl.memory_bytes());
    e.apply(Command::ToggleDebugger);
    run_until_halted(&mut e);
    let head = instr(&e);
    type_line(&mut e, "REWIND 100");
    assert_eq!(instr(&e), head - 0x100);
}
