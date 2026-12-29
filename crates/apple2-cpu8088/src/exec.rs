//! Fetch, decode and execute, with the clock figures of the Intel manual.

use crate::alu::mask;
use crate::{Bus, Cpu8088, Rep, CF, DF, IF, OF, PF, SF, TF, ZF};

const ES: u8 = 0;
const CS: u8 = 1;
const SS: u8 = 2;
const DS: u8 = 3;

/// A ModR/M operand: register number or segment offset.
#[derive(Clone, Copy)]
enum Rm {
    Reg(u8),
    Mem { seg: u16, off: u16 },
}

fn linear(seg: u16, off: u16) -> u32 {
    ((u32::from(seg) << 4) + u32::from(off)) & 0xF_FFFF
}

impl Cpu8088 {
    fn reg16(&self, i: u8) -> u16 {
        match i & 7 {
            0 => self.ax,
            1 => self.cx,
            2 => self.dx,
            3 => self.bx,
            4 => self.sp,
            5 => self.bp,
            6 => self.si,
            _ => self.di,
        }
    }

    fn set_reg16(&mut self, i: u8, v: u16) {
        *match i & 7 {
            0 => &mut self.ax,
            1 => &mut self.cx,
            2 => &mut self.dx,
            3 => &mut self.bx,
            4 => &mut self.sp,
            5 => &mut self.bp,
            6 => &mut self.si,
            _ => &mut self.di,
        } = v;
    }

    fn reg(&self, i: u8, word: bool) -> u16 {
        if word {
            self.reg16(i)
        } else if i < 4 {
            self.reg16(i) & 0xFF
        } else {
            self.reg16(i - 4) >> 8
        }
    }

    fn set_reg(&mut self, i: u8, v: u16, word: bool) {
        if word {
            self.set_reg16(i, v);
        } else if i < 4 {
            self.set_reg16(i, (self.reg16(i) & 0xFF00) | (v & 0xFF));
        } else {
            self.set_reg16(i - 4, (self.reg16(i - 4) & 0xFF) | (v << 8));
        }
    }

    fn sreg(&self, i: u8) -> u16 {
        match i & 3 {
            ES => self.es,
            CS => self.cs,
            SS => self.ss,
            _ => self.ds,
        }
    }

    /// MOV/POP to a segment register, which also holds off interrupts for one instruction.
    fn load_sreg(&mut self, i: u8, v: u16) {
        *match i & 3 {
            ES => &mut self.es,
            CS => &mut self.cs,
            SS => &mut self.ss,
            _ => &mut self.ds,
        } = v;
        self.shadow = true;
    }

    fn fetch(&mut self, bus: &mut impl Bus) -> u8 {
        let v = bus.read(linear(self.cs, self.ip));
        self.ip = self.ip.wrapping_add(1);
        v
    }

    fn fetch16(&mut self, bus: &mut impl Bus) -> u16 {
        let lo = self.fetch(bus);
        u16::from_le_bytes([lo, self.fetch(bus)])
    }

    fn imm(&mut self, bus: &mut impl Bus, word: bool) -> u16 {
        if word {
            self.fetch16(bus)
        } else {
            u16::from(self.fetch(bus))
        }
    }

    fn read(&mut self, bus: &mut impl Bus, seg: u16, off: u16, word: bool) -> u16 {
        let lo = bus.read(linear(seg, off));
        let hi = if word {
            bus.read(linear(seg, off.wrapping_add(1)))
        } else {
            0
        };
        self.opr = u16::from_le_bytes([lo, hi]);
        self.opr
    }

    fn write(&mut self, bus: &mut impl Bus, seg: u16, off: u16, v: u16, word: bool) {
        bus.write(linear(seg, off), v as u8);
        if word {
            bus.write(linear(seg, off.wrapping_add(1)), (v >> 8) as u8);
        }
    }

    fn get(&mut self, bus: &mut impl Bus, rm: Rm, word: bool) -> u16 {
        match rm {
            Rm::Reg(r) => self.reg(r, word),
            Rm::Mem { seg, off } => self.read(bus, seg, off, word),
        }
    }

    fn put(&mut self, bus: &mut impl Bus, rm: Rm, v: u16, word: bool) {
        match rm {
            Rm::Reg(r) => self.set_reg(r, v, word),
            Rm::Mem { seg, off } => self.write(bus, seg, off, v, word),
        }
    }

    pub(crate) fn push(&mut self, bus: &mut impl Bus, v: u16) {
        self.sp = self.sp.wrapping_sub(2);
        self.write(bus, self.ss, self.sp, v, true);
    }

    fn pop(&mut self, bus: &mut impl Bus) -> u16 {
        let v = self.read(bus, self.ss, self.sp, true);
        self.sp = self.sp.wrapping_add(2);
        v
    }

    /// Interrupt entry through the vector table.
    pub(crate) fn interrupt(&mut self, bus: &mut impl Bus, vector: u8) {
        self.last_interrupt = Some(vector);
        self.intr_shadow = false;
        self.late_flags = None;
        let at = u16::from(vector) * 4;
        let ip = self.read(bus, 0, at, true);
        let cs = self.read(bus, 0, at + 2, true);
        self.push(bus, self.flags);
        self.flags &= !(IF | TF);
        self.push(bus, self.cs);
        self.push(bus, self.ip);
        (self.cs, self.ip) = (cs, ip);
    }

    /// Reads the ModR/M byte (and displacement): `(reg field, operand, EA clocks)`.
    fn modrm(&mut self, bus: &mut impl Bus, over: Option<u8>) -> (u8, Rm, u32) {
        let b = self.fetch(bus);
        let (md, reg, rm) = (b >> 6, (b >> 3) & 7, b & 7);
        if md == 3 {
            return (reg, Rm::Reg(rm), 0);
        }
        let direct = md == 0 && rm == 6;
        let (base, mut seg, t) = match rm {
            0 => (self.bx.wrapping_add(self.si), DS, 7),
            1 => (self.bx.wrapping_add(self.di), DS, 8),
            2 => (self.bp.wrapping_add(self.si), SS, 8),
            3 => (self.bp.wrapping_add(self.di), SS, 7),
            4 => (self.si, DS, 5),
            5 => (self.di, DS, 5),
            6 if direct => (0, DS, 6),
            6 => (self.bp, SS, 5),
            _ => (self.bx, DS, 5),
        };
        let disp = match md {
            1 => self.fetch(bus) as i8 as u16,
            2 => self.fetch16(bus),
            _ if direct => self.fetch16(bus),
            _ => 0,
        };
        let off = base.wrapping_add(disp);
        self.last_ea = off;
        seg = over.unwrap_or(seg);
        let ea = t + if md == 0 { 0 } else { 4 };
        (
            reg,
            Rm::Mem {
                seg: self.sreg(seg),
                off,
            },
            ea,
        )
    }

    fn jump_short(&mut self, bus: &mut impl Bus, take: bool, taken: u32, not: u32) -> u32 {
        let d = self.fetch(bus) as i8 as u16;
        if take {
            self.ip = self.ip.wrapping_add(d);
            taken
        } else {
            not
        }
    }

    fn condition(&self, cc: u8) -> bool {
        let r = match (cc >> 1) & 7 {
            0 => self.flag(OF),
            1 => self.flag(CF),
            2 => self.flag(ZF),
            3 => self.flag(CF) || self.flag(ZF),
            4 => self.flag(SF),
            5 => self.flag(PF),
            6 => self.flag(SF) != self.flag(OF),
            _ => self.flag(ZF) || self.flag(SF) != self.flag(OF),
        };
        r != (cc & 1 != 0)
    }

    pub(crate) fn execute(&mut self, bus: &mut impl Bus) -> u32 {
        if let Some(r) = self.rep {
            if (r.cs, r.start) == (self.cs, self.ip) {
                return self.string(bus, r.opcode, r.seg, Some(r));
            }
            self.rep = None;
        }
        let start = self.ip;
        let mut over = None;
        let mut rep = None;
        let mut t = 0;
        let mut op = self.fetch(bus);
        // A segment full of prefixes never ends on the chip; give the caller control back.
        for _ in 0..0x1_0000 {
            match op {
                0x26 | 0x2E | 0x36 | 0x3E => over = Some((op >> 3) & 3),
                0xF0 | 0xF1 => {}
                0xF2 | 0xF3 => rep = Some(op == 0xF3),
                _ => break,
            }
            t += 2;
            op = self.fetch(bus);
        }
        if matches!(op, 0xA4..=0xA7 | 0xAA..=0xAF) {
            return t + match rep {
                None => self.string(bus, op, over, None),
                Some(equal) => {
                    let r = Rep {
                        opcode: op,
                        equal,
                        seg: over,
                        cs: self.cs,
                        start,
                        next: self.ip,
                    };
                    self.ip = start;
                    9 + self.string(bus, op, over, Some(r))
                }
            };
        }
        t + self.opcode(bus, op, over, rep.is_some())
    }

    /// One string operation; with `rep`, one iteration of it (IP stays on the instruction until
    /// the last one).
    fn string(&mut self, bus: &mut impl Bus, op: u8, over: Option<u8>, rep: Option<Rep>) -> u32 {
        if let Some(r) = rep {
            if self.cx == 0 {
                self.ip = r.next;
                self.rep = None;
                return 0;
            }
        }
        let word = op & 1 != 0;
        let size = if word { 2u16 } else { 1 };
        let step = if self.flag(DF) {
            size.wrapping_neg()
        } else {
            size
        };
        let src = self.sreg(over.unwrap_or(DS));
        let w = if word { 4 } else { 0 };
        let repeated = rep.is_some();
        let mut compare = false;
        let t = match op & !1 {
            0xA4 => {
                let v = self.read(bus, src, self.si, word);
                self.write(bus, self.es, self.di, v, word);
                self.si = self.si.wrapping_add(step);
                self.di = self.di.wrapping_add(step);
                (if repeated { 17 } else { 18 }) + 2 * w
            }
            0xA6 => {
                let a = self.read(bus, src, self.si, word);
                let b = self.read(bus, self.es, self.di, word);
                self.alu(7, a, b, word);
                self.si = self.si.wrapping_add(step);
                self.di = self.di.wrapping_add(step);
                compare = true;
                22 + 2 * w
            }
            0xAA => {
                self.write(bus, self.es, self.di, self.ax, word);
                self.di = self.di.wrapping_add(step);
                (if repeated { 10 } else { 11 }) + w
            }
            0xAC => {
                let v = self.read(bus, src, self.si, word);
                self.set_reg(0, v, word);
                self.si = self.si.wrapping_add(step);
                (if repeated { 13 } else { 12 }) + w
            }
            _ => {
                let v = self.read(bus, self.es, self.di, word);
                self.alu(7, self.ax & mask(word), v, word);
                self.di = self.di.wrapping_add(step);
                compare = true;
                15 + w
            }
        };
        if let Some(r) = rep {
            self.cx = self.cx.wrapping_sub(1);
            let mismatch = compare && self.flag(ZF) != r.equal;
            if self.cx == 0 || mismatch {
                self.rep_done = (!mismatch).then_some(r.next);
                self.ip = r.next;
                self.rep = None;
            } else {
                self.rep = Some(r);
            }
        }
        t
    }

    /// Group 3 (F6/F7): TEST, NOT, NEG, MUL, IMUL, DIV, IDIV.
    fn group3(&mut self, bus: &mut impl Bus, over: Option<u8>, word: bool, rep: bool) -> u32 {
        let (n, rm, ea) = self.modrm(bus, over);
        let v = self.get(bus, rm, word);
        let mem = matches!(rm, Rm::Mem { .. });
        let w = if mem && word { 4 } else { 0 };
        let pick = |reg: u32, m: u32| if mem { m + ea + w } else { reg };
        match n {
            0 | 1 => {
                let imm = self.imm(bus, word);
                self.alu(4, v, imm, word);
                pick(5, 11)
            }
            2 => {
                self.put(bus, rm, !v & mask(word), word);
                pick(3, 16) + w
            }
            3 => {
                let r = self.alu(5, 0, v, word);
                self.put(bus, rm, r, word);
                pick(3, 16) + w
            }
            4 => {
                self.multiply(v, false, rep, word);
                if word {
                    pick(125, 131)
                } else {
                    pick(73, 79)
                }
            }
            5 => {
                self.multiply(v, true, rep, word);
                if word {
                    pick(141, 147)
                } else {
                    pick(89, 95)
                }
            }
            _ => {
                let signed = n == 7;
                let t = match (signed, word) {
                    (false, false) => pick(85, 91),
                    (false, true) => pick(153, 159),
                    (true, false) => pick(106, 112),
                    (true, true) => pick(174, 180),
                };
                if self.divide(v, signed, rep, word) {
                    t
                } else {
                    self.interrupt(bus, 0);
                    t + 71
                }
            }
        }
    }

    /// Groups 4 and 5 (FE/FF). The byte forms of CALL/JMP/PUSH are undocumented: they use a
    /// byte operand with FF as its high half and store one byte per stack slot.
    fn group5(&mut self, bus: &mut impl Bus, over: Option<u8>, word: bool) -> u32 {
        let (n, rm, ea) = self.modrm(bus, over);
        let mem = matches!(rm, Rm::Mem { .. });
        let w = if mem && word { 4 } else { 0 };
        let high = if word { 0 } else { 0xFF00 };
        // A byte register drives the whole word register onto the internal bus, swapped for
        // the high halves.
        let bus16 = match rm {
            Rm::Reg(r) if !word && r >= 4 => Some(self.reg16(r - 4).swap_bytes()),
            Rm::Reg(r) => Some(self.reg16(r)),
            Rm::Mem { .. } => None,
        };
        match n {
            0 | 1 => {
                let v = self.get(bus, rm, word);
                let r = self.inc_dec(v, n == 1, word);
                self.put(bus, rm, r, word);
                if mem {
                    15 + ea + 2 * w
                } else {
                    3
                }
            }
            2 => {
                let v = match bus16 {
                    Some(v) => v,
                    None => self.get(bus, rm, word) | high,
                };
                self.push_sized(bus, self.ip, word);
                self.ip = v;
                if mem {
                    25 + ea + w
                } else {
                    20
                }
            }
            3 | 5 => {
                let (offset, segment) = match rm {
                    Rm::Mem { seg, off } => (
                        self.read(bus, seg, off, word) | high,
                        self.read(bus, seg, off.wrapping_add(2), word) | high,
                    ),
                    // Undefined register form: the pointer comes from the internal address
                    // left by the previous instruction.
                    Rm::Reg(_) => {
                        let seg = self.sreg(over.unwrap_or(DS));
                        let off = self.opr;
                        let at = self.last_ea.wrapping_add(2);
                        (off, self.read(bus, seg, at, word) | high)
                    }
                };
                if n == 3 {
                    self.push_sized(bus, self.cs, word);
                    self.push_sized(bus, self.ip, word);
                }
                (self.cs, self.ip) = (segment, offset);
                match n {
                    3 => 53 + ea,
                    _ => 32 + ea,
                }
            }
            4 => {
                self.ip = match bus16 {
                    Some(v) => v,
                    None => self.get(bus, rm, word) | high,
                };
                if mem {
                    18 + ea + w
                } else {
                    11
                }
            }
            _ => {
                // PUSH SP stores the already decremented value.
                self.sp = self.sp.wrapping_sub(2);
                let v = self.get(bus, rm, word);
                self.write(bus, self.ss, self.sp, v, word);
                if mem {
                    24 + ea
                } else {
                    15
                }
            }
        }
    }

    fn push_sized(&mut self, bus: &mut impl Bus, v: u16, word: bool) {
        self.sp = self.sp.wrapping_sub(2);
        self.write(bus, self.ss, self.sp, v, word);
    }

    fn opcode(&mut self, bus: &mut impl Bus, op: u8, over: Option<u8>, rep: bool) -> u32 {
        let word = op & 1 != 0;
        match op {
            // ADD OR ADC SBB AND SUB XOR CMP
            0x00..=0x3F if op & 7 < 6 => {
                let f = op >> 3;
                if op & 7 >= 4 {
                    let imm = self.imm(bus, word);
                    let r = self.alu(f, self.ax & mask(word), imm, word);
                    self.set_reg(0, r, word);
                    return 4;
                }
                let (reg, rm, ea) = self.modrm(bus, over);
                let to_reg = op & 2 != 0;
                let v = self.get(bus, rm, word);
                let g = self.reg(reg, word);
                let (a, b) = if to_reg { (g, v) } else { (v, g) };
                let r = self.alu(f, a, b, word);
                if f != 7 {
                    if to_reg {
                        self.set_reg(reg, r, word);
                    } else {
                        self.put(bus, rm, r, word);
                    }
                }
                let w = if word { 4 } else { 0 };
                match rm {
                    Rm::Reg(_) => 3,
                    _ if to_reg || f == 7 => 9 + ea + w,
                    _ => 16 + ea + 2 * w,
                }
            }
            0x06 | 0x0E | 0x16 | 0x1E => {
                self.push(bus, self.sreg(op >> 3));
                14
            }
            0x07 | 0x0F | 0x17 | 0x1F => {
                let v = self.pop(bus);
                self.load_sreg(op >> 3, v);
                12
            }
            0x27 | 0x2F => {
                self.decimal_adjust(op == 0x2F);
                4
            }
            0x37 | 0x3F => {
                self.ascii_adjust(op == 0x3F);
                8
            }
            0x40..=0x4F => {
                let v = self.inc_dec(self.reg16(op), op & 8 != 0, true);
                self.set_reg16(op, v);
                2
            }
            0x50..=0x57 => {
                self.sp = self.sp.wrapping_sub(2);
                self.write(bus, self.ss, self.sp, self.reg16(op), true);
                15
            }
            0x58..=0x5F => {
                let v = self.pop(bus);
                self.set_reg16(op, v);
                12
            }
            // 60-6F decode like 70-7F.
            0x60..=0x7F => {
                let take = self.condition(op);
                self.jump_short(bus, take, 16, 4)
            }
            0x80..=0x83 => {
                let (f, rm, ea) = self.modrm(bus, over);
                let v = self.get(bus, rm, word);
                let imm = if op == 0x83 {
                    self.fetch(bus) as i8 as u16
                } else {
                    self.imm(bus, word)
                };
                let r = self.alu(f, v, imm, word);
                if f != 7 {
                    self.put(bus, rm, r, word);
                }
                let w = if word { 4 } else { 0 };
                match rm {
                    Rm::Reg(_) => 4,
                    _ if f == 7 => 10 + ea + w,
                    _ => 17 + ea + 2 * w,
                }
            }
            0x84 | 0x85 => {
                let (reg, rm, ea) = self.modrm(bus, over);
                let v = self.get(bus, rm, word);
                self.alu(4, v, self.reg(reg, word), word);
                match rm {
                    Rm::Reg(_) => 3,
                    _ => 9 + ea + if word { 4 } else { 0 },
                }
            }
            0x86 | 0x87 => {
                let (reg, rm, ea) = self.modrm(bus, over);
                let v = self.get(bus, rm, word);
                let g = self.reg(reg, word);
                self.put(bus, rm, g, word);
                self.set_reg(reg, v, word);
                match rm {
                    Rm::Reg(_) => 4,
                    _ => 17 + ea + if word { 8 } else { 0 },
                }
            }
            0x88..=0x8B => {
                let (reg, rm, ea) = self.modrm(bus, over);
                if op & 2 != 0 {
                    let v = self.get(bus, rm, word);
                    self.set_reg(reg, v, word);
                } else {
                    let v = self.reg(reg, word);
                    self.put(bus, rm, v, word);
                }
                match rm {
                    Rm::Reg(_) => 2,
                    _ => (if op & 2 != 0 { 8 } else { 9 }) + ea + if word { 4 } else { 0 },
                }
            }
            0x8C => {
                let (reg, rm, ea) = self.modrm(bus, over);
                let v = self.sreg(reg);
                self.put(bus, rm, v, true);
                match rm {
                    Rm::Reg(_) => 2,
                    _ => 13 + ea,
                }
            }
            0x8D => {
                let before = self.last_ea;
                let (reg, rm, ea) = self.modrm(bus, over);
                let v = match rm {
                    Rm::Mem { off, .. } => off,
                    Rm::Reg(_) => before,
                };
                self.set_reg16(reg, v);
                2 + ea
            }
            0x8E => {
                let (reg, rm, ea) = self.modrm(bus, over);
                let v = self.get(bus, rm, true);
                self.load_sreg(reg, v);
                match rm {
                    Rm::Reg(_) => 2,
                    _ => 12 + ea,
                }
            }
            0x8F => {
                let (_, rm, ea) = self.modrm(bus, over);
                let v = self.pop(bus);
                self.put(bus, rm, v, true);
                match rm {
                    Rm::Reg(_) => 12,
                    _ => 25 + ea,
                }
            }
            0x90..=0x97 => {
                let v = self.reg16(op);
                self.set_reg16(op, self.ax);
                self.ax = v;
                3
            }
            0x98 => {
                self.ax = self.ax as u8 as i8 as u16;
                2
            }
            0x99 => {
                self.dx = if self.ax & 0x8000 != 0 { 0xFFFF } else { 0 };
                5
            }
            0x9A => {
                let ip = self.fetch16(bus);
                let cs = self.fetch16(bus);
                self.push(bus, self.cs);
                self.push(bus, self.ip);
                (self.cs, self.ip) = (cs, ip);
                36
            }
            0x9B => {
                if self.busy {
                    // Keep polling; interrupts are taken between polls.
                    self.ip = self.ip.wrapping_sub(1);
                    return 5;
                }
                3
            }
            0x9C => {
                self.push(bus, self.flags);
                14
            }
            0x9D => {
                let old = self.flags;
                let v = self.pop(bus);
                self.set_flags(v);
                self.late_flags = Some(old);
                self.trap_delay = old & TF == 0 && self.flag(TF);
                12
            }
            0x9E => {
                let v = (self.flags & 0xFF00) | (self.ax >> 8);
                self.set_flags(v);
                4
            }
            0x9F => {
                self.ax = (self.ax & 0xFF) | (self.flags << 8);
                4
            }
            0xA0..=0xA3 => {
                let off = self.fetch16(bus);
                self.last_ea = off;
                let seg = self.sreg(over.unwrap_or(DS));
                if op & 2 != 0 {
                    self.write(bus, seg, off, self.ax, word);
                } else {
                    let v = self.read(bus, seg, off, word);
                    self.set_reg(0, v, word);
                }
                10 + if word { 4 } else { 0 }
            }
            0xA8 | 0xA9 => {
                let imm = self.imm(bus, word);
                self.alu(4, self.ax & mask(word), imm, word);
                4
            }
            0xB0..=0xBF => {
                let word = op & 8 != 0;
                let imm = self.imm(bus, word);
                self.set_reg(op & 7, imm, word);
                4
            }
            // RET (C0/C1 = C2/C3) and RETF (C8/C9 = CA/CB).
            0xC0..=0xC3 | 0xC8..=0xCB => {
                let far = op & 8 != 0;
                let release = if op & 1 == 0 { self.fetch16(bus) } else { 0 };
                self.ip = self.pop(bus);
                if far {
                    self.cs = self.pop(bus);
                }
                self.sp = self.sp.wrapping_add(release);
                match (far, op & 1 == 0) {
                    (false, false) => 20,
                    (false, true) => 24,
                    (true, false) => 34,
                    (true, true) => 33,
                }
            }
            0xC4 | 0xC5 => {
                let before = self.last_ea;
                let (reg, rm, ea) = self.modrm(bus, over);
                let (off, segment) = match rm {
                    Rm::Mem { seg, off } => (
                        self.read(bus, seg, off, true),
                        self.read(bus, seg, off.wrapping_add(2), true),
                    ),
                    Rm::Reg(_) => {
                        let seg = self.sreg(over.unwrap_or(DS));
                        let off = self.opr;
                        (off, self.read(bus, seg, before.wrapping_add(2), true))
                    }
                };
                self.set_reg16(reg, off);
                *if op == 0xC4 {
                    &mut self.es
                } else {
                    &mut self.ds
                } = segment;
                24 + ea
            }
            0xC6 | 0xC7 => {
                let (_, rm, ea) = self.modrm(bus, over);
                let imm = self.imm(bus, word);
                self.put(bus, rm, imm, word);
                match rm {
                    Rm::Reg(_) => 4,
                    _ => 10 + ea + if word { 4 } else { 0 },
                }
            }
            0xCC => {
                self.interrupt(bus, 3);
                72
            }
            0xCD => {
                let n = self.fetch(bus);
                self.interrupt(bus, n);
                71
            }
            0xCE => {
                if self.flag(OF) {
                    self.interrupt(bus, 4);
                    73
                } else {
                    4
                }
            }
            0xCF => {
                self.ip = self.pop(bus);
                self.cs = self.pop(bus);
                let v = self.pop(bus);
                self.set_flags(v);
                44
            }
            0xD0..=0xD3 => {
                let by_cl = op & 2 != 0;
                let count = if by_cl { self.cx as u8 } else { 1 };
                let (f, rm, ea) = self.modrm(bus, over);
                let v = self.get(bus, rm, word);
                let r = self.shift(f, v, count, word);
                self.put(bus, rm, r, word);
                let bits = if by_cl { 4 * u32::from(count) } else { 0 };
                let w = if word { 8 } else { 0 };
                match (rm, by_cl) {
                    (Rm::Reg(_), false) => 2,
                    (Rm::Reg(_), true) => 8 + bits,
                    (_, false) => 15 + ea + w,
                    (_, true) => 20 + ea + w + bits,
                }
            }
            0xD4 => {
                let base = self.fetch(bus);
                if self.aam(base) {
                    83
                } else {
                    self.interrupt(bus, 0);
                    83 + 71
                }
            }
            0xD5 => {
                let base = self.fetch(bus);
                self.aad(base);
                60
            }
            0xD6 => {
                self.set_reg(0, if self.flag(CF) { 0xFF } else { 0 }, false);
                4
            }
            0xD7 => {
                let seg = self.sreg(over.unwrap_or(DS));
                let off = self.bx.wrapping_add(self.ax & 0xFF);
                let v = self.read(bus, seg, off, false);
                self.set_reg(0, v, false);
                11
            }
            // ESC: without an 8087 only the operand address is produced (and read).
            0xD8..=0xDF => {
                let (_, rm, ea) = self.modrm(bus, over);
                match rm {
                    Rm::Reg(_) => 2,
                    _ => {
                        self.get(bus, rm, true);
                        12 + ea
                    }
                }
            }
            0xE0..=0xE2 => {
                self.cx = self.cx.wrapping_sub(1);
                let (extra, taken, not) = match op {
                    0xE0 => (!self.flag(ZF), 19, 5),
                    0xE1 => (self.flag(ZF), 18, 6),
                    _ => (true, 17, 5),
                };
                let take = self.cx != 0 && extra;
                self.jump_short(bus, take, taken, not)
            }
            0xE3 => {
                let take = self.cx == 0;
                self.jump_short(bus, take, 18, 6)
            }
            0xE4..=0xE7 | 0xEC..=0xEF => {
                let dx = op & 8 != 0;
                let port = if dx {
                    self.dx
                } else {
                    u16::from(self.fetch(bus))
                };
                let next = port.wrapping_add(1);
                if op & 2 != 0 {
                    bus.io_write(port, self.ax as u8);
                    if word {
                        bus.io_write(next, (self.ax >> 8) as u8);
                    }
                } else {
                    let lo = bus.io_read(port);
                    let hi = if word { bus.io_read(next) } else { 0 };
                    self.set_reg(0, u16::from_le_bytes([lo, hi]), word);
                }
                (if dx { 8 } else { 10 }) + if word { 4 } else { 0 }
            }
            0xE8 => {
                let d = self.fetch16(bus);
                self.push(bus, self.ip);
                self.ip = self.ip.wrapping_add(d);
                23
            }
            0xE9 => {
                let d = self.fetch16(bus);
                self.ip = self.ip.wrapping_add(d);
                15
            }
            0xEA => {
                let ip = self.fetch16(bus);
                let cs = self.fetch16(bus);
                (self.cs, self.ip) = (cs, ip);
                15
            }
            0xEB => self.jump_short(bus, true, 15, 15),
            0xF4 => {
                self.halted = true;
                2
            }
            0xF5 => {
                self.flags ^= CF;
                2
            }
            0xF6 | 0xF7 => self.group3(bus, over, word, rep),
            0xF8 | 0xF9 => {
                self.put_flag(CF, word);
                2
            }
            0xFA => {
                self.intr_shadow = self.flag(IF);
                self.put_flag(IF, false);
                2
            }
            0xFB => {
                self.late_flags = Some(self.flags);
                self.put_flag(IF, true);
                2
            }
            0xFC | 0xFD => {
                self.put_flag(DF, word);
                2
            }
            0xFE | 0xFF => self.group5(bus, over, word),
            // Prefixes and string opcodes are consumed by `execute`.
            _ => 2,
        }
    }
}
