//! Acceptance of The Mill (issue #120) with the discs of the period. They are third-party software
//! and never enter the repository: put `Stellation The Mill Disk.po`, `Stellation The Mill OS9.po`
//! and `Stellation The Mill Excel Flex 9.po` in `target/conformance-cache/cpu-cards/mill/`.
//! Without them each test ends as BLOCKED (message on stderr, no failure). The discs are copied
//! to a temporary directory first. Run with
//! `cargo test --release -p apple2-rust --test themill_aceite` (skipped in debug builds).
//!
//! All three run on an Apple II+ with a Language Card and The Mill in slot 2: the demo takes the
//! II+ IRQ vector (`$40FA`) as the 6809 reset vector.

use apple2_cardkit::OptionValue;
use apple2_cards::themill::Mill;
use apple2_config::{Settings, SlotCardSpec};
use apple2_core::text_screen::text_screen;
use apple2_core::Model;
use apple2_rust_shell::backend::DefaultBackend;
use apple2_rust_shell::emu::{Command, Emulator};
use apple2_rust_shell::keymap::KeyEvent;
use std::path::{Path, PathBuf};

const SLOT: u8 = 2;

fn disc(name: &str) -> Option<PathBuf> {
    if cfg!(debug_assertions) {
        eprintln!("BLOCKED: debug build, run with --release");
        return None;
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/conformance-cache/cpu-cards/mill")
        .join(name);
    if !src.exists() {
        eprintln!("BLOCKED: {} is missing", src.display());
        return None;
    }
    let dir = std::env::temp_dir().join(format!("themill-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join(name);
    std::fs::copy(&src, &copy).unwrap();
    let mut perms = std::fs::metadata(&copy).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(false);
    std::fs::set_permissions(&copy, perms).unwrap();
    Some(copy)
}

struct Session {
    emu: Emulator,
    settings: Settings,
}

fn settings(mapping: &str) -> Settings {
    let mut s = Settings::default();
    s.machine.model = Model::Apple2Plus;
    s.machine.memory_seed = Some(1);
    s.slots.0[0] = SlotCardSpec::LanguageCard;
    s.slots.0[usize::from(SLOT)] = SlotCardSpec::Module {
        id: "themill".into(),
        options: [("mapping".to_string(), OptionValue::Text(mapping.into()))].into(),
    };
    s
}

impl Session {
    fn boot(disk: &Path, mapping: &str) -> Session {
        let settings = settings(mapping);
        let mut emu = Emulator::new(settings.clone(), Box::new(DefaultBackend), 48_000).unwrap();
        emu.apply(Command::InsertDisk {
            drive: 0,
            path: disk.into(),
            read_only: false,
        });
        emu.apply(Command::PowerCycle);
        Session { emu, settings }
    }

    fn run(&mut self, frames: u32) {
        for _ in 0..frames {
            self.emu.run_frame();
        }
    }

    fn screen(&self) -> String {
        text_screen(&self.emu.machine).join("\n")
    }

    fn wait(&mut self, text: &str) {
        for _ in 0..360 {
            if self.screen().contains(text) {
                return;
            }
            self.run(10);
        }
        panic!("{text:?} never showed up:\n{}", self.screen());
    }

    fn line(&mut self, text: &str) {
        for c in text.bytes().chain(*b"\r") {
            self.emu.apply(Command::Key(KeyEvent::Ascii(c)));
            self.run(8);
        }
    }

    fn mill(&mut self) -> &mut Mill {
        self.emu.machine.card_mut::<Mill>(SLOT).unwrap()
    }

    /// Saves the machine to `path` and returns a new emulator that loaded it.
    fn resume(&mut self, path: &Path) -> Session {
        self.emu.apply(Command::SaveState(path.into()));
        let mut emu =
            Emulator::new(self.settings.clone(), Box::new(DefaultBackend), 48_000).unwrap();
        emu.apply(Command::LoadState(path.into()));
        let message = emu.status().message.clone();
        assert!(message.starts_with("State loaded"), "{message}");
        Session {
            emu,
            settings: self.settings.clone(),
        }
    }

    fn memory(&self) -> Vec<u8> {
        (0..0xC000).map(|a| self.emu.machine.peek(a)).collect()
    }
}

fn start_demo(disk: &Path) -> Session {
    let mut s = Session::boot(disk, "original");
    s.run(600);
    s.line("-DEMO1");
    s.wait("HIT CR TO START 6809");
    s.line("");
    s.wait("THIS IS FROM THE 6809");
    s.wait("HIT CR");
    s
}

#[test]
fn demo1_counts_and_resumes_from_a_save_state() {
    let Some(disk) = disc("Stellation The Mill Disk.po") else {
        return;
    };
    let mut a = start_demo(&disk);
    a.wait("6809 COUNTING");
    let before = a.screen();
    a.run(60);
    assert_ne!(a.screen(), before, "the counter runs:\n{before}");
    let mut b = a.resume(&disk.with_extension("yaml"));
    assert_eq!(a.mill().cpu(), b.mill().cpu());
    a.run(120);
    b.run(120);
    assert!(a.memory() == b.memory(), "same RAM after the resume");
    assert_eq!(a.mill().cpu(), b.mill().cpu());
    eprintln!("{}", b.screen());
}

#[test]
fn os9_boots_runs_commands_and_basic09() {
    let Some(disk) = disc("Stellation The Mill OS9.po") else {
        return;
    };
    let mut s = Session::boot(&disk, "os9");
    s.wait("OS9:");
    s.line("MDIR");
    s.wait("MODULE DIRECTORY");
    s.line("BUILD /D0/MILLTEST");
    s.wait("?");
    s.line("HELLO FROM THE MILL");
    s.line("");
    s.wait("OS9:");
    s.line("LIST /D0/MILLTEST");
    s.run(600);
    assert!(
        s.screen().contains("\nHELLO FROM THE MILL"),
        "{}",
        s.screen()
    );
    s.line("CHX /D0/CMDS");
    s.run(600);
    s.line("BASIC09");
    s.wait("B:");
    for l in ["E T", " FOR I=1 TO 5", " PRINT I,I*I", " NEXT I", "Q"] {
        s.line(l);
        s.run(200);
    }
    let mut s = s.resume(&disk.with_extension("yaml"));
    s.line("RUN");
    s.wait("25.");
    eprintln!("{}", s.screen());
}

/// The "Excel Flex 9" disc is for another 6809 board (ESD Excel-9): it writes 1 to `$C0nA` and
/// wants bits 0-2 of the status to read 001, which The Mill's addressable latch cannot do
/// (a write of `$01` has D7 = 0 and only clears bit 2).
#[test]
fn excel_flex_9_is_for_another_board() {
    let Some(disk) = disc("Stellation The Mill Excel Flex 9.po") else {
        return;
    };
    let mut s = Session::boot(&disk, "original");
    s.wait("CAN'T FIND EXCEL-9 BOARD");
}
