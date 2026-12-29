//! PCPI Appli-Card (MicroPro StarCard): an autonomous 6 MHz Z80 with its own 64K. Not in
//! AppleWin; register map after MAME's `a2applicard.cpp` (BSD-3-Clause, R. Belmont).
//!
//! | 6502 (`$C0n0+`) | Z80 port |                                        |
//! |-----------------|----------|----------------------------------------|
//! | read 0          | `OUT $00`| byte to the 6502 (read clears "full")  |
//! | write 1         | `IN $20` | byte to the Z80 (read clears "full")   |
//! | read 2, 3       | `IN $40` | to-Z80 full (bit 7), to-6502 full (bit 7); Z80: bits 7 and 0 |
//! | 5, 7            | -        | reset, NMI                             |
//! | -               | `OUT $60`| bit 0 maps the ROM at `$0000-$7FFF`    |
//!
//! Offset 6 (IRQ through the CTC) does nothing: the CTC socket is unpopulated.
//!
//! The Z80 only talks through these ports, so the card runs it on demand: it is caught up to the
//! 6502 at every port access and at the end of each slice.

use crate::state::{Dec, Enc};
use crate::z80::{Z80Bus, Z80};
use apple2_core::{Card, CardCtx};
use std::any::Any;

const Z80_HZ: i64 = 6_000_000;
/// NTSC 6502 clock; PAL machines use it too (the two processors are asynchronous).
const APPLE_HZ: i64 = 1_020_484;
const ROM_SIZE: usize = 0x800;
const RAM_SIZE: usize = 0x1_0000;
const STATE_VERSION: u8 = 1;

#[derive(Clone)]
struct Hw {
    ram: Box<[u8]>,
    rom: Box<[u8]>,
    rom_on: bool,
    to_z80: u8,
    to_6502: u8,
    z80_full: bool,
    host_full: bool,
}

impl Z80Bus for Hw {
    fn read(&mut self, addr: u16) -> u8 {
        if self.rom_on && addr < 0x8000 {
            self.rom[usize::from(addr) % ROM_SIZE]
        } else {
            self.ram[usize::from(addr)]
        }
    }

    fn write(&mut self, addr: u16, value: u8) {
        if !(self.rom_on && addr < 0x8000) {
            self.ram[usize::from(addr)] = value;
        }
    }

    fn io_in(&mut self, port: u16) -> u8 {
        match port as u8 {
            0x00 => self.to_6502,
            0x20 => {
                self.z80_full = false;
                self.to_z80
            }
            0x40 => u8::from(self.z80_full) << 7 | u8::from(self.host_full),
            _ => 0xFF,
        }
    }

    fn io_out(&mut self, port: u16, value: u8) {
        match port as u8 {
            0x00 => {
                self.to_6502 = value;
                self.host_full = true;
            }
            0x60 => self.rom_on = value & 1 != 0,
            _ => {}
        }
    }
}

/// The card's logic, independent of how the machine drives it.
#[derive(Clone)]
pub struct AppliCardCpu {
    z80: Z80,
    hw: Hw,
    /// Z80 T-states owed, in units of 1/`APPLE_HZ` (negative after an instruction overshoots).
    owed: i64,
}

impl Default for AppliCardCpu {
    fn default() -> Self {
        Self::build(apple2_roms::APPLICARD)
    }
}

impl AppliCardCpu {
    fn build(rom: &[u8]) -> Self {
        AppliCardCpu {
            z80: Z80::default(),
            hw: Hw {
                ram: vec![0; RAM_SIZE].into(),
                rom: rom.into(),
                rom_on: true,
                to_z80: 0,
                to_6502: 0,
                z80_full: false,
                host_full: false,
            },
            owed: 0,
        }
    }

    /// With a user ROM instead of the embedded one; `None` unless it has 2 KB.
    pub fn with_rom(rom: &[u8]) -> Option<Self> {
        (rom.len() == ROM_SIZE).then(|| Self::build(rom))
    }

    pub fn z80(&self) -> &Z80 {
        &self.z80
    }

    /// The Z80's RAM (under the ROM while it is mapped).
    pub fn ram(&self) -> &[u8] {
        &self.hw.ram
    }

    pub fn rom_mapped(&self) -> bool {
        self.hw.rom_on
    }

    /// Runs the Z80 for the time of `cycles_6502` cycles.
    pub fn clock(&mut self, cycles_6502: u32) {
        self.owed += i64::from(cycles_6502) * Z80_HZ;
        while self.owed > 0 {
            self.owed -= i64::from(self.z80.step(&mut self.hw)) * APPLE_HZ;
        }
    }

    /// Read of `$C0n0+lo`; `None` leaves the floating bus.
    pub fn io_read(&mut self, lo: u8) -> Option<u8> {
        match lo {
            0 => {
                self.hw.host_full = false;
                Some(self.hw.to_6502)
            }
            1 => Some(self.hw.to_z80),
            2 => Some(u8::from(self.hw.z80_full) << 7),
            3 => Some(u8::from(self.hw.host_full) << 7),
            _ => {
                self.strobe(lo);
                None
            }
        }
    }

    pub fn io_write(&mut self, lo: u8, value: u8) {
        if lo == 1 {
            self.hw.to_z80 = value;
            self.hw.z80_full = true;
        } else {
            self.strobe(lo);
        }
    }

    fn strobe(&mut self, lo: u8) {
        match lo {
            5 => {
                self.hw.rom_on = true;
                self.hw.to_z80 = 0;
                self.hw.to_6502 = 0;
                self.z80.reset();
            }
            7 => self.z80.nmi(),
            _ => {}
        }
    }

    /// The card never drives the Apple's IRQ line.
    pub fn irq(&self) -> bool {
        false
    }

    /// The Apple's reset line.
    pub fn reset(&mut self) {
        self.hw.rom_on = true;
        self.hw.z80_full = false;
        self.z80.reset();
    }

    /// Power-on: reset with cleared RAM and registers.
    pub fn power_on(&mut self) {
        *self = Self::build(&self.hw.rom);
    }

    /// Everything but the ROM, which comes from the configuration.
    pub fn save(&self) -> Vec<u8> {
        let mut e = Enc::default();
        e.u8(STATE_VERSION);
        self.z80.save(&mut e);
        let z = &self.z80;
        e.bool(z.ei).bool(z.p).u8(z.q).bool(z.nmi_pending);
        let h = &self.hw;
        e.bool(h.rom_on).u8(h.to_z80).u8(h.to_6502);
        e.bool(h.z80_full).bool(h.host_full);
        e.u64(self.owed as u64).bytes(&h.ram);
        e.0
    }

    /// False, with the card untouched, if the bytes are not this card's.
    pub fn load(&mut self, state: &[u8]) -> bool {
        let mut new = self.clone();
        let ok = new.decode(&mut Dec::new(state)).is_some();
        if ok {
            *self = new;
        }
        ok
    }

    fn decode(&mut self, d: &mut Dec) -> Option<()> {
        (d.u8()? == STATE_VERSION).then_some(())?;
        self.z80.load(d)?;
        let z = &mut self.z80;
        (z.ei, z.p, z.q, z.nmi_pending) = (d.bool()?, d.bool()?, d.u8()?, d.bool()?);
        let h = &mut self.hw;
        (h.rom_on, h.to_z80, h.to_6502) = (d.bool()?, d.u8()?, d.u8()?);
        (h.z80_full, h.host_full) = (d.bool()?, d.bool()?);
        self.owed = d.u64()? as i64;
        d.bytes(&mut h.ram)?;
        d.done().then_some(())
    }
}

/// The [`Card`] in a slot.
#[derive(Default)]
pub struct AppliCard {
    cpu: AppliCardCpu,
    /// 6502 cycle the Z80 has been run up to.
    synced: u64,
}

impl AppliCard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_rom(rom: &[u8]) -> Option<Self> {
        AppliCardCpu::with_rom(rom).map(|cpu| AppliCard { cpu, synced: 0 })
    }

    pub fn cpu(&self) -> &AppliCardCpu {
        &self.cpu
    }

    fn catch_up(&mut self, now: u64) {
        let mut left = now.saturating_sub(self.synced);
        self.synced = now;
        while left > 0 {
            let n = left.min(u64::from(u32::MAX)) as u32;
            self.cpu.clock(n);
            left -= u64::from(n);
        }
    }
}

impl Card for AppliCard {
    fn name(&self) -> &'static str {
        "Appli-Card"
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    fn wants_opcode_info(&self) -> bool {
        false
    }

    fn io_read(&mut self, lo: u8, ctx: &mut CardCtx) -> u8 {
        self.catch_up(ctx.cycles);
        self.cpu.io_read(lo).unwrap_or(ctx.floating_bus)
    }

    fn io_write(&mut self, lo: u8, value: u8, ctx: &mut CardCtx) {
        self.catch_up(ctx.cycles);
        self.cpu.io_write(lo, value);
    }

    fn update(&mut self, _cycles: u64, ctx: &mut CardCtx) {
        self.catch_up(ctx.cycles);
    }

    fn reset(&mut self, power_cycle: bool, ctx: &mut CardCtx) {
        if power_cycle {
            self.cpu.power_on();
            self.synced = ctx.cycles;
        } else {
            self.catch_up(ctx.cycles);
            self.cpu.reset();
        }
    }

    fn save(&self) -> Vec<u8> {
        let mut out = self.synced.to_le_bytes().to_vec();
        out.extend(self.cpu.save());
        out
    }

    fn load(&mut self, state: &[u8]) -> bool {
        let Some((synced, cpu)) = state.split_first_chunk() else {
            return false;
        };
        let ok = self.cpu.load(cpu);
        if ok {
            self.synced = u64::from_le_bytes(*synced);
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card running `code` from RAM, ROM off.
    fn card(code: &[u8]) -> AppliCardCpu {
        let mut c = AppliCardCpu::default();
        c.hw.ram[..code.len()].copy_from_slice(code);
        c.hw.rom_on = false;
        c
    }

    /// `IN A,($40); RLA; JR NC,-5; IN A,($20); INC A; OUT ($00),A; JR -12`
    const ECHO: &[u8] = &[
        0xDB, 0x40, 0x17, 0x30, 0xFB, 0xDB, 0x20, 0x3C, 0xD3, 0x00, 0x18, 0xF4,
    ];

    #[test]
    fn bytes_cross_both_ways_with_full_flags() {
        let mut c = card(ECHO);
        c.io_write(1, 0x41);
        assert_eq!(c.io_read(2), Some(0x80), "Z80 has not read yet");
        assert_eq!(c.io_read(3), Some(0));
        c.clock(100);
        assert_eq!(c.io_read(2), Some(0));
        assert_eq!(c.io_read(3), Some(0x80));
        assert_eq!(c.io_read(0), Some(0x42));
        assert_eq!(c.io_read(3), Some(0), "reading the data empties it");
        assert_eq!(c.io_read(4), None);
    }

    #[test]
    fn z80_status_port_reports_both_flags() {
        let mut c = card(&[]);
        c.hw.io_out(0, 1);
        c.io_write(1, 2);
        assert_eq!(c.hw.io_in(0x40), 0x81);
    }

    #[test]
    fn rom_is_mirrored_and_switchable() {
        let mut c = AppliCardCpu::default();
        let rom0 = apple2_roms::APPLICARD[0];
        c.hw.write(0x7800, !rom0);
        assert_eq!(c.hw.read(0x0000), rom0);
        assert_eq!(c.hw.read(0x7800), rom0);
        c.hw.io_out(0x60, 0);
        assert_eq!(c.hw.read(0x7800), 0, "the write under ROM was dropped");
        c.hw.write(0x0000, 5);
        c.hw.io_out(0x60, 1);
        assert_eq!(c.hw.read(0x0000), rom0);
        c.hw.write(0x8000, 7);
        assert_eq!(c.hw.read(0x8000), 7);
    }

    #[test]
    fn reset_and_nmi_from_the_6502() {
        // NMI handler at $66: LD A,$99; OUT ($00),A; HALT
        let mut c = card(&[0x76]);
        c.hw.ram[0x66..0x6B].copy_from_slice(&[0x3E, 0x99, 0xD3, 0x00, 0x76]);
        c.clock(10);
        c.io_read(7);
        c.clock(20);
        assert_eq!(c.io_read(0), Some(0x99));
        c.io_write(5, 0);
        assert_eq!((c.z80.pc, c.rom_mapped()), (0, true));
    }

    #[test]
    fn clock_keeps_the_remainder() {
        let (mut a, mut b) = (card(&[0x18, 0xFE]), card(&[0x18, 0xFE]));
        a.clock(100_000);
        (0..100_000).for_each(|_| b.clock(1));
        assert_eq!((a.z80.r, a.owed), (b.z80.r, b.owed));
    }

    #[test]
    fn embedded_rom_boots_until_it_waits_for_the_6502() {
        let mut c = AppliCardCpu::default();
        c.clock(3_000_000);
        assert_eq!(c.io_read(3), Some(0x80), "PC={:04X}", c.z80.pc);
    }

    #[test]
    fn save_state_in_the_middle_continues_identically() {
        let mut a = card(ECHO);
        a.io_write(1, 1);
        a.clock(7);
        let mut b = AppliCardCpu::default();
        assert!(b.load(&a.save()));
        for c in [&mut a, &mut b] {
            c.clock(1000);
            c.io_write(1, 9);
            c.clock(1000);
        }
        assert_eq!(a.save(), b.save());
        assert_eq!(b.io_read(0), Some(10));
        assert!(!b.load(&[STATE_VERSION]));
    }

    #[test]
    fn user_rom_must_be_2k() {
        assert!(AppliCardCpu::with_rom(&[0; 2048]).is_some());
        assert!(AppliCardCpu::with_rom(&[0; 100]).is_none());
    }
}
