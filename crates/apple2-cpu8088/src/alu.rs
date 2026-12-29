//! Flag arithmetic. `word` selects the operand size; values travel in `u16`.

use crate::{Cpu8088, AF, CF, OF, PF, SF, ZF};

pub(crate) fn mask(word: bool) -> u16 {
    if word {
        0xFFFF
    } else {
        0xFF
    }
}

fn msb(word: bool) -> u16 {
    if word {
        0x8000
    } else {
        0x80
    }
}

fn szp(v: u16, word: bool) -> u16 {
    let mut f = 0;
    if v & mask(word) == 0 {
        f |= ZF;
    }
    if v & msb(word) != 0 {
        f |= SF;
    }
    if (v as u8).count_ones().is_multiple_of(2) {
        f |= PF;
    }
    f
}

/// `a + b + c` with all six arithmetic flags.
fn add(a: u16, b: u16, c: u16, word: bool) -> (u16, u16) {
    let full = u32::from(a) + u32::from(b) + u32::from(c);
    let r = full as u16 & mask(word);
    let mut f = szp(r, word);
    if full > u32::from(mask(word)) {
        f |= CF;
    }
    if (a ^ b ^ r) & 0x10 != 0 {
        f |= AF;
    }
    if (a ^ r) & (b ^ r) & msb(word) != 0 {
        f |= OF;
    }
    (r, f)
}

/// `a - b - c` with all six arithmetic flags.
fn sub(a: u16, b: u16, c: u16, word: bool) -> (u16, u16) {
    let r = a.wrapping_sub(b).wrapping_sub(c) & mask(word);
    let mut f = szp(r, word);
    if u32::from(a) < u32::from(b) + u32::from(c) {
        f |= CF;
    }
    if (a ^ b ^ r) & 0x10 != 0 {
        f |= AF;
    }
    if (a ^ b) & (a ^ r) & msb(word) != 0 {
        f |= OF;
    }
    (r, f)
}

const STATUS: u16 = CF | PF | AF | ZF | SF | OF;

impl Cpu8088 {
    pub(crate) fn flag(&self, f: u16) -> bool {
        self.flags & f != 0
    }

    pub(crate) fn put_flag(&mut self, f: u16, on: bool) {
        if on {
            self.flags |= f;
        } else {
            self.flags &= !f;
        }
    }

    pub(crate) fn status(&mut self, which: u16, value: u16) {
        self.flags = (self.flags & !which) | (value & which);
    }

    /// The eight arithmetic/logic operations in opcode order (ADD OR ADC SBB AND SUB XOR CMP).
    /// CMP returns `a` unchanged.
    pub(crate) fn alu(&mut self, op: u8, a: u16, b: u16, word: bool) -> u16 {
        let c = u16::from(self.flag(CF));
        let (r, f) = match op {
            0 => add(a, b, 0, word),
            1 => (a | b, szp(a | b, word)),
            2 => add(a, b, c, word),
            3 => sub(a, b, c, word),
            4 => (a & b, szp(a & b, word)),
            6 => (a ^ b, szp(a ^ b, word)),
            _ => sub(a, b, 0, word),
        };
        self.status(STATUS, f);
        if op == 7 {
            a
        } else {
            r
        }
    }

    pub(crate) fn inc_dec(&mut self, v: u16, dec: bool, word: bool) -> u16 {
        let (r, f) = if dec {
            sub(v, 1, 0, word)
        } else {
            add(v, 1, 0, word)
        };
        self.status(STATUS & !CF, f);
        r
    }

    /// Shift/rotate group (ROL ROR RCL RCR SHL SHR SETMO SAR), one bit at a time: the 8088
    /// does not mask the count.
    pub(crate) fn shift(&mut self, op: u8, mut v: u16, count: u8, word: bool) -> u16 {
        if count == 0 {
            return v;
        }
        let (m, top) = (mask(word), msb(word));
        if op == 6 {
            self.status(STATUS, szp(m, word));
            return m;
        }
        let mut cf = self.flag(CF);
        let mut of = false;
        let mut af = false;
        for _ in 0..count {
            let old = v;
            let out = if op & 1 == 0 && op != 7 {
                old & top != 0
            } else {
                old & 1 != 0
            };
            v = match op {
                0 => (old << 1) | u16::from(out),
                1 => (old >> 1) | if out { top } else { 0 },
                2 => (old << 1) | u16::from(cf),
                3 => (old >> 1) | if cf { top } else { 0 },
                4 => old << 1,
                5 => old >> 1,
                _ => (old >> 1) | (old & top),
            } & m;
            cf = out;
            of = match op {
                0 | 2 | 4 => (v & top != 0) != cf,
                1 | 3 => (v ^ (v << 1)) & top != 0,
                5 => old & top != 0,
                _ => false,
            };
            af = op == 4 && v & 0x10 != 0;
        }
        let mut f = if cf { CF } else { 0 } | if of { OF } else { 0 };
        if op < 4 {
            self.status(CF | OF, f);
        } else {
            f |= szp(v, word) | if af { AF } else { 0 };
            self.status(STATUS, f);
        }
        v
    }

    /// DAA/DAS.
    pub(crate) fn decimal_adjust(&mut self, subtract: bool) {
        let old = self.ax & 0xFF;
        let (old_cf, old_af) = (self.flag(CF), self.flag(AF));
        let low = old & 0x0F > 9 || old_af;
        let high = old > if old_af { 0x9F } else { 0x99 } || old_cf;
        let delta = if low { 6 } else { 0 } + if high { 0x60 } else { 0 };
        let r = if subtract {
            old.wrapping_sub(delta)
        } else {
            old.wrapping_add(delta)
        } & 0xFF;
        let of = if subtract { old & !r } else { !old & r } & 0x80 != 0;
        self.ax = (self.ax & 0xFF00) | r;
        let f = szp(r, false)
            | if low { AF } else { 0 }
            | if high { CF } else { 0 }
            | if of { OF } else { 0 };
        self.status(STATUS, f);
    }

    /// AAA/AAS.
    pub(crate) fn ascii_adjust(&mut self, subtract: bool) {
        let old = self.ax & 0xFF;
        let mut ah = self.ax >> 8;
        let adjust = old & 0x0F > 9 || self.flag(AF);
        let delta = if adjust { 6 } else { 0 };
        let r = if subtract {
            old.wrapping_sub(delta)
        } else {
            old.wrapping_add(delta)
        } & 0xFF;
        if adjust {
            ah = if subtract {
                ah.wrapping_sub(1)
            } else {
                ah.wrapping_add(1)
            };
        }
        let of = if subtract { old & !r } else { !old & r } & 0x80 != 0;
        let f = szp(r, false) | if adjust { AF | CF } else { 0 } | if of { OF } else { 0 };
        self.status(STATUS, f);
        self.ax = (ah << 8) | (r & 0x0F);
    }

    /// AAD: AL = AL + AH * base.
    pub(crate) fn aad(&mut self, base: u8) {
        let product = ((self.ax >> 8) * u16::from(base)) & 0xFF;
        let (r, f) = add(self.ax & 0xFF, product, 0, false);
        self.status(STATUS, f);
        self.ax = r;
    }

    /// AAM; false on division by zero.
    pub(crate) fn aam(&mut self, base: u8) -> bool {
        if base == 0 {
            self.status(STATUS, ZF | PF);
            return false;
        }
        let al = self.ax as u8;
        self.ax = u16::from_be_bytes([al / base, al % base]);
        self.status(STATUS, szp(u16::from(al % base), false));
        true
    }

    /// MUL/IMUL of the accumulator. `negate` is the effect of a REP prefix.
    pub(crate) fn multiply(&mut self, v: u16, signed: bool, negate: bool, word: bool) {
        let bits = if word { 16 } else { 8 };
        let ext = |x: u16| -> i64 {
            match (signed, word) {
                (false, _) => i64::from(x),
                (true, true) => i64::from(x as i16),
                (true, false) => i64::from(x as i8),
            }
        };
        let mut p = ext(self.ax & mask(word)) * ext(v);
        if negate {
            p = -p;
        }
        let low = p as u16 & mask(word);
        let high = (p >> bits) as u16 & mask(word);
        if word {
            (self.ax, self.dx) = (low, high);
        } else {
            self.ax = (high << 8) | low;
        }
        // The microcode tests (and takes SF/ZF/PF from) the high half, plus the sign of the low
        // half for IMUL.
        let carry = u16::from(signed && low & msb(word) != 0);
        let t = high.wrapping_add(carry) & mask(word);
        let mut f = szp(t, word);
        if t != 0 {
            f |= CF | OF;
        }
        if carry != 0 && high & 0x0F == 0x0F {
            f |= AF;
        }
        self.status(STATUS, f);
    }

    /// DIV/IDIV; false on divide error. Flags follow the microcode's trial subtractions (see
    /// `docs/undefined_flags.md` of the SingleStepTests/8088 repository).
    pub(crate) fn divide(&mut self, divisor: u16, signed: bool, negate: bool, word: bool) -> bool {
        let bits = if word { 16 } else { 8 };
        let (radix, sign) = (1u32 << bits, 1u32 << (bits - 1));
        let mut dividend = if word {
            (u32::from(self.dx) << 16) | u32::from(self.ax)
        } else {
            u32::from(self.ax)
        };
        let mut divisor = u32::from(divisor);
        let (mut neg_dividend, mut neg_divisor) = (false, false);
        if signed {
            let span = u64::from(radix) * u64::from(radix);
            neg_dividend = u64::from(dividend) >= span / 2;
            neg_divisor = divisor >= sign;
            if neg_dividend {
                dividend = (span - u64::from(dividend)) as u32;
            }
            if neg_divisor {
                divisor = radix - divisor;
            }
        }
        let mut rem = dividend >> bits;
        let mut lhs = rem;
        if rem >= divisor {
            let f = sub(lhs as u16, divisor as u16, 0, word).1;
            self.status(STATUS, f);
            return false;
        }
        let mut q = 0u32;
        for bit in (0..bits).rev() {
            let trial = 2 * rem + ((dividend >> bit) & 1);
            if trial < radix {
                lhs = trial;
            }
            q <<= 1;
            if trial >= divisor {
                rem = trial - divisor;
                q |= 1;
            } else {
                rem = trial;
            }
        }
        let mut f = sub(lhs as u16, divisor as u16, 0, word).1 & !CF;
        if q < sign {
            f |= CF;
        }
        if signed {
            if q >= sign {
                self.status(STATUS, f);
                return false;
            }
            f &= !(CF | OF);
            if neg_dividend ^ neg_divisor ^ negate {
                q = q.wrapping_neg();
            }
            if neg_dividend {
                rem = rem.wrapping_neg();
            }
        }
        self.status(STATUS, f);
        let (q, rem) = (q as u16 & mask(word), rem as u16 & mask(word));
        if word {
            (self.ax, self.dx) = (q, rem);
        } else {
            self.ax = (rem << 8) | q;
        }
        true
    }
}
