//! Memory breakpoints hit by the hard disk's DMA (`DebuggerCheckMemBreakpoints`, Debug.cpp:1382).

mod common;

use apple2_cards::BreakpointCard;
use apple2_core::{Machine, Model};
use apple2_cpu::Bus;
use apple2_debugger::{Debugger, RunMode};
use apple2_storage::hdd::{HardDiskCard, HdcMode};
use apple2_storage::image::DiskImage;
use common::*;

const READ: u8 = 1;
const WRITE: u8 = 2;

/// A II+ with the hard disk in slot 7 (block 1 full of $5A), its registers programmed for `cmd`
/// on `mem`, and `LDA $C0F0` (execute) at $0300.
fn machine(cmd: u8, mem: u16) -> (Machine, Debugger) {
    let mut m = nop_machine();
    let mut image = vec![0u8; 8 * 512];
    image[512..1024].fill(0x5A);
    let mut card = HardDiskCard::new(7, Model::Apple2Plus, HdcMode::Default);
    card.insert(0, DiskImage::hard_disk_from_bytes("t.hdv", image).unwrap());
    assert!(m.insert_card(7, Box::new(card)));
    for (i, b) in [0xAD, 0xF0, 0xC0, 0xEA, 0xEA].into_iter().enumerate() {
        m.poke(0x300 + i as u16, b);
    }
    m.cpu_mut().pc = 0x300;
    m.run_cycles(2); // the busy test is `cycle <= not_busy_cycle`, true at cycle 0
    m.cpu_mut().pc = 0x300;
    let regs = [cmd, 0x70, mem as u8, (mem >> 8) as u8, 1, 0];
    for (i, v) in regs.into_iter().enumerate() {
        m.board_mut().write(0xC0F2 + i as u16, v);
    }
    let mut d = Debugger::new();
    d.initialize(&mut m);
    d.enter(&mut m);
    (m, d)
}

/// Sets `commands`, leaves the debugger and runs the `LDA $C0F0` and a little more.
fn go(m: &mut Machine, d: &mut Debugger, commands: &[&str]) {
    for c in commands {
        d.execute(m, c);
    }
    d.console.clear();
    d.exit(m);
    assert!(d.is_stepping());
    d.run(m, 6);
}

fn stops(d: &Debugger) -> Vec<String> {
    text(d)
        .lines()
        .filter(|l| l.contains("Stop reason"))
        .map(|l| l.trim_end().to_string())
        .collect()
}

#[track_caller]
fn assert_stops(cmd: u8, mem: u16, commands: &[&str], expected: &[&str]) {
    let (mut m, mut d) = machine(cmd, mem);
    go(&mut m, &mut d, commands);
    let expected: Vec<_> = expected
        .iter()
        .map(|e| format!("Stop reason: {e}"))
        .collect();
    assert_eq!(stops(&d), expected, "{commands:?}\n{}", text(&d));
    assert_eq!(d.mode == RunMode::Debug, !expected.is_empty());
    if !expected.is_empty() {
        assert_eq!(m.cpu().pc, 0x303, "stops after the instruction");
    }
}

#[test]
fn block_read_hits_bpmw_and_block_write_hits_bpmr() {
    let to = "[B#0] HDD DMA to memory $2000-20FF";
    let from = "[B#0] HDD DMA from memory $2000-20FF";
    assert_stops(READ, 0x2000, &["BPMW 2000,10"], &[to]);
    assert_stops(WRITE, 0x2000, &["BPMR 2000,10"], &[from]);
    assert_stops(READ, 0x2000, &["BPM 2010"], &[to]);
    assert_stops(WRITE, 0x2000, &["BPM 2010"], &[from]);
    assert_stops(READ, 0x2000, &["BPMR 2000,200"], &[]);
    assert_stops(WRITE, 0x2000, &["BPMW 2000,200"], &[]);
}

#[test]
fn a_misaligned_block_reports_one_line_per_page_chunk() {
    assert_stops(
        READ,
        0x2080,
        &["BPM 2000,1000"],
        &[
            "[B#0] HDD DMA to memory $2080-20FF",
            "[B#0] HDD DMA to memory $2100-21FF",
            "[B#0] HDD DMA to memory $2200-227F",
        ],
    );
    assert_stops(
        READ,
        0x2080,
        &["BPM 9000", "BPMW 2210"],
        &["[B#1] HDD DMA to memory $2200-227F"],
    );
}

#[test]
fn disabled_and_out_of_range_breakpoints_do_not_stop() {
    assert_stops(READ, 0x2000, &["BPMW 2000", "BPD 0"], &[]);
    assert_stops(READ, 0x2000, &["BPM 1FFF", "BPM 2200"], &[]);
    assert_stops(READ, 0x2000, &["BPX 2000"], &[]);
}

#[test]
fn dma_refused_at_io_or_rom_stops_without_a_memory_breakpoint_there() {
    let bp = ["BPM 9000"];
    let to = "[B#-] HDD DMA to I/O memory or ROM at $";
    assert_stops(READ, 0xC100, &bp, &[&format!("{to}C100")]);
    // ROM: the Language Card powers up write-enabled, so protect it first (`$C082`).
    let (mut m, mut d) = machine(READ, 0xD000);
    m.board_mut().read(0xC082);
    go(&mut m, &mut d, &bp);
    assert_eq!(stops(&d), [format!("Stop reason: {to}D000")]);
    assert_stops(
        WRITE,
        0xBF80,
        &bp,
        &["[B#-] HDD DMA from I/O memory at $C000"],
    );
    // The pages before the refused one were transferred and are reported after it.
    assert_stops(
        READ,
        0xBF80,
        &["BPM BF80"],
        &[&format!("{to}C000"), "[B#0] HDD DMA to memory $BF80-BFFF"],
    );
}

#[test]
fn a_hit_on_the_last_chunk_skips_the_busy_time() {
    for (bp, busy) in [("BPMW 2000", 0x80), ("BPMW 2100", 0)] {
        let (mut m, mut d) = machine(READ, 0x2000);
        go(&mut m, &mut d, &[bp]);
        assert_eq!(m.cpu().a & 0x80, busy, "{bp}");
        assert_eq!(m.peek(0x21FF), 0x5A);
    }
}

#[test]
fn without_stepping_the_dma_is_not_checked() {
    let (mut m, mut d) = machine(READ, 0x2000);
    d.execute(&mut m, "BPMW 2000,200");
    d.console.clear();
    // The observer is installed, but the debugger is stopped: not `MODE_STEPPING`.
    m.step();
    assert_eq!(m.peek(0x21FF), 0x5A);
    assert_eq!(m.cpu().a & 0x80, 0x80, "busy as usual");
    assert!(stops(&d).is_empty());
}

#[test]
fn the_breakpoint_card_receives_a_dma_hit() {
    let (mut m, mut d) = machine(READ, 0x2000);
    assert!(m.insert_card(5, Box::new(BreakpointCard::new())));
    m.with_card(5, |c, ctx| {
        for b in [3, 0x10, 0x20, 0x20, 0x20, 1] {
            c.io_write(0, b, ctx); // DMA, $2010-$2020, to memory
        }
        c.io_read(2, ctx); // the card intercepts
    });
    go(&mut m, &mut d, &["BPMW 2000"]);
    assert!(d.is_stepping(), "{}", text(&d));
    let status = m.card::<BreakpointCard>(5).unwrap().status();
    assert_eq!(status & 0xC0, 0x80, "match");
}
