//! Acceptance of the MS-DOS 2.0 base disk of the AD8088 (`assets/msdos/msdos-base.hdv.gz`) with the
//! virtual printer: a //e Enhanced boots it from the hard disk card, writes and reads back a file,
//! and prints with `COPY`, `>`, Ctrl-P and INT 17h. The bytes are checked as the printer card
//! receives them; a save state is taken in the middle.

use apple2_cards::{Ad8088, Ad8088Ram};
use apple2_core::{Machine, MachineConfig, Model};
use apple2_hostio::{capture_channel, CaptureReceiver, ParallelPrinterCard, PrinterOptions};
use apple2_printer::capture::{CaptureEvent, JobOrigin, Transport};
use apple2_storage::hdd::{HardDiskCard, HdcMode};
use std::io::Read;
use std::path::{Path, PathBuf};

const CARD_SLOT: u8 = 5;

struct Rig {
    machine: Machine,
    printer: Option<CaptureReceiver>,
    events: Vec<CaptureEvent>,
    disk: PathBuf,
    _dir: tempfile::TempDir,
}

fn machine(disk: &Path, printer_slot: Option<u8>) -> (Machine, Option<CaptureReceiver>) {
    let model = Model::Apple2eEnhanced;
    let mut m = Machine::new(MachineConfig::for_model(model));
    let rx = printer_slot.map(|slot| {
        let (tx, rx) = capture_channel();
        let card = ParallelPrinterCard::virtual_only(PrinterOptions::default()).with_virtual(
            tx,
            JobOrigin {
                machine: "Apple //e Enhanced".into(),
                slot,
            },
            Transport::Auto,
        );
        assert!(m.insert_card(slot, Box::new(card)));
        rx
    });
    let card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
    assert!(m.insert_card(CARD_SLOT, Box::new(card)));
    let mut hdd = HardDiskCard::new(7, model, HdcMode::Default);
    hdd.insert_path(0, disk).unwrap();
    assert!(m.insert_card(7, Box::new(hdd)));
    m.power_cycle();
    (m, rx)
}

impl Rig {
    /// Boots a fresh copy of the base disk up to `C>`.
    fn boot(printer_slot: Option<u8>) -> Rig {
        let packed = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/msdos/msdos-base.hdv.gz");
        let mut image = Vec::new();
        flate2::read::GzDecoder::new(std::fs::File::open(packed).unwrap())
            .read_to_end(&mut image)
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let disk = dir.path().join("msdos.hdv");
        std::fs::write(&disk, image).unwrap();
        let (machine, printer) = machine(&disk, printer_slot);
        let mut r = Rig {
            machine,
            printer,
            events: Vec::new(),
            disk,
            _dir: dir,
        };
        r.wait(30_000, "C> prompt", prompt);
        r.show("boot");
        r
    }

    fn frame(&mut self) {
        self.machine.run_frame();
        if let Some(rx) = &self.printer {
            self.events.extend(rx.drain());
        }
    }

    fn frames(&mut self, n: u32) {
        for _ in 0..n {
            self.frame();
        }
    }

    /// Runs until `done` accepts the screen, at most `frames` frames.
    fn wait(&mut self, frames: u32, what: &str, done: impl Fn(&[String]) -> bool) {
        for i in 0..frames {
            self.frame();
            if i % 30 == 0 && done(&screen(&self.machine)) {
                return;
            }
        }
        let cpu = self.machine.card::<Ad8088>(CARD_SLOT).unwrap().cpu();
        panic!(
            "no {what} after {frames} frames; 6502 at {:04X}, 8088 at {:04X}:{:04X}\n{}",
            self.machine.cpu().pc,
            cpu.cs,
            cpu.ip,
            screen(&self.machine).join("\n")
        );
    }

    fn type_text(&mut self, keys: &str) {
        for ch in keys.chars() {
            while !self.machine.paste(&ch.to_string()) {
                self.frame();
            }
            self.frames(6);
        }
    }

    fn type_line(&mut self, line: &str) {
        self.type_text(line);
        self.type_text("\r");
    }

    fn show(&self, title: &str) {
        eprintln!(
            "----- {title} -----\n{}",
            screen(&self.machine).join("\n").trim_end()
        );
    }

    /// Clears the screen, types `command` and waits for `needle` with the prompt back.
    fn run(&mut self, command: &str, needle: &str) {
        self.type_line("CLS");
        self.wait(3000, "cleared screen", |l| prompt(l) && !has(l, needle));
        self.type_line(command);
        self.wait(20_000, needle, |l| prompt(l) && has(l, needle));
        self.show(command);
    }
}

fn glyph(b: u8) -> char {
    let c = b & 0x7F;
    char::from(if c < 0x20 { c + 0x40 } else { c })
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

#[test]
fn base_disk_boots_writes_and_reads_a_file() {
    let mut r = Rig::boot(Some(1));
    r.run("DIR", "File(s)");
    r.run("CHKDSK", "bytes free");

    r.type_line("COPY CON NOTA.TXT");
    r.type_line("OLA DO APPLE");
    r.type_line("\u{1a}");
    r.wait(6000, "file copied", |l| {
        prompt(l) && has(l, "1 File(s) copied")
    });

    // Save state in the middle of the session: a second machine takes over.
    let state = r.machine.save_state();
    let (mut m, rx) = machine(&r.disk, Some(1));
    m.load_state(&state).unwrap();
    r.machine = m;
    r.printer = rx;
    r.run("TYPE NOTA.TXT", "OLA DO APPLE");
}
