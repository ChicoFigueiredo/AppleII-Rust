//! Stellation Two "The Mill": a 6809E that runs alongside the 6502 in the Apple II memory.
//!
//! Source: "The Mill Technical Briefing" (Stellation Two, 1980), manual and schematic. MAME's
//! `a2themill.cpp` (R. Belmont, BSD-3-Clause) was used as a reference for the OS-9 map; where
//! MAME and the manual disagree the manual wins:
//!
//! * the control register is a 74LS259, so every bit is 0 after an Apple reset and only A0-A2
//!   are decoded (`$C0n8-$C0nF` mirror `$C0n0-$C0n7`; MAME treats `$C0nA` as a status write);
//! * bit 0 *high* pulls the 6502 IRQ (hand correction in the manual, confirmed by the schematic;
//!   MAME has it inverted);
//! * after reset the original map flips A15 (MAME starts with identical addresses);
//! * reading bits 7-6 gives the BA and BS pins.
//!
//! Dead cycles: the address buffers of the board are enabled by VMA, so the 6809's `$FFFF`
//! idle cycles never reach the Apple II bus. Only the second byte of the reset vector (the read
//! that follows `$FFFE`) goes through. Other dead cycles (instruction stream) are real reads.
//!
//! Not modelled: on the real board the 6502 only runs in the 6809's dead bus cycles (about 20%
//! of full speed); here both processors run at full speed.

use crate::state::{Dec, Enc};
use apple2_core::autonomous::AppleBus;
use apple2_core::{Card, CardCtx, IrqSource};
use apple2_cpu::Bus;
use apple2_cpu6809::{Cpu6809, Run};
use std::any::Any;

/// Control register bits.
const IRQ_6502: u8 = 0x01;
/// Low halts the 6809.
const HALT: u8 = 0x02;
/// Low holds the 6809 in reset (and halted).
const RESET: u8 = 0x04;
/// NMI, FIRQ and IRQ into the 6809 are asserted while low.
const NMI: u8 = 0x08;
const FIRQ: u8 = 0x10;
const IRQ: u8 = 0x20;
/// Write: on-board ROM socket enabled. Read: BS.
const ROM_ENABLE: u8 = 0x40;
/// Write: original map stops flipping A15. Read: BA.
const STRAIGHT: u8 = 0x80;
const BS: u8 = 0x40;
const BA: u8 = 0x80;

/// Address translation of the board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mapping {
    /// The bare board.
    #[default]
    Original,
    /// The OS-9 daughter board, which reorganises the 64K after the A15 XNOR.
    Os9,
}

impl Mapping {
    /// 6809 address to Apple II address. `straight` is control bit 7: the A15 XNOR sits between
    /// the processor and the address buffers, so it also feeds the OS-9 daughter board.
    pub fn translate(self, addr: u16, straight: bool) -> u16 {
        let addr = if straight { addr } else { addr ^ 0x8000 };
        match self {
            Mapping::Original => addr,
            Mapping::Os9 => match addr >> 12 {
                0..=7 => addr + 0x1000,
                8..=0xA => addr + 0x5000,
                0xB => addr + 0x1000,
                0xC => addr - 0xC000,
                _ => addr - 0x4000,
            },
        }
    }
}

/// The board without the processor: control register and ROM socket.
struct Board {
    slot: u8,
    mapping: Mapping,
    latch: u8,
    /// Contents of the ROM socket (empty, 2K 2716 or 4K 2732).
    rom: Vec<u8>,
    /// The NMI line fell and the 6809 has not seen the edge yet.
    nmi_edge: bool,
    /// The reset line was low: the 6809 fetches its vector when it next runs.
    need_reset: bool,
}

impl Board {
    fn running(&self) -> bool {
        self.latch & (HALT | RESET) == HALT | RESET
    }

    fn write_control(&mut self, lo: u8, value: u8) {
        let bit = 1 << (lo & 7);
        let old = self.latch;
        self.latch = if value & 0x80 != 0 {
            old | bit
        } else {
            old & !bit
        };
        self.nmi_edge |= old & !self.latch & NMI != 0;
        if self.latch & RESET == 0 {
            self.need_reset = true;
            self.nmi_edge = false;
        }
    }

    fn status(&self, cpu: &Cpu6809) -> u8 {
        let pins = match (self.running(), cpu.run) {
            (false, _) => BA | BS,
            (true, Run::Sync) => BA,
            (true, _) => 0,
        };
        pins | (self.latch & !(ROM_ENABLE | STRAIGHT))
    }
}

/// The Apple II seen through the board by the 6809.
struct MillBus<'a> {
    board: &'a mut Board,
    apple: &'a mut dyn Bus,
    /// Status as of the start of the instruction, for the 6809 reading its own register.
    status: u8,
    /// Previous 6809 address, to tell the vector fetch at `$FFFF` from a VMA-low cycle.
    last: u16,
}

impl MillBus<'_> {
    /// `Ok(offset)` in the ROM socket, or `Err(Apple address)`.
    fn decode(&self, addr: u16) -> Result<usize, u16> {
        let apple = self
            .board
            .mapping
            .translate(addr, self.board.latch & STRAIGHT != 0);
        if self.board.latch & ROM_ENABLE != 0 && apple >= 0xF000 {
            Ok(usize::from(apple & 0x0FFF))
        } else {
            Err(apple)
        }
    }

    fn is_own_register(&self, apple: u16) -> bool {
        apple & 0xFFF0 == 0xC080 + u16::from(self.board.slot) * 16
    }
}

impl apple2_cpu6809::Bus for MillBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        let last = std::mem::replace(&mut self.last, addr);
        if addr == 0xFFFF && last != 0xFFFE {
            return 0xFF;
        }
        match self.decode(addr) {
            Ok(offset) => match self.board.rom.len() {
                0 => 0xFF,
                len => self.board.rom[offset % len],
            },
            Err(a) if self.is_own_register(a) => self.status,
            Err(a) => self.apple.read(a),
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.last = addr;
        match self.decode(addr) {
            Ok(_) => {}
            Err(a) if self.is_own_register(a) => self.board.write_control(a as u8, value),
            Err(a) => self.apple.write(a, value),
        }
    }
}

/// The Mill in one slot.
pub struct Mill {
    board: Board,
    cpu: Cpu6809,
    /// Cycles owed to the 6809; negative after an instruction overshoots.
    credit: i32,
}

impl Mill {
    pub fn new(slot: u8, mapping: Mapping) -> Self {
        Mill {
            board: Board {
                slot,
                mapping,
                latch: 0,
                rom: Vec::new(),
                nmi_edge: false,
                need_reset: true,
            },
            cpu: Cpu6809::new(),
            credit: 0,
        }
    }

    pub fn mapping(&self) -> Mapping {
        self.board.mapping
    }

    /// Puts a 2K or 4K PROM in the socket; false (socket unchanged) for any other size.
    pub fn set_rom(&mut self, rom: &[u8]) -> bool {
        let ok = matches!(rom.len(), 0 | 0x800 | 0x1000);
        if ok {
            self.board.rom = rom.to_vec();
        }
        ok
    }

    /// The 6809 registers.
    pub fn cpu(&self) -> &Cpu6809 {
        &self.cpu
    }

    /// True while neither HALT nor RESET holds the 6809.
    pub fn is_running(&self) -> bool {
        self.board.running()
    }

    /// Read of any of `$C0n0-$C0nF`.
    pub fn io_read(&self, _lo: u8) -> u8 {
        self.board.status(&self.cpu)
    }

    pub fn io_write(&mut self, lo: u8, value: u8) {
        self.board.write_control(lo, value);
    }

    /// The level of the card's 6502 IRQ output.
    pub fn irq(&self) -> bool {
        self.board.latch & IRQ_6502 != 0
    }

    /// Apple II reset: the control register clears.
    pub fn reset(&mut self) {
        self.board.latch = 0;
        self.board.nmi_edge = false;
        self.board.need_reset = true;
        self.credit = 0;
    }

    /// Runs the 6809 for the Apple II cycles that just elapsed (both share the 1 MHz clock).
    /// `apple` is the Apple II bus as the 6502 sees it.
    pub fn clock(&mut self, cycles_6502: u32, apple: &mut dyn Bus) {
        if !self.board.running() {
            self.credit = 0;
            return;
        }
        self.credit += cycles_6502 as i32;
        while self.credit > 0 && self.board.running() {
            let status = self.board.status(&self.cpu);
            let mut bus = MillBus {
                board: &mut self.board,
                apple,
                status,
                last: 0,
            };
            if bus.board.need_reset {
                bus.board.need_reset = false;
                self.cpu.reset(&mut bus);
            }
            if std::mem::take(&mut bus.board.nmi_edge) {
                self.cpu.nmi();
            }
            self.cpu.irq(bus.board.latch & IRQ == 0);
            self.cpu.firq(bus.board.latch & FIRQ == 0);
            self.credit -= self.cpu.step(&mut bus).max(1) as i32;
        }
    }

    pub fn save(&self) -> Vec<u8> {
        let mut e = Enc::default();
        e.bool(self.board.mapping == Mapping::Os9)
            .u8(self.board.latch)
            .bool(self.board.nmi_edge)
            .bool(self.board.need_reset)
            .i32(self.credit)
            .bytes(&self.cpu.save());
        e.0
    }

    /// False, and nothing changed, if `state` is not from [`Mill::save`]. The mapping travels in
    /// the state; the ROM is configuration and does not.
    pub fn load(&mut self, state: &[u8]) -> bool {
        let mut d = Dec::new(state);
        let mut cpu = [0; Cpu6809::STATE_LEN];
        let (Some(os9), Some(latch), Some(nmi_edge), Some(need_reset), Some(credit), Some(())) = (
            d.bool(),
            d.u8(),
            d.bool(),
            d.bool(),
            d.i32(),
            d.bytes(&mut cpu),
        ) else {
            return false;
        };
        if !d.done() || self.cpu.load(&cpu).is_none() {
            return false;
        }
        self.board.mapping = if os9 { Mapping::Os9 } else { Mapping::Original };
        self.board.latch = latch;
        self.board.nmi_edge = nmi_edge;
        self.board.need_reset = need_reset;
        self.credit = credit;
        true
    }
}

impl Card for Mill {
    fn name(&self) -> &'static str {
        "The Mill"
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn io_read(&mut self, lo: u8, _ctx: &mut CardCtx) -> u8 {
        Mill::io_read(self, lo)
    }

    fn io_write(&mut self, lo: u8, value: u8, ctx: &mut CardCtx) {
        Mill::io_write(self, lo, value);
        ctx.set_irq(IrqSource::of_slot(ctx.slot), self.irq());
    }

    fn reset(&mut self, _power_cycle: bool, ctx: &mut CardCtx) {
        Mill::reset(self);
        ctx.set_irq(IrqSource::of_slot(ctx.slot), false);
    }

    fn has_autonomous_cpu(&self) -> bool {
        true
    }

    fn run_autonomous(&mut self, cycles: u32, apple: &mut AppleBus<'_>) {
        self.clock(cycles, apple);
        // Always: a state restore does not bring the line back by itself.
        apple.set_irq(self.irq());
    }

    fn save(&self) -> Vec<u8> {
        Mill::save(self)
    }

    fn load(&mut self, state: &[u8]) -> bool {
        Mill::load(self, state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ram(Vec<u8>);

    impl Ram {
        fn new() -> Self {
            Ram(vec![0; 0x10000])
        }
        fn put(&mut self, addr: u16, bytes: &[u8]) {
            self.0[addr.into()..][..bytes.len()].copy_from_slice(bytes);
        }
    }

    impl Bus for Ram {
        fn read(&mut self, addr: u16) -> u8 {
            self.0[usize::from(addr)]
        }
        fn write(&mut self, addr: u16, value: u8) {
            self.0[usize::from(addr)] = value;
        }
    }

    fn start(mill: &mut Mill) {
        // Raise IRQ, FIRQ, NMI, then release HALT and RESET (manual, p. 7).
        for lo in [3, 4, 5, 1, 2] {
            mill.io_write(lo, 0x80);
        }
    }

    /// `LDA #$42 / STA $2000 / BRA *` at 6809 $1000 with the reset vector at 6809 $FFFE, placed
    /// for the flipped original map.
    fn program(ram: &mut Ram) {
        ram.put(0x9000, &[0x86, 0x42, 0xB7, 0x20, 0x00, 0x20, 0xFE]);
        ram.put(0x7FFE, &[0x10, 0x00]);
    }

    #[test]
    fn control_register_after_reset_and_bit_writes() {
        let mut mill = Mill::new(2, Mapping::Original);
        assert_eq!(mill.io_read(0), 0xC0, "halted: BA and BS high, latch clear");
        assert!(!mill.irq());
        mill.io_write(0, 0x80);
        assert!(mill.irq(), "bit 0 high interrupts the 6502");
        mill.io_write(8, 0x00);
        assert!(!mill.irq(), "only A0-A2 are decoded");
        mill.io_write(1, 0x80);
        mill.io_write(1, 0x7F);
        assert_eq!(mill.io_read(5), 0xC0, "only D7 counts");
        start(&mut mill);
        assert_eq!(mill.io_read(15), 0x3E);
        mill.reset();
        assert_eq!(mill.io_read(0), 0xC0);
    }

    #[test]
    fn original_map_flips_a15_until_bit_7() {
        let m = Mapping::Original;
        assert_eq!(m.translate(0x0000, false), 0x8000);
        assert_eq!(m.translate(0xFFFE, false), 0x7FFE);
        assert_eq!(m.translate(0x8400, false), 0x0400);
        assert_eq!(m.translate(0xFFFE, true), 0xFFFE);
    }

    #[test]
    fn os9_map() {
        for (from, to) in [
            (0x0000, 0x1000),
            (0x7FFF, 0x8FFF),
            (0x8000, 0xD000),
            (0xAFFF, 0xFFFF),
            (0xB000, 0xC000),
            (0xBFFF, 0xCFFF),
            (0xC000, 0x0000),
            (0xCFFF, 0x0FFF),
            (0xD000, 0x9000),
            (0xFFFF, 0xBFFF),
        ] {
            assert_eq!(Mapping::Os9.translate(from, true), to, "{from:04X}");
            assert_eq!(Mapping::Os9.translate(from ^ 0x8000, false), to);
        }
        let mut seen = vec![false; 0x10000];
        for a in 0..=0xFFFF {
            seen[usize::from(Mapping::Os9.translate(a, true))] = true;
        }
        assert!(seen.iter().all(|&s| s), "every Apple address is reachable");
    }

    #[test]
    fn halted_until_released_then_runs_from_the_vector() {
        let (mut mill, mut ram) = (Mill::new(2, Mapping::Original), Ram::new());
        program(&mut ram);
        mill.clock(1000, &mut ram);
        assert_eq!(ram.0[0xA000], 0);
        start(&mut mill);
        mill.clock(20, &mut ram);
        assert_eq!(ram.0[0xA000], 0x42);
        mill.io_write(1, 0);
        let pc = mill.cpu().pc;
        mill.clock(1000, &mut ram);
        assert_eq!(mill.cpu().pc, pc);
    }

    #[test]
    fn one_6809_cycle_per_apple_cycle() {
        let (mut mill, mut ram) = (Mill::new(2, Mapping::Original), Ram::new());
        // 6809 $1000: INC $2000 (7 cycles) / BRA back (3 cycles).
        ram.put(0x9000, &[0x7C, 0x20, 0x00, 0x20, 0xFB]);
        ram.put(0x7FFE, &[0x10, 0x00]);
        start(&mut mill);
        for _ in 0..500 {
            mill.clock(2, &mut ram);
        }
        assert_eq!(ram.0[0xA000], 100);
    }

    #[test]
    fn the_6809_drives_its_own_register() {
        let (mut mill, mut ram) = (Mill::new(2, Mapping::Original), Ram::new());
        // LDA #$80 / STA $40A0 (Apple $C0A0) / BRA *
        ram.put(0x9000, &[0x86, 0x80, 0xB7, 0x40, 0xA0, 0x20, 0xFE]);
        ram.put(0x7FFE, &[0x10, 0x00]);
        start(&mut mill);
        mill.clock(20, &mut ram);
        assert!(mill.irq());
        assert_eq!(ram.0[0xC0A0], 0, "the card's own register is not forwarded");
    }

    #[test]
    fn nmi_is_an_edge_and_irq_a_level() {
        let (mut mill, mut ram) = (Mill::new(2, Mapping::Original), Ram::new());
        // LDS #$3000 / BRA *; NMI handler at $1100: INC $2000 / RTI.
        ram.put(0x9000, &[0x10, 0xCE, 0x30, 0x00, 0x20, 0xFE]);
        ram.put(0x9100, &[0x7C, 0x20, 0x00, 0x3B]);
        ram.put(0x7FFC, &[0x11, 0x00, 0x10, 0x00]);
        start(&mut mill);
        mill.clock(50, &mut ram);
        mill.io_write(3, 0);
        mill.clock(200, &mut ram);
        assert_eq!(ram.0[0xA000], 1);
    }

    #[test]
    fn dead_cycles_at_ffff_stay_off_the_apple_bus() {
        struct Spy(Ram, Vec<u16>);
        impl Bus for Spy {
            fn read(&mut self, addr: u16) -> u8 {
                self.1.push(addr);
                self.0.read(addr)
            }
            fn write(&mut self, addr: u16, value: u8) {
                self.0.write(addr, value);
            }
        }
        let mut mill = Mill::new(2, Mapping::Original);
        let mut spy = Spy(Ram::new(), Vec::new());
        program(&mut spy.0);
        start(&mut mill);
        mill.clock(100, &mut spy);
        // 6809 $FFFE/$FFFF is Apple $7FFE/$7FFF in the flipped map: once, for the vector.
        assert_eq!(spy.1.iter().filter(|&&a| a == 0x7FFF).count(), 1);
    }

    #[test]
    fn rom_socket_overrides_the_top_of_the_translated_space() {
        let (mut mill, mut ram) = (Mill::new(2, Mapping::Original), Ram::new());
        let mut rom = vec![0x12; 0x800]; // NOPs
        rom[0x7FE..].copy_from_slice(&[0xF8, 0x00]);
        assert!(mill.set_rom(&rom));
        assert!(!mill.set_rom(&[0; 3]));
        start(&mut mill);
        mill.io_write(6, 0x80);
        mill.io_write(7, 0x80);
        mill.clock(10, &mut ram);
        assert!((0xF800..0xF810).contains(&mill.cpu().pc));
    }

    #[test]
    fn save_and_load_in_the_middle() {
        let (mut mill, mut ram) = (Mill::new(2, Mapping::Original), Ram::new());
        ram.put(0x9000, &[0x7C, 0x20, 0x00, 0x20, 0xFB]);
        ram.put(0x7FFE, &[0x10, 0x00]);
        start(&mut mill);
        mill.clock(33, &mut ram);
        let state = mill.save();
        let mut copy = Mill::new(2, Mapping::Os9);
        assert!(copy.load(&state));
        assert!(!copy.load(&state[1..]));
        let mut ram2 = Ram(ram.0.clone());
        for _ in 0..100 {
            mill.clock(3, &mut ram);
            copy.clock(3, &mut ram2);
        }
        assert_eq!(mill.save(), copy.save());
        assert_eq!(ram.0, ram2.0);
    }
}
