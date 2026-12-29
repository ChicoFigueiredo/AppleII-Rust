//! ALF AD8088: an 8088 that runs alongside the 6502. Hardware as in the ALF manual, with the
//! Plus / AD128K / AD512K memory as options. See `docs/cartas/ad8088.md`.

use crate::state::{Dec, Enc};
use apple2_core::{AppleBus, Card, CardCtx};
use apple2_cpu8088::{Bus, Cpu8088, STATE_LEN};
use std::any::Any;

/// 8088 clock (inferred: the stock 8088 rate).
pub const CPU_HZ: u32 = 5_000_000;
/// NTSC Apple II clock, assumed by [`Ad8088::clock`].
const APPLE_HZ: u32 = 1_020_484;

const KB: usize = 1024;
const HIGH_BASE: u32 = 0x4_0000;
const ROM_BASE: u32 = 0xF_F000;
const STATE_VERSION: u8 = 1;

/// Memory fitted. CP/M-86 needs more than the card's own RAM: [`Ad8088Ram::Plus`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ad8088Ram {
    /// 2K on board.
    Base,
    /// 8K on board.
    Expanded,
    /// 8K plus 128K at 40000.
    Ad128k,
    /// 8K plus 512K at 40000.
    Ad512k,
    /// 64K at 00000, 64K at 20000 and 512K at 40000.
    #[default]
    Plus,
}

impl Ad8088Ram {
    const ALL: [Ad8088Ram; 5] = [
        Ad8088Ram::Base,
        Ad8088Ram::Expanded,
        Ad8088Ram::Ad128k,
        Ad8088Ram::Ad512k,
        Ad8088Ram::Plus,
    ];

    /// Bytes at 00000, 20000 and 40000.
    fn sizes(self) -> (usize, usize, usize) {
        match self {
            Ad8088Ram::Base => (2 * KB, 0, 0),
            Ad8088Ram::Expanded => (8 * KB, 0, 0),
            Ad8088Ram::Ad128k => (8 * KB, 0, 128 * KB),
            Ad8088Ram::Ad512k => (8 * KB, 0, 512 * KB),
            Ad8088Ram::Plus => (64 * KB, 64 * KB, 512 * KB),
        }
    }
}

/// Everything around the 8088: memory and the latch shared with the 6502.
struct Board {
    ram: Ad8088Ram,
    low: Vec<u8>,
    plus: Vec<u8>,
    high: Vec<u8>,
    rom: Vec<u8>,
    /// Set by any 6502 write, cleared by `OUT 0`.
    busy: bool,
    /// Last byte written by the 6502, and the port it used.
    data: u8,
    port: u8,
    /// Slot the card is in, to decode its own ports when the 8088 reaches them by DMA.
    slot: Option<u8>,
}

impl Board {
    fn port_read(&self, lo: u8) -> u8 {
        match lo {
            0 => u8::from(!self.busy) << 7,
            _ => 0,
        }
    }

    fn port_write(&mut self, lo: u8, value: u8) {
        self.busy = true;
        self.data = value;
        self.port = lo & 0x0F;
    }

    /// The card port at Apple address `addr`, if it is one of this card's.
    fn own_port(&self, addr: u16) -> Option<u8> {
        let base = 0xC080 + u16::from(self.slot?) * 16;
        (addr & 0xFFF0 == base).then_some(addr as u8 & 0x0F)
    }

    fn ram_mut(&mut self, addr: u32) -> Option<&mut u8> {
        let offset = (addr & 0xFFFF) as usize;
        match addr >> 16 {
            0 => self.low.get_mut(offset),
            2 => self.plus.get_mut(offset),
            _ => self.high.get_mut(addr.checked_sub(HIGH_BASE)? as usize),
        }
    }
}

struct CardBus<'a> {
    board: &'a mut Board,
    apple: &'a mut dyn apple2_cpu::Bus,
}

impl Bus for CardBus<'_> {
    fn read(&mut self, addr: u32) -> u8 {
        let addr = addr & 0xF_FFFF;
        if addr >= ROM_BASE {
            self.board.rom[addr as usize & (self.board.rom.len() - 1)]
        } else if addr >> 16 == 1 {
            match self.board.own_port(addr as u16) {
                Some(lo) => self.board.port_read(lo),
                None => self.apple.read(addr as u16),
            }
        } else {
            self.board.ram_mut(addr).map_or(0xFF, |b| *b)
        }
    }

    fn write(&mut self, addr: u32, value: u8) {
        let addr = addr & 0xF_FFFF;
        if addr >= ROM_BASE {
        } else if addr >> 16 == 1 {
            match self.board.own_port(addr as u16) {
                Some(lo) => self.board.port_write(lo, value),
                None => self.apple.write(addr as u16, value),
            }
        } else if let Some(b) = self.board.ram_mut(addr) {
            *b = value;
        }
    }

    fn io_read(&mut self, port: u16) -> u8 {
        match port {
            0 => self.board.data,
            1 => u8::from(!self.board.busy) << 7 | self.board.port,
            _ => 0xFF,
        }
    }

    fn io_write(&mut self, port: u16, _value: u8) {
        if port == 0 {
            self.board.busy = false;
        }
    }
}

pub struct Ad8088 {
    cpu: Cpu8088,
    board: Board,
    /// 8088 clocks owed, in units of `1 / apple_hz` of a clock.
    credit: i64,
}

impl Ad8088 {
    /// `rom` is the PROM at FF000-FFFFF, mirrored if shorter: its size must be a power of two
    /// from 16 bytes to 4K, `None` otherwise. `apple2_roms::AD8088` is the built-in firmware.
    pub fn new(rom: &[u8], ram: Ad8088Ram) -> Option<Self> {
        if !rom.len().is_power_of_two() || !(16..=4 * KB).contains(&rom.len()) {
            return None;
        }
        let (low, plus, high) = ram.sizes();
        Some(Ad8088 {
            cpu: Cpu8088::default(),
            board: Board {
                ram,
                low: vec![0; low],
                plus: vec![0; plus],
                high: vec![0; high],
                rom: rom.to_vec(),
                busy: false,
                data: 0,
                port: 0,
                slot: None,
            },
            credit: 0,
        })
    }

    pub fn cpu(&self) -> &Cpu8088 {
        &self.cpu
    }

    /// Runs the 8088 while the Apple II runs `cycles_6502` cycles; `bus` is the Apple II bus.
    pub fn clock(&mut self, cycles_6502: u32, bus: &mut dyn apple2_cpu::Bus) {
        self.run(cycles_6502, APPLE_HZ, bus);
    }

    fn run(&mut self, cycles_6502: u32, apple_hz: u32, bus: &mut dyn apple2_cpu::Bus) {
        self.credit += i64::from(cycles_6502) * i64::from(CPU_HZ);
        let mut card = CardBus {
            board: &mut self.board,
            apple: bus,
        };
        while self.credit > 0 {
            let clocks = self.cpu.step(&mut card).max(1);
            self.credit -= i64::from(clocks) * i64::from(apple_hz);
        }
    }

    /// Read of `$C080+slot*16+lo`: only bit 7 of port 0 means something (1 = ready).
    pub fn io_read(&mut self, lo: u8) -> u8 {
        self.board.port_read(lo)
    }

    /// Write to any of the 16 ports.
    pub fn io_write(&mut self, lo: u8, value: u8) {
        self.board.port_write(lo, value);
    }

    /// The card never drives the 6502 IRQ line.
    pub fn irq(&self) -> bool {
        false
    }

    /// Apple II RESET: the 8088 restarts in the PROM; RAM is kept.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.board.busy = false;
        self.board.data = 0;
        self.board.port = 0;
        self.credit = 0;
    }

    /// State and RAM. The PROM is configuration, not state.
    pub fn save(&self) -> Vec<u8> {
        let b = &self.board;
        let mut e = Enc::default();
        e.u8(STATE_VERSION)
            .u8(b.ram as u8)
            .bool(b.busy)
            .u8(b.data)
            .u8(b.port)
            .u64(self.credit as u64)
            .bytes(&self.cpu.save())
            .bytes(&b.low)
            .bytes(&b.plus)
            .bytes(&b.high);
        e.0
    }

    /// The memory fitted comes with the state. False, leaving the card unchanged, if the bytes
    /// are not from this card.
    pub fn load(&mut self, state: &[u8]) -> bool {
        self.try_load(state).is_some()
    }

    fn try_load(&mut self, state: &[u8]) -> Option<()> {
        let mut d = Dec::new(state);
        if d.u8()? != STATE_VERSION {
            return None;
        }
        let kind = d.u8()?;
        let ram = *Ad8088Ram::ALL.iter().find(|r| **r as u8 == kind)?;
        let (busy, data, port) = (d.bool()?, d.u8()?, d.u8()?);
        let credit = d.u64()? as i64;
        let mut cpu = [0; STATE_LEN];
        d.bytes(&mut cpu)?;
        let (low, plus, high) = ram.sizes();
        let (mut low, mut plus, mut high) = (vec![0; low], vec![0; plus], vec![0; high]);
        d.bytes(&mut low)?;
        d.bytes(&mut plus)?;
        d.bytes(&mut high)?;
        if !d.done() {
            return None;
        }
        self.cpu.load(&cpu)?;
        let b = &mut self.board;
        b.ram = ram;
        (b.busy, b.data, b.port) = (busy, data, port & 0x0F);
        (b.low, b.plus, b.high) = (low, plus, high);
        self.credit = credit;
        Some(())
    }
}

impl Card for Ad8088 {
    fn name(&self) -> &'static str {
        "ALF AD8088"
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn Any> {
        Some(self)
    }

    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }

    /// Bits 6-0 and ports 1-15 are not driven.
    fn io_read(&mut self, lo: u8, ctx: &mut CardCtx) -> u8 {
        match lo {
            0 => Ad8088::io_read(self, lo) | ctx.floating_bus & 0x7F,
            _ => ctx.floating_bus,
        }
    }

    fn io_write(&mut self, lo: u8, value: u8, _ctx: &mut CardCtx) {
        Ad8088::io_write(self, lo, value);
    }

    fn reset(&mut self, power_cycle: bool, _ctx: &mut CardCtx) {
        Ad8088::reset(self);
        if power_cycle {
            let b = &mut self.board;
            for ram in [&mut b.low, &mut b.plus, &mut b.high] {
                ram.fill(0);
            }
        }
    }

    fn has_autonomous_cpu(&self) -> bool {
        true
    }

    fn run_autonomous(&mut self, cycles: u32, apple: &mut AppleBus<'_>) {
        self.board.slot = Some(apple.slot());
        self.run(cycles, apple.apple_hz(), apple);
    }

    fn save(&self) -> Vec<u8> {
        Ad8088::save(self)
    }

    fn load(&mut self, state: &[u8]) -> bool {
        Ad8088::load(self, state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Apple(Vec<u8>);

    impl apple2_cpu::Bus for Apple {
        fn read(&mut self, addr: u16) -> u8 {
            self.0[usize::from(addr)]
        }
        fn write(&mut self, addr: u16, value: u8) {
            self.0[usize::from(addr)] = value;
        }
    }

    impl Apple {
        fn put(&mut self, at: usize, bytes: &[u8]) {
            self.0[at..at + bytes.len()].copy_from_slice(bytes);
        }

        fn words(&mut self, at: usize, words: &[u16]) {
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            self.put(at, &bytes);
        }
    }

    fn setup() -> (Ad8088, Apple) {
        let card = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap();
        (card, Apple(vec![0; 0x1_0000]))
    }

    /// Writes a port the way Apple software does: wait until ready, then store.
    fn send(card: &mut Ad8088, apple: &mut Apple, port: u8, value: u8) {
        for _ in 0..1000 {
            if card.io_read(0) & 0x80 != 0 {
                return card.io_write(port, value);
            }
            card.clock(10, apple);
        }
        panic!("card stays busy");
    }

    /// Sets address B, gives the command and waits for it to finish.
    fn command(card: &mut Ad8088, apple: &mut Apple, code: u8, b: u16) {
        let [lo, hi] = b.to_le_bytes();
        send(card, apple, 14, lo);
        send(card, apple, 15, hi);
        send(card, apple, 0, code);
        card.clock(2000, apple);
    }

    #[test]
    fn move_data_copies_the_identification_to_the_apple() {
        let (mut card, mut apple) = setup();
        apple.words(0x4000, &[0x4100, 0x1000, 0x0FEC, 0xFF00, 4]);
        command(&mut card, &mut apple, 0xFE, 0x4000);
        assert_eq!(&apple.0[0x4100..0x4104], b"OPEN");
        assert_eq!(card.io_read(0), 0x80);
    }

    #[test]
    fn set_memory_fills_a_block() {
        let (mut card, mut apple) = setup();
        apple.words(0x300, &[0x2000, 0x1000, 3]);
        apple.0[0x306] = 0xA5;
        command(&mut card, &mut apple, 0xFD, 0x300);
        assert_eq!(apple.0[0x2000..0x2004], [0xA5, 0xA5, 0xA5, 0]);
    }

    #[test]
    fn integer_math_and_overflow() {
        let (mut card, mut apple) = setup();
        let mut run = |code, operands: &[u16]| {
            apple.words(0x300, operands);
            command(&mut card, &mut apple, code, 0x300);
            let word = |i: usize| u16::from_le_bytes([apple.0[i], apple.0[i + 1]]);
            (word(0x300), word(0x302))
        };
        assert_eq!(run(0x1D, &[0xFFFF, 2]), (0xFFFE, 1));
        assert_eq!(run(0x1E, &[0xFFFF, 2]), (0xFFFE, 0xFFFF));
        // 100007 / 10
        assert_eq!(run(0x1F, &[0x86A7, 1, 10]), (10000, 7));
        // -7 / 2
        assert_eq!(run(0x20, &[0xFFF9, 0xFFFF, 2]), (0xFFFD, 0xFFFF));
        assert_eq!(run(0x1F, &[0, 1, 0]).0, 0x8000);
        assert_eq!(run(0x20, &[0, 1, 1]).0, 0x8000);
    }

    #[test]
    fn a_sequence_runs_port_writes_and_commands() {
        let (mut card, mut apple) = setup();
        apple.words(0x300, &[300, 500]);
        // ports 14/15 = $0300, then unsigned multiply, then end
        apple.put(0x800, &[14, 0x00, 15, 0x03, 0, 0x1D, 0, 0]);
        command(&mut card, &mut apple, 0xFB, 0x800);
        assert_eq!(apple.0[0x300..0x304], (300u32 * 500).to_le_bytes());
        assert_eq!(card.io_read(0), 0x80);
    }

    #[test]
    fn random_numbers_change() {
        let (mut card, mut apple) = setup();
        let mut seen = Vec::new();
        for _ in 0..4 {
            command(&mut card, &mut apple, 0xFC, 0x300);
            card.clock(321, &mut apple);
            seen.push(apple.0[0x300]);
        }
        assert!(seen.windows(2).any(|w| w[0] != w[1]), "{seen:?}");
    }

    /// Copies `program` to 0080:0000 and calls it, as CPM86 does with LOADER.CMD.
    fn start(card: &mut Ad8088, apple: &mut Apple, program: &[u8]) {
        apple.put(0x4200, program);
        apple.words(0x5700, &[0x0800, 0, 0x4200, 0x1000, program.len() as u16]);
        command(card, apple, 0xFE, 0x5700);
        apple.words(0x4000, &[0, 0x0080]);
        command(card, apple, 0xFF, 0x4000);
    }

    /// `a2bios` of bios.a86: store the function code, `OUT 0`, wait while bit 7 of `IN 1` is
    /// set, then mark $0007 and return to the PROM.
    const CALL: &[u8] = &[
        0xB8, 0x00, 0x10, // mov ax,1000h
        0x8E, 0xD8, // mov ds,ax
        0xC6, 0x06, 0x06, 0x00, 0x04, // mov byte [6],4
        0xE6, 0x00, // out 0,al
        0xE4, 0x01, // wait: in al,1
        0xA8, 0x80, // test al,80h
        0x75, 0xFA, // jnz wait
        0xC6, 0x06, 0x07, 0x00, 0x01, // mov byte [7],1
        0xCB, // retf
    ];

    #[test]
    fn a_called_program_calls_the_apple_waits_and_returns() {
        let (mut card, mut apple) = setup();
        start(&mut card, &mut apple, CALL);
        assert_eq!((apple.0[6], apple.0[7], card.io_read(0)), (4, 0, 0x80));
        card.io_write(0, 0);
        assert_eq!(card.io_read(0), 0);
        card.clock(200, &mut apple);
        assert_eq!((apple.0[7], card.io_read(0)), (1, 0x80));
    }

    #[test]
    fn a_user_command_is_called_through_the_table() {
        let (mut card, mut apple) = setup();
        // mov dx,1000h / mov ds,dx / mov [7],al / retf
        apple.put(
            0x4200,
            &[0xBA, 0x00, 0x10, 0x8E, 0xDA, 0xA2, 0x07, 0x00, 0xCB],
        );
        apple.words(0x5700, &[0x0800, 0, 0x4200, 0x1000, 9]);
        command(&mut card, &mut apple, 0xFE, 0x5700);
        // table at 0000:0900 with one entry, 0080:0000; then locations 20-24.
        apple.words(0x600, &[0, 0x0080]);
        apple.words(0x5700, &[0x0900, 0, 0x600, 0x1000, 4]);
        command(&mut card, &mut apple, 0xFE, 0x5700);
        apple.put(0x610, &[0x31, 0x00, 0x09, 0x00, 0x00]);
        apple.words(0x5700, &[0x0014, 0, 0x610, 0x1000, 5]);
        command(&mut card, &mut apple, 0xFE, 0x5700);
        command(&mut card, &mut apple, 0x30, 0);
        assert_eq!(apple.0[7], 0x30);
        command(&mut card, &mut apple, 0x31, 0);
        assert_eq!(apple.0[7], 0x30);
    }

    #[test]
    fn state_saved_in_the_middle_of_a_call_resumes_the_same() {
        let (mut card, mut apple) = setup();
        start(&mut card, &mut apple, CALL);
        let state = card.save();
        let (mut other, _) = setup();
        assert!(other.load(&state));
        assert_eq!(other.save(), state);
        other.io_write(0, 0);
        other.clock(200, &mut apple);
        assert_eq!(apple.0[7], 1);
        assert!(!other.load(&state[..state.len() - 1]));
        let mut small = Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Base).unwrap();
        assert!(small.load(&state));
        assert_eq!(small.save(), state);
    }

    #[test]
    fn memory_fitted_depends_on_the_option() {
        const PROBES: [u32; 6] = [0, 0x1FFF, 0x8000, 0x2_0000, 0x4_0000, 0xA_0000];
        for (ram, present) in [
            (Ad8088Ram::Base, [true, false, false, false, false, false]),
            (
                Ad8088Ram::Expanded,
                [true, true, false, false, false, false],
            ),
            (Ad8088Ram::Ad128k, [true, true, false, false, true, false]),
            (Ad8088Ram::Ad512k, [true, true, false, false, true, true]),
            (Ad8088Ram::Plus, [true; 6]),
        ] {
            let mut card = Ad8088::new(apple2_roms::AD8088, ram).unwrap();
            let mut apple = Apple(vec![0; 0x1_0000]);
            let mut bus = CardBus {
                board: &mut card.board,
                apple: &mut apple,
            };
            for (addr, there) in PROBES.into_iter().zip(present) {
                bus.write(addr, 0x5A);
                assert_eq!(bus.read(addr) == 0x5A, there, "{ram:?} {addr:05X}");
            }
            assert_eq!(bus.read(0xF_FFEC), b'O');
        }
    }

    #[test]
    fn the_8088_reaches_the_card_own_ports() {
        let (mut card, mut apple) = setup();
        card.board.slot = Some(5);
        let mut bus = CardBus {
            board: &mut card.board,
            apple: &mut apple,
        };
        assert_eq!(bus.read(0x1_C0D0), 0x80);
        bus.write(0x1_C0DE, 7);
        assert_eq!((bus.io_read(0), bus.io_read(1)), (7, 0x0E));
        assert_eq!(apple.0[0xC0DE], 0);
    }

    #[test]
    fn a_user_rom_must_fit_the_prom_socket() {
        assert!(Ad8088::new(&[0; 3000], Ad8088Ram::Base).is_none());
        assert!(Ad8088::new(&[0; 8192], Ad8088Ram::Base).is_none());
        assert!(Ad8088::new(&[0; 2048], Ad8088Ram::Base).is_some());
    }
}
