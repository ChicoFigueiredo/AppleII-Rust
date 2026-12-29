//! Motorola MC6809E interpreter (no HD6309 extensions).
//!
//! Every machine cycle is one [`Bus`] access, dead cycles included (reads of `$FFFF` or of the
//! instruction stream), so [`Cpu6809::step`] counts cycles by counting accesses. The exceptions
//! are the idle cycles of `SYNC`/`CWAI` and one internal cycle of the undocumented opcode `$38`.
//! Dead-cycle addresses follow the MAME m6809 model recorded by the neetandev/m6809 vectors.
//!
//! Undocumented opcodes never panic and behave as in the MAME m6809 core (`m6809.lst`,
//! `base6x09.lst`, BSD-3, Nathan Woods; semantics re-implemented here): the `$01/$02/$05/$0B/$4E/$5E`
//! families, `$18`, `$1B`, `$38`, `$3E`, `$10 3E`, `$11 3E`, store-immediate, 16-bit "add and
//! discard", and `$14/$15/$CD` (test mode that walks the address bus until reset). A `$10`/`$11`
//! prefix before an opcode that has no prefixed form is ignored.
//!
//! David Banks' hardware observations ("Undocumented 6809 Behaviours") differ from MAME, which
//! wins here because the vectors check it: `$18` takes 3 cycles and also gates Z into V,
//! `$11` "add and discard" sees `$FF` in the high byte of U, store-immediate sets flags from
//! internal state, and `DAA` leaves V = C xor N instead of 0 (undefined in the datasheet).
//!
//! `TFR`/`EXG` from an 8-bit to a 16-bit register puts `$FF` in the high byte.
//!
//! Interrupts are sampled between instructions: NMI (edge, ignored until the program has loaded
//! `S`), then FIRQ and IRQ (levels, masked by F and I).

#![forbid(unsafe_code)]

/// Carry.
pub const CC_C: u8 = 0x01;
/// Overflow.
pub const CC_V: u8 = 0x02;
/// Zero.
pub const CC_Z: u8 = 0x04;
/// Negative.
pub const CC_N: u8 = 0x08;
/// IRQ mask.
pub const CC_I: u8 = 0x10;
/// Half carry.
pub const CC_H: u8 = 0x20;
/// FIRQ mask.
pub const CC_F: u8 = 0x40;
/// Entire state was stacked.
pub const CC_E: u8 = 0x80;

const VEC_SWI3: u16 = 0xFFF2;
const VEC_SWI2: u16 = 0xFFF4;
const VEC_FIRQ: u16 = 0xFFF6;
const VEC_IRQ: u16 = 0xFFF8;
const VEC_SWI: u16 = 0xFFFA;
const VEC_NMI: u16 = 0xFFFC;
const VEC_RESET: u16 = 0xFFFE;

/// What the 6809 sees: 64K of memory and memory-mapped devices.
pub trait Bus {
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, value: u8);
}

/// What the CPU is doing between instructions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Run {
    #[default]
    Running,
    /// `SYNC`: waiting for any interrupt line.
    Sync,
    /// `CWAI`: state already stacked, waiting for an unmasked interrupt.
    Cwai,
    /// Undocumented `$14`/`$15`/`$CD`: only reset gets out.
    FreeRun,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cpu6809 {
    pub a: u8,
    pub b: u8,
    pub x: u16,
    pub y: u16,
    pub u: u16,
    pub s: u16,
    pub pc: u16,
    pub dp: u8,
    pub cc: u8,
    pub run: Run,
    irq_line: bool,
    firq_line: bool,
    nmi_pending: bool,
    nmi_armed: bool,
    clk: u32,
}

/// Addressing mode after effective-address calculation.
#[derive(Clone, Copy)]
enum Operand {
    Imm,
    Mem(u16),
    A,
    B,
}

fn sext(v: u8) -> u16 {
    v as i8 as u16
}

impl Cpu6809 {
    /// Length of [`Cpu6809::save`].
    pub const STATE_LEN: usize = 16;

    pub fn new() -> Self {
        Self::default()
    }

    /// Fetches the reset vector, sets I and F, clears DP and disarms NMI.
    pub fn reset<M: Bus + ?Sized>(&mut self, bus: &mut M) {
        self.dp = 0;
        self.cc |= CC_I | CC_F;
        self.run = Run::Running;
        self.nmi_pending = false;
        self.nmi_armed = false;
        self.pc = self.read16(bus, VEC_RESET);
        self.clk = 0;
    }

    /// Sets the level of the IRQ line.
    pub fn irq(&mut self, asserted: bool) {
        self.irq_line = asserted;
    }

    /// Sets the level of the FIRQ line.
    pub fn firq(&mut self, asserted: bool) {
        self.firq_line = asserted;
    }

    /// Raises an NMI edge. Lost if `S` has not been loaded since reset.
    pub fn nmi(&mut self) {
        self.nmi_pending |= self.nmi_armed;
    }

    /// Runs one instruction, one interrupt entry or one waiting cycle and returns its length in
    /// cycles.
    pub fn step<M: Bus + ?Sized>(&mut self, bus: &mut M) -> u32 {
        self.clk = 0;
        match self.run {
            Run::Running => {
                if let Some(vector) = self.pending() {
                    self.interrupt(bus, vector);
                } else {
                    let op = self.fetch(bus);
                    self.execute(bus, op);
                }
            }
            Run::Sync => {
                self.clk = 1;
                // Two cycles to resume: SYNC takes at least 4 (datasheet).
                if self.nmi_pending || self.firq_line || self.irq_line {
                    self.clk = 2;
                    self.run = Run::Running;
                }
            }
            Run::Cwai => match self.pending() {
                Some(vector) => {
                    self.run = Run::Running;
                    self.acknowledge(vector);
                    self.cc |= if vector == VEC_IRQ { CC_I } else { CC_I | CC_F };
                    self.jump_vector(bus, vector);
                }
                None => self.clk = 1,
            },
            Run::FreeRun => {
                self.fetch(bus);
            }
        }
        std::mem::take(&mut self.clk)
    }

    /// Registers, wait state and interrupt inputs, little-endian.
    pub fn save(&self) -> [u8; Self::STATE_LEN] {
        let mut out = [0; Self::STATE_LEN];
        out[..4].copy_from_slice(&[self.a, self.b, self.dp, self.cc]);
        let words = [self.x, self.y, self.u, self.s, self.pc];
        for (i, w) in words.iter().enumerate() {
            out[4 + 2 * i..6 + 2 * i].copy_from_slice(&w.to_le_bytes());
        }
        out[14] = self.run as u8;
        out[15] = u8::from(self.irq_line)
            | u8::from(self.firq_line) << 1
            | u8::from(self.nmi_pending) << 2
            | u8::from(self.nmi_armed) << 3;
        out
    }

    /// Restores [`Cpu6809::save`]; `None` (and no change) if `data` is not a valid state.
    pub fn load(&mut self, data: &[u8]) -> Option<()> {
        let d: &[u8; Self::STATE_LEN] = data.try_into().ok()?;
        let run = match d[14] {
            0 => Run::Running,
            1 => Run::Sync,
            2 => Run::Cwai,
            3 => Run::FreeRun,
            _ => return None,
        };
        let word = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]);
        [self.a, self.b, self.dp, self.cc] = [d[0], d[1], d[2], d[3]];
        (self.x, self.y, self.u, self.s, self.pc) = (word(4), word(6), word(8), word(10), word(12));
        self.run = run;
        self.irq_line = d[15] & 1 != 0;
        self.firq_line = d[15] & 2 != 0;
        self.nmi_pending = d[15] & 4 != 0;
        self.nmi_armed = d[15] & 8 != 0;
        Some(())
    }

    // Bus cycles.

    fn read<M: Bus + ?Sized>(&mut self, bus: &mut M, addr: u16) -> u8 {
        self.clk += 1;
        bus.read(addr)
    }

    fn write<M: Bus + ?Sized>(&mut self, bus: &mut M, addr: u16, v: u8) {
        self.clk += 1;
        bus.write(addr, v);
    }

    fn read16<M: Bus + ?Sized>(&mut self, bus: &mut M, addr: u16) -> u16 {
        let hi = self.read(bus, addr);
        let lo = self.read(bus, addr.wrapping_add(1));
        u16::from_be_bytes([hi, lo])
    }

    fn fetch<M: Bus + ?Sized>(&mut self, bus: &mut M) -> u8 {
        let v = self.read(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
        v
    }

    fn fetch16<M: Bus + ?Sized>(&mut self, bus: &mut M) -> u16 {
        let hi = self.fetch(bus);
        let lo = self.fetch(bus);
        u16::from_be_bytes([hi, lo])
    }

    /// Dead cycle that reads the next instruction byte.
    fn peek<M: Bus + ?Sized>(&mut self, bus: &mut M) -> u8 {
        self.read(bus, self.pc)
    }

    /// `n` dead cycles with VMA low (the bus shows `$FFFF`).
    fn vma<M: Bus + ?Sized>(&mut self, bus: &mut M, n: u32) {
        for _ in 0..n {
            self.read(bus, 0xFFFF);
        }
    }

    // Registers.

    fn d(&self) -> u16 {
        u16::from_be_bytes([self.a, self.b])
    }

    fn set_d(&mut self, v: u16) {
        [self.a, self.b] = v.to_be_bytes();
    }

    fn load_s(&mut self, v: u16) {
        self.s = v;
        self.nmi_armed = true;
    }

    /// `TFR`/`EXG` source.
    fn reg(&self, code: u8) -> u16 {
        match code & 0x0F {
            0 => self.d(),
            1 => self.x,
            2 => self.y,
            3 => self.u,
            4 => self.s,
            5 => self.pc,
            8 => 0xFF00 | u16::from(self.a),
            9 => 0xFF00 | u16::from(self.b),
            10 => 0xFF00 | u16::from(self.cc),
            11 => 0xFF00 | u16::from(self.dp),
            _ => 0xFFFF,
        }
    }

    /// `TFR`/`EXG` destination; unassigned codes are discarded.
    fn set_reg(&mut self, code: u8, v: u16) {
        match code & 0x0F {
            0 => self.set_d(v),
            1 => self.x = v,
            2 => self.y = v,
            3 => self.u = v,
            4 => self.load_s(v),
            5 => self.pc = v,
            8 => self.a = v as u8,
            9 => self.b = v as u8,
            10 => self.cc = v as u8,
            11 => self.dp = v as u8,
            _ => {}
        }
    }

    // Flags.

    fn flags(&mut self, mask: u8, value: u8) {
        self.cc = (self.cc & !mask) | (value & mask);
    }

    fn flag(&mut self, f: u8, on: bool) {
        self.flags(f, if on { f } else { 0 });
    }

    fn nz8(&mut self, v: u8) {
        self.flag(CC_N, v & 0x80 != 0);
        self.flag(CC_Z, v == 0);
    }

    fn nz16(&mut self, v: u16) {
        self.flag(CC_N, v & 0x8000 != 0);
        self.flag(CC_Z, v == 0);
    }

    /// Loads, stores and logic: N and Z from the value, V cleared.
    fn logic8(&mut self, v: u8) -> u8 {
        self.nz8(v);
        self.cc &= !CC_V;
        v
    }

    fn logic16(&mut self, v: u16) -> u16 {
        self.nz16(v);
        self.cc &= !CC_V;
        v
    }

    fn add8(&mut self, a: u8, b: u8, carry: u8) -> u8 {
        let r = u16::from(a) + u16::from(b) + u16::from(carry);
        let v = r as u8;
        self.nz8(v);
        self.flag(CC_C, r > 0xFF);
        self.flag(CC_V, (a ^ v) & (b ^ v) & 0x80 != 0);
        self.flag(CC_H, (a ^ b ^ v) & 0x10 != 0);
        v
    }

    /// H is documented as undefined for subtractions and is left alone.
    fn sub8(&mut self, a: u8, b: u8, borrow: u8) -> u8 {
        let r = u16::from(a)
            .wrapping_sub(u16::from(b))
            .wrapping_sub(u16::from(borrow));
        let v = r as u8;
        self.nz8(v);
        self.flag(CC_C, r > 0xFF);
        self.flag(CC_V, (a ^ b) & (a ^ v) & 0x80 != 0);
        v
    }

    fn add16(&mut self, a: u16, b: u16) -> u16 {
        let (v, c) = a.overflowing_add(b);
        self.nz16(v);
        self.flag(CC_C, c);
        self.flag(CC_V, (a ^ v) & (b ^ v) & 0x8000 != 0);
        v
    }

    fn sub16(&mut self, a: u16, b: u16) -> u16 {
        let (v, c) = a.overflowing_sub(b);
        self.nz16(v);
        self.flag(CC_C, c);
        self.flag(CC_V, (a ^ b) & (a ^ v) & 0x8000 != 0);
        v
    }

    fn daa(&mut self) {
        let (msn, lsn) = (self.a & 0xF0, self.a & 0x0F);
        let mut adjust = 0;
        if lsn > 9 || self.cc & CC_H != 0 {
            adjust |= 0x06;
        }
        if msn > 0x90 || self.cc & CC_C != 0 || (msn > 0x80 && lsn > 9) {
            adjust |= 0x60;
        }
        let r = u16::from(self.a) + adjust;
        self.a = self.logic8(r as u8);
        if r > 0xFF {
            self.cc |= CC_C;
        }
    }

    // Interrupts.

    fn pending(&self) -> Option<u16> {
        if self.nmi_pending {
            Some(VEC_NMI)
        } else if self.firq_line && self.cc & CC_F == 0 {
            Some(VEC_FIRQ)
        } else if self.irq_line && self.cc & CC_I == 0 {
            Some(VEC_IRQ)
        } else {
            None
        }
    }

    fn acknowledge(&mut self, vector: u16) {
        if vector == VEC_NMI {
            self.nmi_pending = false;
        }
    }

    fn interrupt<M: Bus + ?Sized>(&mut self, bus: &mut M, vector: u16) {
        self.acknowledge(vector);
        self.peek(bus);
        self.peek(bus);
        self.vma(bus, 1);
        let (mask, set) = match vector {
            VEC_FIRQ => {
                self.cc &= !CC_E;
                (0x81, CC_I | CC_F)
            }
            VEC_IRQ => {
                self.cc |= CC_E;
                (0xFF, CC_I)
            }
            _ => {
                self.cc |= CC_E;
                (0xFF, CC_I | CC_F)
            }
        };
        self.push(bus, false, mask);
        self.cc |= set;
        self.jump_vector(bus, vector);
    }

    fn jump_vector<M: Bus + ?Sized>(&mut self, bus: &mut M, vector: u16) {
        self.vma(bus, 1);
        self.pc = self.read16(bus, vector);
        self.vma(bus, 1);
    }

    /// `SWI` family: stacks the entire state, then sets `mask`. The documented three set E first;
    /// the undocumented ones do not.
    fn swi<M: Bus + ?Sized>(&mut self, bus: &mut M, vector: u16, mask: u8) {
        self.peek(bus);
        self.vma(bus, 1);
        self.push(bus, false, 0xFF);
        self.cc |= mask;
        self.jump_vector(bus, vector);
    }

    // Stacks.

    fn push8<M: Bus + ?Sized>(&mut self, bus: &mut M, user: bool, v: u8) {
        let sp = if user { &mut self.u } else { &mut self.s };
        *sp = sp.wrapping_sub(1);
        let addr = *sp;
        self.write(bus, addr, v);
    }

    fn push16<M: Bus + ?Sized>(&mut self, bus: &mut M, user: bool, v: u16) {
        self.push8(bus, user, v as u8);
        self.push8(bus, user, (v >> 8) as u8);
    }

    fn pull8<M: Bus + ?Sized>(&mut self, bus: &mut M, user: bool) -> u8 {
        let sp = if user { &mut self.u } else { &mut self.s };
        let addr = *sp;
        *sp = addr.wrapping_add(1);
        self.read(bus, addr)
    }

    fn pull16<M: Bus + ?Sized>(&mut self, bus: &mut M, user: bool) -> u16 {
        let hi = self.pull8(bus, user);
        let lo = self.pull8(bus, user);
        u16::from_be_bytes([hi, lo])
    }

    /// `PSHS`/`PSHU` register list, on the U stack if `user`.
    fn push<M: Bus + ?Sized>(&mut self, bus: &mut M, user: bool, mask: u8) {
        if mask & 0x80 != 0 {
            self.push16(bus, user, self.pc);
        }
        if mask & 0x40 != 0 {
            self.push16(bus, user, if user { self.s } else { self.u });
        }
        if mask & 0x20 != 0 {
            self.push16(bus, user, self.y);
        }
        if mask & 0x10 != 0 {
            self.push16(bus, user, self.x);
        }
        for (bit, v) in [
            (0x08, self.dp),
            (0x04, self.b),
            (0x02, self.a),
            (0x01, self.cc),
        ] {
            if mask & bit != 0 {
                self.push8(bus, user, v);
            }
        }
    }

    /// `PULS`/`PULU` register list, ending with the dead read of the stack top.
    fn pull<M: Bus + ?Sized>(&mut self, bus: &mut M, user: bool, mask: u8) {
        if mask & 0x01 != 0 {
            self.cc = self.pull8(bus, user);
        }
        if mask & 0x02 != 0 {
            self.a = self.pull8(bus, user);
        }
        if mask & 0x04 != 0 {
            self.b = self.pull8(bus, user);
        }
        if mask & 0x08 != 0 {
            self.dp = self.pull8(bus, user);
        }
        if mask & 0x10 != 0 {
            self.x = self.pull16(bus, user);
        }
        if mask & 0x20 != 0 {
            self.y = self.pull16(bus, user);
        }
        if mask & 0x40 != 0 {
            let v = self.pull16(bus, user);
            if user {
                self.load_s(v);
            } else {
                self.u = v;
            }
        }
        if mask & 0x80 != 0 {
            self.pc = self.pull16(bus, user);
        }
        let top = if user { self.u } else { self.s };
        self.read(bus, top);
    }

    // Addressing.

    fn direct<M: Bus + ?Sized>(&mut self, bus: &mut M) -> u16 {
        let lo = self.fetch(bus);
        self.vma(bus, 1);
        u16::from_be_bytes([self.dp, lo])
    }

    fn extended<M: Bus + ?Sized>(&mut self, bus: &mut M) -> u16 {
        let ea = self.fetch16(bus);
        self.vma(bus, 1);
        ea
    }

    fn index_reg(&mut self, post: u8) -> &mut u16 {
        match post >> 5 & 3 {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.u,
            _ => &mut self.s,
        }
    }

    fn indexed<M: Bus + ?Sized>(&mut self, bus: &mut M) -> u16 {
        let post = self.fetch(bus);
        let base = *self.index_reg(post);
        if post & 0x80 == 0 {
            // 5-bit signed offset.
            let off = u16::from(post & 0x1F);
            let off = if post & 0x10 != 0 { off | 0xFFE0 } else { off };
            self.peek(bus);
            self.vma(bus, 1);
            return base.wrapping_add(off);
        }
        let ea = match post & 0x0F {
            // ,R+ ,R++ ,-R ,--R
            0x0..=0x3 => {
                let n = u16::from(post & 1) + 1;
                let (ea, new) = if post & 2 == 0 {
                    (base, base.wrapping_add(n))
                } else {
                    (base.wrapping_sub(n), base.wrapping_sub(n))
                };
                *self.index_reg(post) = new;
                self.peek(bus);
                self.vma(bus, u32::from(n) + 1);
                ea
            }
            0x4 => {
                self.peek(bus);
                base
            }
            0x5 | 0x6 => {
                let acc = if post & 0x0F == 5 { self.b } else { self.a };
                self.peek(bus);
                self.vma(bus, 1);
                base.wrapping_add(sext(acc))
            }
            0x8 => {
                let off = sext(self.fetch(bus));
                self.peek(bus);
                base.wrapping_add(off)
            }
            0x9 => {
                let off = self.fetch16(bus);
                self.vma(bus, 3);
                base.wrapping_add(off)
            }
            0xB => {
                self.peek(bus);
                self.read(bus, self.pc.wrapping_add(1));
                self.vma(bus, 3);
                base.wrapping_add(self.d())
            }
            0xC => {
                let off = sext(self.fetch(bus));
                self.vma(bus, 1);
                self.pc.wrapping_add(off)
            }
            0xD => {
                let off = self.fetch16(bus);
                self.vma(bus, 4);
                self.pc.wrapping_add(off)
            }
            0xF => {
                let ea = self.fetch16(bus);
                self.vma(bus, 1);
                ea
            }
            // Undefined postbytes (low nibble 7, A, E).
            _ => 0,
        };
        if post & 0x10 == 0 {
            return ea;
        }
        let target = self.read16(bus, ea);
        self.vma(bus, 1);
        target
    }

    /// Operand of the `$80-$FF` opcodes, from bits 4-5.
    fn operand<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8) -> Operand {
        match op >> 4 & 3 {
            0 => Operand::Imm,
            1 => Operand::Mem(self.direct(bus)),
            2 => Operand::Mem(self.indexed(bus)),
            _ => Operand::Mem(self.extended(bus)),
        }
    }

    fn get8<M: Bus + ?Sized>(&mut self, bus: &mut M, o: Operand) -> u8 {
        match o {
            Operand::Imm => self.fetch(bus),
            Operand::Mem(ea) => self.read(bus, ea),
            Operand::A => self.a,
            Operand::B => self.b,
        }
    }

    fn get16<M: Bus + ?Sized>(&mut self, bus: &mut M, o: Operand) -> u16 {
        match o {
            Operand::Mem(ea) => self.read16(bus, ea),
            _ => self.fetch16(bus),
        }
    }

    // Instructions.

    /// Read-modify-write group: `$00-$0F` and `$40-$7F`.
    fn unary<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8) {
        let target = match op >> 4 {
            0x0 => Operand::Mem(self.direct(bus)),
            0x4 => Operand::A,
            0x5 => Operand::B,
            0x6 => Operand::Mem(self.indexed(bus)),
            _ => Operand::Mem(self.extended(bus)),
        };
        let mut f = op & 0x0F;
        match (f, target) {
            (0xE, Operand::Mem(ea)) => {
                self.pc = ea;
                return;
            }
            // XNC: COM if carry, else NEG.
            (0x2, _) => f = if self.cc & CC_C != 0 { 0x3 } else { 0x0 },
            _ => {}
        }
        let m = self.get8(bus, target);
        let carry = self.cc & CC_C;
        let r = match f {
            0x0 | 0x1 => self.sub8(0, m, 0),
            0x3 => {
                self.cc |= CC_C;
                self.logic8(!m)
            }
            0x4..=0x7 => {
                let r = match f {
                    0x6 => m >> 1 | carry << 7,
                    0x7 => (m as i8 >> 1) as u8,
                    _ => m >> 1,
                };
                self.flag(CC_C, m & 1 != 0);
                self.nz8(r);
                r
            }
            0x8 | 0x9 => {
                let r = m << 1 | if f == 0x9 { carry } else { 0 };
                self.flag(CC_C, m & 0x80 != 0);
                self.flag(CC_V, (m ^ m << 1) & 0x80 != 0);
                self.nz8(r);
                r
            }
            0xA..=0xC => {
                let r = if f == 0xC {
                    m.wrapping_add(1)
                } else {
                    m.wrapping_sub(1)
                };
                // XDEC also sets C unless the operand was zero.
                if f == 0xB {
                    self.flag(CC_C, m != 0);
                }
                self.nz8(r);
                self.flag(CC_V, m == if f == 0xC { 0x7F } else { 0x80 });
                r
            }
            0xD => {
                self.logic8(m);
                let dead = if matches!(target, Operand::Mem(_)) {
                    2
                } else {
                    1
                };
                self.vma(bus, dead);
                return;
            }
            // CLR; the undocumented $4E/$5E keep C.
            _ => {
                if f == 0xF {
                    self.cc &= !CC_C;
                }
                self.logic8(0)
            }
        };
        self.peek(bus);
        match target {
            Operand::Mem(ea) => self.write(bus, ea, r),
            Operand::A => self.a = r,
            Operand::B => self.b = r,
            Operand::Imm => {}
        }
    }

    fn condition(&self, op: u8) -> bool {
        let c = self.cc & CC_C != 0;
        let z = self.cc & CC_Z != 0;
        let v = self.cc & CC_V != 0;
        let n = self.cc & CC_N != 0;
        let holds = match op >> 1 & 7 {
            0 => true,
            1 => !(c || z),
            2 => !c,
            3 => !z,
            4 => !v,
            5 => !n,
            6 => n == v,
            _ => !z && n == v,
        };
        holds != (op & 1 != 0)
    }

    fn call<M: Bus + ?Sized>(&mut self, bus: &mut M, target: u16) {
        self.push16(bus, false, self.pc);
        self.pc = target;
    }

    fn store8<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8, v: u8) {
        match self.operand(bus, op) {
            Operand::Mem(ea) => {
                self.logic8(v);
                self.write(bus, ea, v);
            }
            // Undocumented store immediate: skips the operand byte.
            _ => {
                self.fetch(bus);
                self.logic8(v);
            }
        }
    }

    /// The register is sampled after addressing, so `STX ,X++` stores the updated `X`.
    fn store16<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8, reg: fn(&Self) -> u16) {
        let o = self.operand(bus, op);
        let v = reg(self);
        match o {
            Operand::Mem(ea) => {
                self.write(bus, ea, (v >> 8) as u8);
                self.write(bus, ea.wrapping_add(1), v as u8);
            }
            // Undocumented store immediate: overwrites the second operand byte.
            _ => {
                self.fetch(bus);
                self.write(bus, self.pc, v as u8);
                self.pc = self.pc.wrapping_add(1);
            }
        }
        self.logic16(v);
    }

    fn load16<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8) -> u16 {
        let o = self.operand(bus, op);
        let v = self.get16(bus, o);
        self.logic16(v)
    }

    /// 16-bit arithmetic: operand, then the dead cycle.
    fn arg16<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8) -> u16 {
        let o = self.operand(bus, op);
        let v = self.get16(bus, o);
        self.peek(bus);
        v
    }

    fn execute<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8) {
        match op {
            0x10 | 0x11 => {
                let mut next = self.fetch(bus);
                while matches!(next, 0x10 | 0x11) {
                    next = self.fetch(bus);
                }
                self.prefixed(bus, op, next);
            }
            0x00..=0x0F | 0x40..=0x7F => self.unary(bus, op),
            0x12 | 0x1B => {
                self.peek(bus);
            }
            0x13 => {
                self.peek(bus);
                self.run = Run::Sync;
            }
            0x14 | 0x15 | 0xCD => self.run = Run::FreeRun,
            0x16 => self.long_branch(bus, true),
            0x17 => {
                let off = self.fetch16(bus);
                self.vma(bus, 4);
                self.call(bus, self.pc.wrapping_add(off));
            }
            0x18 => {
                let next = self.peek(bus);
                self.cc = (self.cc & next) << 1 | (self.cc & CC_Z) >> 1;
            }
            0x19 => {
                self.daa();
                self.peek(bus);
            }
            0x1A => {
                self.cc |= self.fetch(bus);
                self.peek(bus);
            }
            0x1C | 0x38 => {
                if op == 0x38 {
                    self.clk += 1;
                }
                self.cc &= self.fetch(bus);
                self.peek(bus);
            }
            0x1D => {
                let v = sext(self.b);
                self.set_d(v);
                self.nz16(v);
                self.peek(bus);
            }
            0x1E => {
                let post = self.fetch(bus);
                let (first, second) = (self.reg(post >> 4), self.reg(post));
                self.set_reg(post, first);
                self.set_reg(post >> 4, second);
                self.vma(bus, 6);
            }
            0x1F => {
                let post = self.fetch(bus);
                let v = self.reg(post >> 4);
                self.set_reg(post, v);
                self.vma(bus, 4);
            }
            0x20..=0x2F => {
                let off = sext(self.fetch(bus));
                self.vma(bus, 1);
                if self.condition(op) {
                    self.pc = self.pc.wrapping_add(off);
                }
            }
            0x30..=0x33 => {
                let ea = self.indexed(bus);
                match op {
                    0x30 => self.x = ea,
                    0x31 => self.y = ea,
                    0x32 => self.load_s(ea),
                    _ => self.u = ea,
                }
                if op < 0x32 {
                    self.flag(CC_Z, ea == 0);
                }
                self.vma(bus, 1);
            }
            0x34 | 0x36 => {
                let user = op == 0x36;
                let mask = self.fetch(bus);
                self.vma(bus, 2);
                let top = if user { self.u } else { self.s };
                self.read(bus, top);
                self.push(bus, user, mask);
            }
            0x35 | 0x37 => {
                let mask = self.fetch(bus);
                self.vma(bus, 2);
                self.pull(bus, op == 0x37, mask);
            }
            0x39 => {
                self.peek(bus);
                self.pull(bus, false, 0x80);
            }
            0x3A => {
                self.x = self.x.wrapping_add(u16::from(self.b));
                self.peek(bus);
                self.vma(bus, 1);
            }
            0x3B => {
                self.peek(bus);
                self.cc = self.pull8(bus, false);
                let mask = if self.cc & CC_E != 0 { 0xFE } else { 0x80 };
                self.pull(bus, false, mask);
            }
            0x3C => {
                self.cc &= self.fetch(bus);
                self.peek(bus);
                self.vma(bus, 1);
                self.cc |= CC_E;
                self.push(bus, false, 0xFF);
                self.run = Run::Cwai;
            }
            0x3D => {
                let r = u16::from(self.a) * u16::from(self.b);
                self.set_d(r);
                self.flag(CC_Z, r == 0);
                self.flag(CC_C, r & 0x80 != 0);
                self.peek(bus);
                self.vma(bus, 9);
            }
            0x3E => self.swi(bus, VEC_RESET, 0),
            0x3F => {
                self.cc |= CC_E;
                self.swi(bus, VEC_SWI, CC_I | CC_F);
            }
            0x8D => {
                let off = sext(self.fetch(bus));
                self.vma(bus, 3);
                self.call(bus, self.pc.wrapping_add(off));
            }
            0x9D | 0xAD | 0xBD => {
                let Operand::Mem(ea) = self.operand(bus, op) else {
                    return;
                };
                self.peek(bus);
                self.vma(bus, 1);
                self.call(bus, ea);
            }
            0x80..=0xFF => self.binary(bus, op),
        }
    }

    /// `$80-$FF`: accumulator and 16-bit register operations.
    fn binary<M: Bus + ?Sized>(&mut self, bus: &mut M, op: u8) {
        let side_b = op & 0x40 != 0;
        let acc = if side_b { self.b } else { self.a };
        let r = match op & 0x0F {
            0x3 => {
                let m = self.arg16(bus, op);
                let d = self.d();
                let v = if side_b {
                    self.add16(d, m)
                } else {
                    self.sub16(d, m)
                };
                return self.set_d(v);
            }
            0x7 => return self.store8(bus, op, acc),
            0xC if side_b => {
                let v = self.load16(bus, op);
                return self.set_d(v);
            }
            0xC => {
                let m = self.arg16(bus, op);
                self.sub16(self.x, m);
                return;
            }
            // STD; BSR and JSR are decoded by the caller.
            0xD => return self.store16(bus, op, Self::d),
            0xE => {
                let v = self.load16(bus, op);
                if side_b {
                    self.u = v;
                } else {
                    self.x = v;
                }
                return;
            }
            0xF if side_b => return self.store16(bus, op, |c| c.u),
            0xF => return self.store16(bus, op, |c| c.x),
            f => {
                let o = self.operand(bus, op);
                let m = self.get8(bus, o);
                let carry = self.cc & CC_C;
                match f {
                    0x0 => self.sub8(acc, m, 0),
                    0x1 => {
                        self.sub8(acc, m, 0);
                        return;
                    }
                    0x2 => self.sub8(acc, m, carry),
                    0x4 => self.logic8(acc & m),
                    0x5 => {
                        self.logic8(acc & m);
                        return;
                    }
                    0x6 => self.logic8(m),
                    0x8 => self.logic8(acc ^ m),
                    0x9 => self.add8(acc, m, carry),
                    0xA => self.logic8(acc | m),
                    _ => self.add8(acc, m, 0),
                }
            }
        };
        if side_b {
            self.b = r;
        } else {
            self.a = r;
        }
    }

    fn long_branch<M: Bus + ?Sized>(&mut self, bus: &mut M, taken: bool) {
        let off = self.fetch16(bus);
        self.vma(bus, 1);
        if taken {
            self.pc = self.pc.wrapping_add(off);
            self.vma(bus, 1);
        }
    }

    /// Opcodes after a `$10` or `$11` prefix.
    fn prefixed<M: Bus + ?Sized>(&mut self, bus: &mut M, page: u8, op: u8) {
        let p10 = page == 0x10;
        match (op, op & 0xCF) {
            (0x20..=0x2F, _) if p10 => {
                let taken = self.condition(op);
                self.long_branch(bus, taken);
            }
            (0x3E, _) if p10 => self.swi(bus, VEC_SWI2, 0),
            (0x3E, _) => self.swi(bus, VEC_FIRQ, 0),
            (0x3F, _) => {
                self.cc |= CC_E;
                self.swi(bus, if p10 { VEC_SWI2 } else { VEC_SWI3 }, 0);
            }
            // CMPD/CMPU.
            (_, 0x83) => {
                let m = self.arg16(bus, op);
                self.sub16(if p10 { self.d() } else { self.u }, m);
            }
            // CMPY/CMPS.
            (_, 0x8C) => {
                let m = self.arg16(bus, op);
                self.sub16(if p10 { self.y } else { self.s }, m);
            }
            // Undocumented: flags of D+M / U+M, result discarded.
            (_, 0xC3) => {
                let m = self.arg16(bus, op);
                self.add16(if p10 { self.d() } else { self.u }, m);
            }
            (_, 0x8E) if p10 => self.y = self.load16(bus, op),
            (_, 0x8F) if p10 => self.store16(bus, op, |c| c.y),
            (_, 0xCE) if p10 => {
                let v = self.load16(bus, op);
                self.load_s(v);
            }
            (_, 0xCF) if p10 => self.store16(bus, op, |c| c.s),
            // No prefixed form: the prefix is ignored.
            _ => self.execute(bus, op),
        }
    }
}
