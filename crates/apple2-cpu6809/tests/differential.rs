//! Differential test of the arithmetic instructions against a naive reference that derives the
//! flags from unbounded integers: exhaustive for 8 bits, pseudo-random plus corners for 16.

mod common;

use apple2_cpu6809::*;
use common::{boot, cpu_with};

/// (result, C, V) of `a ± b ± carry` in `bits` bits.
fn naive(bits: u32, a: u32, b: u32, carry: u32, sub: bool) -> (u32, bool, bool) {
    let modulus = 1i64 << bits;
    let signed = |v: u32| {
        let v = i64::from(v);
        if v >= modulus / 2 {
            v - modulus
        } else {
            v
        }
    };
    let k = if sub { -1 } else { 1 };
    let unsigned = i64::from(a) + k * (i64::from(b) + i64::from(carry));
    let s = signed(a) + k * (signed(b) + i64::from(carry));
    (
        unsigned.rem_euclid(modulus) as u32,
        !(0..modulus).contains(&unsigned),
        !(-modulus / 2..modulus / 2).contains(&s),
    )
}

fn nzvc(bits: u32, r: u32, c: bool, v: bool) -> u8 {
    let mut f = 0;
    if r >> (bits - 1) != 0 {
        f |= CC_N;
    }
    if r == 0 {
        f |= CC_Z;
    }
    if c {
        f |= CC_C;
    }
    if v {
        f |= CC_V;
    }
    f
}

fn run(code: &[u8], cpu_in: &Cpu6809) -> Cpu6809 {
    let (_, mut ram) = boot(code);
    let mut cpu = cpu_in.clone();
    cpu.pc = 0x1000;
    cpu.step(&mut ram);
    cpu
}

/// CC before each case: all clear, or all set.
const SEEDS: [u8; 2] = [0, 0xFF];

#[test]
fn eight_bit_add_sub_compare() {
    let (_, mut ram) = boot(&[]);
    // (opcode, subtract, with carry, stores result)
    let ops = [
        (0x8B, false, false, true),
        (0x89, false, true, true),
        (0x80, true, false, true),
        (0x82, true, true, true),
        (0x81, true, false, false),
    ];
    for (op, sub, with_carry, stores) in ops {
        for a in 0..=255u8 {
            for b in 0..=255u8 {
                for seed in SEEDS {
                    let carry = u32::from(with_carry && seed & CC_C != 0);
                    let (r, c, v) = naive(8, a.into(), b.into(), carry, sub);
                    let mut mask = CC_N | CC_Z | CC_V | CC_C;
                    let mut want = nzvc(8, r, c, v);
                    if !sub {
                        mask |= CC_H;
                        if u32::from(a & 15) + u32::from(b & 15) + carry > 15 {
                            want |= CC_H;
                        }
                    }
                    ram.put(0x1000, &[op, b]);
                    let mut cpu = cpu_with(|c| (c.a, c.cc, c.pc) = (a, seed, 0x1000));
                    cpu.step(&mut ram);
                    let got = (cpu.a, cpu.cc);
                    let want = (if stores { r as u8 } else { a }, seed & !mask | want);
                    assert_eq!(got, want, "op {op:02x} a {a:02x} b {b:02x} cc {seed:02x}");
                }
            }
        }
    }
}

#[test]
fn eight_bit_unary_and_shifts() {
    for m in 0..=255u8 {
        for seed in SEEDS {
            let cin = seed & CC_C;
            let check = |op: u8, r: u8, mask: u8, flags: u8| {
                let cpu = run(&[op], &cpu_with(|c| (c.a, c.cc) = (m, seed)));
                assert_eq!(
                    (cpu.a, cpu.cc),
                    (r, seed & !mask | (flags & mask)),
                    "op {op:02x} m {m:02x} cc {seed:02x}"
                );
            };
            let all = CC_N | CC_Z | CC_V | CC_C;
            let nz = CC_N | CC_Z;
            let (r, c, v) = naive(8, 0, m.into(), 0, true);
            check(0x40, r as u8, all, nzvc(8, r, c, v));
            let (r, _, v) = naive(8, m.into(), 1, 0, false);
            check(0x4C, r as u8, nz | CC_V, nzvc(8, r, false, v));
            let (r, _, v) = naive(8, m.into(), 1, 0, true);
            check(0x4A, r as u8, nz | CC_V, nzvc(8, r, false, v));
            check(0x43, 255 - m, all, nzvc(8, (255 - m).into(), true, false));
            // Shifts as arithmetic.
            let right = |r: u8| (r, nzvc(8, r.into(), m % 2 == 1, false));
            let (r, f) = right(m / 2);
            check(0x44, r, nz | CC_C, f);
            let (r, f) = right(m / 2 + 128 * cin);
            check(0x46, r, nz | CC_C, f);
            let (r, f) = right((m as i8).div_euclid(2) as u8);
            check(0x47, r, nz | CC_C, f);
            for (op, inc) in [(0x48, 0), (0x49, cin)] {
                let wide = u32::from(m) * 2 + u32::from(inc);
                let v = (m >> 7) != ((m >> 6) & 1);
                check(op, wide as u8, all, nzvc(8, wide % 256, wide > 255, v));
            }
        }
    }
}

#[test]
fn mul_exhaustive() {
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            let cpu = run(&[0x3D], &cpu_with(|c| (c.a, c.b) = (a, b)));
            let p = u32::from(a) * u32::from(b);
            assert_eq!(u32::from(cpu.a) * 256 + u32::from(cpu.b), p);
            let want = if p == 0 { CC_Z } else { 0 } | if p % 256 >= 128 { CC_C } else { 0 };
            assert_eq!(cpu.cc, want, "{a:02x}*{b:02x}");
        }
    }
}

/// Every pair of BCD bytes with both carries: `ADCA` + `DAA` adds in decimal.
#[test]
fn daa_adds_packed_bcd() {
    let bcd = |n: u32| (n / 10 * 16 + n % 10) as u8;
    for x in 0..100 {
        for y in 0..100 {
            for carry in 0..2 {
                let start = cpu_with(|c| (c.a, c.cc) = (bcd(x), carry as u8 | CC_V));
                let mut cpu = run(&[0x89, bcd(y)], &start);
                cpu = run(&[0x19], &cpu);
                let sum = x + y + carry;
                assert_eq!(cpu.a, bcd(sum % 100), "{x}+{y}+{carry}");
                assert_eq!(cpu.cc & CC_C != 0, sum > 99, "{x}+{y}+{carry}");
                assert_eq!(cpu.cc & CC_Z != 0, sum % 100 == 0);
                assert_eq!(cpu.cc & CC_V, 0);
            }
        }
    }
}

#[test]
fn sixteen_bit_add_sub_compare() {
    let corners = [
        0u16, 1, 0x7F, 0x80, 0xFF, 0x100, 0x7FFF, 0x8000, 0x8001, 0xFFFE, 0xFFFF,
    ];
    let mut seed = 0x6809_u32;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as u16
    };
    let mut pairs: Vec<(u16, u16)> = corners
        .iter()
        .flat_map(|&a| corners.map(|b| (a, b)))
        .collect();
    pairs.extend((0..100_000).map(|_| (next(), next())));

    for (a, m) in pairs {
        let [mh, ml] = m.to_be_bytes();
        // (code prefix, subtract, register: 0 = D, 1 = X, 2 = Y, 3 = U, 4 = S)
        for (code, sub, reg, stores) in [
            (&[0xC3][..], false, 0, true),
            (&[0x83], true, 0, true),
            (&[0x10, 0x83], true, 0, false),
            (&[0x8C], true, 1, false),
            (&[0x10, 0x8C], true, 2, false),
            (&[0x11, 0x83], true, 3, false),
            (&[0x11, 0x8C], true, 4, false),
        ] {
            let mut cpu = cpu_with(|c| c.cc = 0xFF);
            let [ah, al] = a.to_be_bytes();
            match reg {
                0 => (cpu.a, cpu.b) = (ah, al),
                1 => cpu.x = a,
                2 => cpu.y = a,
                3 => cpu.u = a,
                _ => cpu.s = a,
            }
            let mut bytes = code.to_vec();
            bytes.extend([mh, ml]);
            let got = run(&bytes, &cpu);
            let (r, c, v) = naive(16, a.into(), m.into(), 0, sub);
            let mask = CC_N | CC_Z | CC_V | CC_C;
            assert_eq!(
                got.cc,
                !mask | nzvc(16, r, c, v),
                "{code:02x?} {a:04x} {m:04x}"
            );
            if stores {
                assert_eq!(u32::from(got.a) * 256 + u32::from(got.b), r);
            }
        }
    }
}
