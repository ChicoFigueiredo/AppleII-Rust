//! An autonomous CPU keeps running while the SoftCard's Z80 owns the bus.

use apple2_cards::SoftCard;
use apple2_core::{AppleBus, Card, Machine, MachineConfig, Model};
use std::any::Any;

#[derive(Default)]
struct Counter(u64);

impl Card for Counter {
    fn name(&self) -> &'static str {
        "counter"
    }
    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
    fn has_autonomous_cpu(&self) -> bool {
        true
    }
    fn run_autonomous(&mut self, cycles: u32, _apple: &mut AppleBus<'_>) {
        self.0 += u64::from(cycles);
    }
}

#[test]
fn z80_cycles_count_for_autonomous_cpus() {
    let mut m = Machine::new(MachineConfig::for_model(Model::Apple2Plus));
    assert!(m.insert_card(4, Box::new(SoftCard::new())));
    assert!(m.insert_card(5, Box::new(Counter::default())));
    // STA $C400 hands the bus to the Z80, which finds NOPs at Z80 $0000 (Apple $1000).
    for (i, b) in [0x8D, 0x00, 0xC4].into_iter().enumerate() {
        m.poke(0x300 + i as u16, b);
    }
    for a in 0x1000..0x1100 {
        m.poke(a, 0);
    }
    m.cpu_mut().pc = 0x300;
    let seen = |m: &Machine| m.card::<Counter>(5).unwrap().0;
    let (c0, s0) = (m.cycles(), seen(&m));
    m.step();
    assert_eq!(m.cpu_owner(), Some(4));
    for _ in 0..50 {
        m.step();
    }
    assert_eq!(seen(&m) - s0, m.cycles() - c0);
}
