//! The MS-DOS base disk on the emulated machine, shared by the MS-DOS tests.
#![allow(dead_code, unused_imports)]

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
pub struct Slots {
    pub ad8088: u8,
    pub printer: Option<u8>,
}

pub const USUAL: Slots = Slots {
    ad8088: 5,
    printer: Some(1),
};
pub const NO_PRINTER: Slots = Slots {
    ad8088: 5,
    printer: None,
};

pub struct Rig {
    pub slots: Slots,
    /// The printer card's file output, which must see the same jobs as the virtual printer.
    pub sink: MemorySink,
    pub machine: Machine,
    pub printer: Option<CaptureReceiver>,
    pub events: Vec<CaptureEvent>,
    pub disk: PathBuf,
    pub _dir: tempfile::TempDir,
}

pub fn machine(disk: &Path, slots: Slots) -> (Machine, Option<CaptureReceiver>, MemorySink) {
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
    pub fn boot(slots: Slots) -> Rig {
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
    pub fn reload(&mut self) {
        let state = self.machine.save_state();
        let (mut m, rx, sink) = machine(&self.disk, self.slots);
        m.load_state(&state).unwrap();
        self.machine = m;
        self.printer = rx;
        self.sink = sink;
    }

    /// Every byte the virtual printer has received.
    pub fn printed(&self) -> Vec<u8> {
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
    pub fn printed_since(&mut self, before: usize) -> Vec<u8> {
        self.frames(10);
        self.printed()[before..].to_vec()
    }

    /// Writes `data` to the file `name` with DEBUG (the keyboard has no 8-bit characters).
    pub fn write_file(&mut self, name: &str, data: &[u8]) {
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

    pub fn debug(&mut self) {
        self.type_line("CLS");
        self.wait(3000, "cleared screen", prompt);
        self.type_line("DEBUG");
        self.wait(20_000, "DEBUG prompt", |l| last(l) == "-");
    }

    pub fn enter_bytes(&mut self, data: &[u8]) {
        for (i, chunk) in data.chunks(16).enumerate() {
            let hex: Vec<String> = chunk.iter().map(|b| format!("{b:02X}")).collect();
            self.type_line(&format!("E {:X} {}", 0x100 + 16 * i, hex.join(" ")));
        }
        self.frames(30);
    }

    pub fn leave_debug(&mut self) {
        self.type_line("Q");
        self.wait(6000, "prompt after DEBUG", prompt);
    }

    /// Runs, under DEBUG, a program that prints `text` with INT 17h, then asks for the status
    /// and stops; returns the screen with the registers (AX = status, AL).
    pub fn int17(&mut self, text: &[u8]) {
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

    pub fn frame(&mut self) {
        self.machine.run_frame();
        if let Some(rx) = &self.printer {
            self.events.extend(rx.drain());
        }
    }

    pub fn frames(&mut self, n: u32) {
        for _ in 0..n {
            self.frame();
        }
    }

    /// Runs until `done` accepts the screen, at most `frames` frames.
    pub fn wait(&mut self, frames: u32, what: &str, done: impl Fn(&[String]) -> bool) {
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

    pub fn type_text(&mut self, keys: &str) {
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

    pub fn type_line(&mut self, line: &str) {
        self.type_text(line);
        self.type_text("\r");
    }

    pub fn show(&self, title: &str) {
        eprintln!(
            "----- {title} -----\n{}",
            screen(&self.machine).join("\n").trim_end()
        );
    }

    /// Clears the screen, types `command` and waits for `needle` with the prompt back.
    pub fn run(&mut self, command: &str, needle: &str) {
        self.type_line("CLS");
        self.wait(3000, "cleared screen", |l| prompt(l) && !has(l, needle));
        self.type_line(command);
        self.wait(20_000, needle, |l| prompt(l) && has(l, needle));
        self.show(command);
    }
}

pub fn glyph(b: u8) -> char {
    let c = b & 0x7F;
    char::from(if c < 0x20 { c + 0x40 } else { c })
}

/// The 80-column text page: even columns in aux memory, odd ones in main memory.
pub fn screen(m: &Machine) -> Vec<String> {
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
pub fn screen40(m: &Machine) -> String {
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

pub fn last(lines: &[String]) -> &str {
    lines
        .iter()
        .rev()
        .find(|l| !l.is_empty())
        .map_or("", String::as_str)
}

/// The last non-blank line is the DOS prompt.
pub fn prompt(lines: &[String]) -> bool {
    last(lines) == "C>"
}

pub fn has(lines: &[String], s: &str) -> bool {
    lines.iter().any(|l| l.contains(s))
}
