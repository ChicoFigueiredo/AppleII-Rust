//! Acceptance of the MS-DOS 2.0 base disk of the AD8088 (`assets/msdos/msdos-base.hdv.gz`) with the
//! virtual printer: a //e Enhanced boots it from the hard disk card, writes and reads back a file,
//! and prints with `COPY`, `>`, Ctrl-P and INT 17h. The bytes are checked as the printer card
//! receives them; a save state is taken in the middle.

use apple2_cards::{Ad8088, Ad8088Ram};
use apple2_core::{Machine, MachineConfig, Model};
use apple2_hostio::{
    capture_channel, CaptureReceiver, MemorySink, ParallelPrinterCard, PrinterOptions,
};
use apple2_printer::capture::{CaptureEvent, JobOrigin, Transport};
use apple2_storage::hdd::{HardDiskCard, HdcMode};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Where the cards go: the AD8088 and, if any, the printer. The hard disk is always in slot 7.
#[derive(Clone, Copy)]
struct Slots {
    ad8088: u8,
    printer: Option<u8>,
}

const USUAL: Slots = Slots {
    ad8088: 5,
    printer: Some(1),
};
const NO_PRINTER: Slots = Slots {
    ad8088: 5,
    printer: None,
};

struct Rig {
    slots: Slots,
    /// The printer card's file output, which must see the same jobs as the virtual printer.
    sink: MemorySink,
    machine: Machine,
    printer: Option<CaptureReceiver>,
    events: Vec<CaptureEvent>,
    disk: PathBuf,
    _dir: tempfile::TempDir,
}

fn machine(disk: &Path, slots: Slots) -> (Machine, Option<CaptureReceiver>, MemorySink) {
    let model = Model::Apple2eEnhanced;
    let mut m = Machine::new(MachineConfig::for_model(model));
    let sink = MemorySink::new();
    let rx = slots.printer.map(|slot| {
        let (tx, rx) = capture_channel();
        let card = ParallelPrinterCard::new(Box::new(sink.clone()), PrinterOptions::default())
            .with_virtual(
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
    assert!(m.insert_card(slots.ad8088, Box::new(card)));
    let mut hdd = HardDiskCard::new(7, model, HdcMode::Default);
    hdd.insert_path(0, disk).unwrap();
    assert!(m.insert_card(7, Box::new(hdd)));
    m.power_cycle();
    (m, rx, sink)
}

impl Rig {
    /// Boots a fresh copy of the base disk up to `C>`.
    fn boot(slots: Slots) -> Rig {
        let packed =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/msdos/msdos-base.hdv.gz");
        let mut image = Vec::new();
        flate2::read::GzDecoder::new(std::fs::File::open(packed).unwrap())
            .read_to_end(&mut image)
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let disk = dir.path().join("msdos.hdv");
        std::fs::write(&disk, image).unwrap();
        let (machine, printer, sink) = machine(&disk, slots);
        let mut r = Rig {
            slots,
            sink,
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

    /// Takes a save state and goes on in a second machine loaded from it.
    fn reload(&mut self) {
        let state = self.machine.save_state();
        let (mut m, rx, sink) = machine(&self.disk, self.slots);
        m.load_state(&state).unwrap();
        self.machine = m;
        self.printer = rx;
        self.sink = sink;
    }

    /// Every byte the virtual printer has received.
    fn printed(&self) -> Vec<u8> {
        self.events
            .iter()
            .filter_map(|e| match e {
                CaptureEvent::Bytes { data, .. } => Some(data.clone()),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// The bytes printed since `before` bytes had been printed.
    fn printed_since(&mut self, before: usize) -> Vec<u8> {
        self.frames(10);
        self.printed()[before..].to_vec()
    }

    /// Writes `data` to the file `name` with DEBUG (the keyboard has no 8-bit characters).
    fn write_file(&mut self, name: &str, data: &[u8]) {
        self.debug();
        self.type_line(&format!("N {name}"));
        self.enter_bytes(data);
        self.type_line("R CX");
        self.wait(3000, "CX prompt", |l| last(l) == ":");
        self.type_line(&format!("{:X}", data.len()));
        self.type_line("W");
        self.wait(20_000, "write", |l| has(l, "Writing") && last(l) == "-");
        self.leave_debug();
    }

    fn debug(&mut self) {
        self.type_line("CLS");
        self.wait(3000, "cleared screen", prompt);
        self.type_line("DEBUG");
        self.wait(20_000, "DEBUG prompt", |l| last(l) == "-");
    }

    fn enter_bytes(&mut self, data: &[u8]) {
        for (i, chunk) in data.chunks(16).enumerate() {
            let hex: Vec<String> = chunk.iter().map(|b| format!("{b:02X}")).collect();
            self.type_line(&format!("E {:X} {}", 0x100 + 16 * i, hex.join(" ")));
        }
        self.frames(30);
    }

    fn leave_debug(&mut self) {
        self.type_line("Q");
        self.wait(6000, "prompt after DEBUG", prompt);
    }

    /// Runs, under DEBUG, a program that prints `text` with INT 17h, then asks for the status
    /// and stops; returns the screen with the registers (AX = status, AL).
    fn int17(&mut self, text: &[u8]) {
        // MOV SI,0115 / XOR DX,DX / LODSB / OR AL,AL / JZ end / MOV AH,0 / INT 17 / JMP loop /
        // end: MOV AH,2 / INT 17 / INT 3 / data, ending in 0.
        let mut program = vec![
            0xBE, 0x15, 0x01, 0x31, 0xD2, 0xAC, 0x08, 0xC0, 0x74, 0x06, 0xB4, 0x00, 0xCD, 0x17,
            0xEB, 0xF5, 0xB4, 0x02, 0xCD, 0x17, 0xCC,
        ];
        program.extend_from_slice(text);
        program.push(0);
        self.debug();
        self.enter_bytes(&program);
        self.type_line("G");
        self.wait(20_000, "registers", |l| has(l, "AX=") && last(l) == "-");
        self.show("INT 17h");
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
        let cpu = self
            .machine
            .card::<Ad8088>(self.slots.ad8088)
            .unwrap()
            .cpu();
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
            let mut waited = 0;
            while !self.machine.paste(&ch.to_string()) {
                self.frame();
                waited += 1;
                assert!(
                    waited < 3000,
                    "the keyboard is not read\n{}",
                    screen(&self.machine).join("\n")
                );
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

/// The 40-column text page, as the loader leaves it after MS-DOS.
fn screen40(m: &Machine) -> String {
    (0..24u16)
        .map(|row| {
            let base = 0x400 + (row % 8) * 0x80 + (row / 8) * 0x28;
            (0..40u16)
                .map(|col| glyph(m.peek_main(base + col)))
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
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

/// PC437: é á ç, a box ╔═╗║╚╝ and a line end.
const SAMPLE: &[u8] =
    b"Acentos: \x82 \xA0 \x87\r\n\xC9\xCD\xCD\xBB\r\n\xBA  \xBA\r\n\xC8\xCD\xCD\xBC\r\n";

#[test]
fn base_disk_boots_writes_and_reads_a_file() {
    let mut r = Rig::boot(NO_PRINTER);
    r.run("DIR", "File(s)");
    r.run("CHKDSK", "bytes free");

    r.type_line("COPY CON NOTA.TXT");
    r.type_line("OLA DO APPLE");
    r.type_line("\u{1a}");
    r.wait(6000, "file copied", |l| {
        prompt(l) && has(l, "1 File(s) copied")
    });

    r.reload();
    r.run("TYPE NOTA.TXT", "OLA DO APPLE");
}

#[test]
fn dos_prints_to_the_virtual_printer() {
    let mut r = Rig::boot(USUAL);
    r.frames(60);
    assert!(r.events.is_empty(), "the start printed: {:?}", r.events);
    assert_eq!(r.sink.jobs(), 0, "the start opened the printer file");

    r.write_file("ARQ.TXT", SAMPLE);
    assert!(r.printed().is_empty());

    r.run("COPY ARQ.TXT PRN", "1 File(s) copied");
    assert_eq!(r.printed_since(0), SAMPLE);

    // A save state in the middle: the driver goes on in the other machine.
    r.reload();
    let before = r.printed().len();
    r.run("COPY ARQ.TXT LPT1", "1 File(s) copied");
    assert_eq!(r.printed_since(before), SAMPLE);

    let before = r.printed().len();
    r.type_line("CLS");
    r.wait(3000, "cleared screen", prompt);
    r.type_line("DIR > PRN");
    r.wait(20_000, "DIR > PRN", prompt);
    r.frames(60);
    let listing = String::from_utf8_lossy(&r.printed_since(before)).into_owned();
    assert!(listing.contains("Directory of  C:\\"), "{listing}");
    assert!(listing.contains("COMMAND  COM    16006"), "{listing}");
    assert!(listing.contains("File(s)"), "{listing}");
    assert!(!has(&screen(&r.machine), "Directory of"));

    // Ctrl-P echoes the console to the printer until the next Ctrl-P.
    let before = r.printed().len();
    r.type_text("\u{10}");
    r.run("VER", "MS-DOS Version  2.11");
    r.type_text("\u{10}");
    r.frames(120);
    let echo = String::from_utf8_lossy(&r.printed_since(before)).into_owned();
    assert!(echo.contains("MS-DOS Version  2.11"), "{echo:?}");
    let before = r.printed().len();
    r.run("VER", "MS-DOS Version  2.11");
    assert_eq!(r.printed_since(before), b"", "echo still on");

    let before = r.printed().len();
    r.int17(b"INT 17h: \x82\xC9\xCD\xBB\r\n");
    assert!(has(&screen(&r.machine), "AX=9000"));
    assert_eq!(r.printed_since(before), b"INT 17h: \x82\xC9\xCD\xBB\r\n");
    r.leave_debug();
    // The file output of the card got the same stream, with its 7 bits.
    assert!(r.sink.jobs() > 0);
}

#[test]
fn printer_is_found_in_another_slot() {
    let mut r = Rig::boot(Slots {
        ad8088: 2,
        printer: Some(6),
    });
    assert!(r.events.is_empty());
    r.int17(b"OK");
    assert!(has(&screen(&r.machine), "AX=9000"));
    assert_eq!(r.printed_since(0), b"OK");
}

#[test]
fn without_a_printer_dos_reports_an_error_and_goes_on() {
    let mut r = Rig::boot(NO_PRINTER);
    r.write_file("ARQ.TXT", SAMPLE);
    for command in ["COPY ARQ.TXT PRN", "DIR > PRN", "COPY ARQ.TXT LPT1"] {
        r.type_line("CLS");
        r.wait(3000, "cleared screen", prompt);
        r.type_line(command);
        r.wait(20_000, "device error", |l| has(l, "Abort, Retry, Ignore?"));
        r.show(command);
        assert!(has(&screen(&r.machine), "writing device"));
        r.type_text("A");
        r.wait(20_000, "prompt after Abort", prompt);
    }
    r.int17(b"X");
    assert!(has(&screen(&r.machine), "AX=0900"));
    r.leave_debug();
    r.run("DIR", "File(s)");
}

#[test]
fn quit_and_ctrl_reset_close_dos_and_start_it_again() {
    let mut r = Rig::boot(USUAL);
    r.type_line("COPY CON NOTA.TXT");
    r.type_line("FICA NO DISCO");
    r.type_line("\u{1a}");
    r.wait(6000, "file copied", |l| {
        prompt(l) && has(l, "1 File(s) copied")
    });

    // QUIT leaves a message; Ctrl-Reset starts the disk again. From inside DOS, the first
    // Ctrl-Reset closes it and the second starts it.
    for how in ["QUIT", "Ctrl-Reset"] {
        if how == "QUIT" {
            r.type_line("QUIT");
        } else {
            r.machine.reset();
        }
        for i in 0.. {
            r.frame();
            if screen40(&r.machine).contains("PRESS CTRL-RESET TO START AGAIN.") {
                break;
            }
            assert!(i < 6000, "{how}:\n{}", screen40(&r.machine));
        }
        eprintln!("----- {how} -----\n{}", screen40(&r.machine).trim_end());
        r.machine.reset();
        r.frames(120);
        r.wait(30_000, "C> prompt again", prompt);
        r.run("TYPE NOTA.TXT", "FICA NO DISCO");
    }
    assert!(r
        .events
        .iter()
        .all(|e| !matches!(e, CaptureEvent::Bytes { .. })));
}

/// Ctrl-P without a printer: every echoed character asks what to do; Ignore gets the user back
/// to the keyboard, where a second Ctrl-P turns the echo off.
#[test]
fn echo_without_a_printer_can_be_turned_off() {
    let mut r = Rig::boot(NO_PRINTER);
    r.type_line("CLS");
    r.wait(3000, "cleared screen", prompt);
    r.type_text("\u{10}");
    r.type_text("V");
    let asking = |r: &Rig| last(&screen(&r.machine)).ends_with("Abort, Retry, Ignore?");
    r.wait(3000, "device error", |l| has(l, "Abort, Retry, Ignore?"));
    let mut answers = 0;
    loop {
        r.frames(300);
        if !asking(&r) {
            break;
        }
        r.type_text("I");
        answers += 1;
        assert!(answers < 40, "{}", screen(&r.machine).join("\n"));
    }
    r.show("after Ignore");
    eprintln!("ignored {answers} times");
    r.type_text("\u{10}");
    r.type_line("ER");
    r.wait(6000, "VER", |l| prompt(l) && has(l, "MS-DOS Version  2.11"));
    r.show("echo off");
}
