//! The autonomous-CPU seam, proven with a test card whose CPU is a toy.

use apple2_core::{
    AppleBus, Card, CardCtx, CpuClock, IrqSource, Machine, MachineConfig, Model, RamInit,
};
use apple2_cpu::Bus;
use std::any::Any;

const CPU_HZ: u32 = 6_000_000;
/// Cycles of one toy instruction.
const COST: u32 = 5;

/// Toy CPU with its own "RAM": it waits for a command in the latch, adds `step` to it, stores the
/// result in Apple II memory, publishes it on the reply port and raises the IRQ.
#[derive(Default, Clone, Debug, PartialEq)]
struct Toy {
    pc: u8,
    a: u8,
    executed: u64,
    command: u8,
    reply: u8,
}

struct ToyCard {
    cpu: Toy,
    clock: CpuClock,
    /// Added to the command, to tell two cards apart.
    add: u8,
    /// Apple address the result goes to.
    result: u16,
}

impl ToyCard {
    fn new(add: u8, result: u16) -> Box<ToyCard> {
        Box::new(ToyCard {
            cpu: Toy::default(),
            clock: CpuClock::new(CPU_HZ),
            add,
            result,
        })
    }
}

impl Card for ToyCard {
    fn name(&self) -> &'static str {
        "toy"
    }
    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
    fn has_autonomous_cpu(&self) -> bool {
        true
    }
    fn run_autonomous(&mut self, cycles: u32, apple: &mut AppleBus<'_>) {
        let (cpu, add, result) = (&mut self.cpu, self.add, self.result);
        let hz = apple.apple_hz();
        self.clock.run(cycles, hz, || {
            cpu.executed += 1;
            match cpu.pc {
                0 => {
                    if cpu.command != 0 {
                        cpu.a = std::mem::take(&mut cpu.command);
                        cpu.pc = 1;
                    }
                }
                1 => {
                    cpu.a = cpu.a.wrapping_add(add);
                    cpu.pc = 2;
                }
                2 => {
                    apple.write(result, cpu.a);
                    cpu.pc = 3;
                }
                _ => {
                    cpu.reply = cpu.a;
                    apple.set_irq(true);
                    cpu.pc = 0;
                }
            }
            COST
        });
    }
    fn io_read(&mut self, lo: u8, ctx: &mut CardCtx) -> u8 {
        match lo {
            1 => self.cpu.reply,
            _ => ctx.floating_bus,
        }
    }
    fn io_write(&mut self, lo: u8, value: u8, ctx: &mut CardCtx) {
        match lo {
            0 => self.cpu.command = value,
            2 => ctx.set_irq(IrqSource::of_slot(ctx.slot), false),
            _ => {}
        }
    }
    fn reset(&mut self, _power_cycle: bool, ctx: &mut CardCtx) {
        self.cpu = Toy::default();
        self.clock.set_credit(0);
        ctx.set_irq(IrqSource::of_slot(ctx.slot), false);
    }
    fn save(&self) -> Vec<u8> {
        let c = &self.cpu;
        let mut v = vec![c.pc, c.a, c.command, c.reply];
        v.extend(c.executed.to_le_bytes());
        v.extend(self.clock.credit().to_le_bytes());
        v
    }
    fn load(&mut self, s: &[u8]) -> bool {
        let Ok(s): Result<[u8; 20], _> = s.try_into() else {
            return false;
        };
        let c = &mut self.cpu;
        [c.pc, c.a, c.command, c.reply] = [s[0], s[1], s[2], s[3]];
        c.executed = u64::from_le_bytes(s[4..12].try_into().unwrap());
        self.clock
            .set_credit(i64::from_le_bytes(s[12..].try_into().unwrap()));
        true
    }
}

/// II+ with `$0300`: commands the card in slot 4, waits for the IRQ, stores the reply in `$11`.
/// The handler counts IRQs in `$20`.
fn machine(slots: &[(u8, u8, u16)]) -> Machine {
    let mut cfg = MachineConfig::for_model(Model::Apple2Plus);
    cfg.ram_init = RamInit::default();
    let mut m = Machine::new(cfg);
    for &(slot, add, result) in slots {
        assert!(m.insert_card(slot, ToyCard::new(add, result)));
    }
    let code = [
        0x58, // CLI
        0xA5, 0x20, // LDA $20
        0x85, 0x21, // STA $21
        0xA9, 0x07, // LDA #7
        0x8D, 0xC0, 0xC0, // STA $C0C0
        0xA5, 0x20, // wait: LDA $20
        0xC5, 0x21, // CMP $21
        0xF0, 0xFA, // BEQ wait
        0xAD, 0xC1, 0xC0, // LDA $C0C1
        0x85, 0x11, // STA $11
        0x4C, 0x01, 0x03, // JMP $0301
    ];
    let handler = [
        0xE6, 0x20, // INC $20
        0x8D, 0xC2, 0xC0, // STA $C0C2 (ack)
        0xA5, 0x45, // LDA $45 (the monitor saved A there)
        0x40, // RTI
    ];
    for (i, b) in code.iter().enumerate() {
        m.poke(0x300 + i as u16, *b);
    }
    for (i, b) in handler.iter().enumerate() {
        m.poke(0x340 + i as u16, *b);
    }
    m.poke(0x3FE, 0x40);
    m.poke(0x3FF, 0x03);
    m.poke(0x20, 0);
    m.cpu_mut().pc = 0x300;
    m
}

fn toy(m: &Machine, slot: u8) -> &ToyCard {
    m.card::<ToyCard>(slot).expect("toy card")
}

#[test]
fn ports_irq_and_apple_memory() {
    let mut m = machine(&[(4, 1, 0x2000)]);
    m.run_cycles(2_000);
    assert_eq!(m.peek(0x2000), 8, "the card wrote Apple II memory");
    assert_eq!(m.peek(0x11), 8, "the 6502 read the reply port");
    assert!(m.peek(0x20) > 0, "the IRQ reached the 6502");
}

#[test]
fn receives_every_cycle_at_its_own_clock() {
    let mut m = machine(&[(4, 1, 0x2000)]);
    let from = m.cycles();
    m.run_cycles(100_000);
    let apple = m.cycles() - from;
    let hz = 1_020_484u64;
    let c = toy(&m, 4);
    let used = c.cpu.executed * u64::from(COST);
    let due = apple * u64::from(CPU_HZ) / hz;
    assert!(used >= due && used < due + u64::from(COST), "{used} {due}");
}

#[test]
fn is_deterministic_and_independent_of_batching() {
    let mut a = machine(&[(4, 1, 0x2000)]);
    let mut b = machine(&[(4, 1, 0x2000)]);
    for _ in 0..3_000 {
        a.step();
    }
    let target = a.cycles();
    while b.cycles() < target {
        b.run_cycles((target - b.cycles()).min(7));
    }
    assert_eq!(a.save_state(), b.save_state());
}

#[test]
fn save_state_in_the_middle_resumes_exactly() {
    let mut a = machine(&[(4, 1, 0x2000)]);
    for _ in 0..1_234 {
        a.step();
    }
    let st = a.save_state();
    a.run_cycles(20_000);
    let mut b = machine(&[(4, 1, 0x2000)]);
    b.load_state(&st).unwrap();
    b.run_cycles(20_000);
    assert_eq!(a.save_state(), b.save_state());
}

#[test]
fn two_cards_run_side_by_side() {
    let mut m = machine(&[(4, 1, 0x2000), (5, 2, 0x2001)]);
    m.run_cycles(100);
    m.poke(0x300, 0x4C); // park the 6502
    m.poke(0x301, 0x00);
    m.poke(0x302, 0x03);
    m.cpu_mut().pc = 0x300;
    m.board_mut().memory.write(0x2001, 0);
    m.with_card(5, |c, ctx| c.io_write(0, 40, ctx));
    m.run_cycles(200);
    assert_eq!(m.peek(0x2000), 8);
    assert_eq!(m.peek(0x2001), 42);
    assert_eq!(toy(&m, 4).cpu.executed, toy(&m, 5).cpu.executed);
}

#[test]
fn writes_follow_the_current_paging() {
    let mut m = machine(&[(4, 1, 0xD000)]);
    let rom = m.peek(0xD000);
    m.run_cycles(2_000);
    assert_eq!(
        m.peek(0xD000),
        rom,
        "ROM is not writable for the card either"
    );
    assert_eq!(m.peek(0x11), 8);
}

#[test]
fn reset_reaches_the_card() {
    let mut m = machine(&[(4, 1, 0x2000)]);
    m.run_cycles(100);
    m.board_mut().interrupts.set_irq(IrqSource::Slot4, true);
    m.reset();
    assert_eq!(toy(&m, 4).cpu, Toy::default());
    assert!(!m.board().interrupts.irq_line());
}
