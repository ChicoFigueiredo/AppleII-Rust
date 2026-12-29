//! Autonomous CPUs (GLOSSARY "CPU autônoma"): a card processor that runs alongside the 6502.
//!
//! A card that returns true from [`Card::has_autonomous_cpu`](crate::Card::has_autonomous_cpu)
//! gets [`Card::run_autonomous`](crate::Card::run_autonomous) after every instruction (of the 6502
//! or of the CPU that owns the bus), with the Apple II cycles that just elapsed. During the call
//! the card is **out of its slot**, so it has `&mut self` (CPU, RAM and port latches together) and
//! the Apple II bus at the same time, with no shared ownership.

use crate::irq::IrqSource;
use crate::machine::Board;
use apple2_cpu::Bus;

/// The Apple II as an autonomous CPU sees it: the 6502's address space under the current paging,
/// soft switches and other cards included. Accesses never advance the machine's clock.
///
/// The running card is not in its slot: an access to its own `$C0n0-$C0nF`/`$Cn00` finds nobody.
/// A card whose CPU reaches its own registers must decode them itself (see [`AppleBus::is_own_io`])
/// before forwarding to this bus.
pub struct AppleBus<'a> {
    pub(crate) board: &'a mut Board,
    pub(crate) slot: u8,
}

impl AppleBus<'_> {
    /// Slot of the running card.
    pub fn slot(&self) -> u8 {
        self.slot
    }

    /// Absolute Apple II cycle counter.
    pub fn cycles(&self) -> u64 {
        self.board.cycles()
    }

    /// Apple II CPU clock in Hz (NTSC or PAL), for [`CpuClock::run`].
    pub fn apple_hz(&self) -> u32 {
        self.board.apple_hz()
    }

    /// Asserts or releases the 6502 IRQ line as this card's source ([`IrqSource::of_slot`]).
    pub fn set_irq(&mut self, asserted: bool) {
        self.board
            .interrupts
            .set_irq(IrqSource::of_slot(self.slot), asserted);
    }

    /// True if any source holds the 6502 IRQ line.
    pub fn irq_line(&self) -> bool {
        self.board.interrupts.irq_line()
    }

    /// True if `addr` is this card's device select (`$C0n0-$C0nF`) or slot ROM (`$Cn00-$CnFF`).
    pub fn is_own_io(&self, addr: u16) -> bool {
        let device = 0xC080 + u16::from(self.slot) * 16;
        addr & 0xFFF0 == device || addr >> 8 == 0xC0 + u16::from(self.slot)
    }
}

impl Bus for AppleBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.board.read(addr)
    }

    fn write(&mut self, addr: u16, value: u8) {
        self.board.write(addr, value);
    }
}

/// Converts Apple II cycles into cycles of a CPU with its own clock, keeping the remainder (and
/// the overshoot of the last instruction) in integers, so it is exactly deterministic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CpuClock {
    hz: u32,
    /// CPU cycles owed, in units of `1 / apple_hz` of a cycle. Negative after an overshoot.
    credit: i64,
}

impl CpuClock {
    pub fn new(hz: u32) -> Self {
        CpuClock { hz, credit: 0 }
    }

    pub fn hz(&self) -> u32 {
        self.hz
    }

    /// Runs `step` (one instruction; returns its cycles) until the CPU has caught up with
    /// `apple_cycles` more cycles of the Apple II. A step that returns 0 counts as 1.
    pub fn run(&mut self, apple_cycles: u32, apple_hz: u32, mut step: impl FnMut() -> u32) {
        self.credit += i64::from(apple_cycles) * i64::from(self.hz);
        while self.credit > 0 {
            self.credit -= i64::from(step().max(1)) * i64::from(apple_hz);
        }
    }

    /// Remainder, for [`Card::save`](crate::Card::save).
    pub fn credit(&self) -> i64 {
        self.credit
    }

    /// Restores [`CpuClock::credit`]; also zeroes it on reset.
    pub fn set_credit(&mut self, credit: i64) {
        self.credit = credit;
    }
}
