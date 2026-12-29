//! A minimal 8086 assembler for the instruction forms `roms/AD8088.asm` uses, to prove that the
//! committed binary matches its source (no assembler is assumed on the build machine).

use std::collections::HashMap;

const SOURCE: &str = include_str!("../../../roms/AD8088.asm");
const REG8: [&str; 8] = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"];
const REG16: [&str; 8] = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"];
const SREG: [&str; 4] = ["es", "cs", "ss", "ds"];

type Labels<'a> = HashMap<&'a str, u16>;

#[derive(Clone, Copy)]
enum Operand {
    Reg8(u8),
    Reg16(u8),
    Sreg(u8),
    /// ModRM byte with a zero `reg` field, and the displacement; `word` if the size was given.
    Mem(u8, [u8; 2], usize, bool),
    Imm(u16),
}

fn number(s: &str) -> Option<u16> {
    match s.strip_suffix('h') {
        Some(h) => u16::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

fn operand(s: &str, labels: &Labels) -> Operand {
    let (s, word) = match (s.strip_prefix("byte "), s.strip_prefix("word ")) {
        (Some(rest), _) => (rest, false),
        (_, Some(rest)) => (rest, true),
        _ => (s, false),
    };
    let find = |names: &[&str]| names.iter().position(|n| *n == s).map(|i| i as u8);
    if let Some(r) = find(&REG8) {
        Operand::Reg8(r)
    } else if let Some(r) = find(&REG16) {
        Operand::Reg16(r)
    } else if let Some(r) = find(&SREG) {
        Operand::Sreg(r)
    } else if let Some(inner) = s.strip_prefix('[') {
        let inner = inner.strip_suffix(']').expect(s);
        let (base, disp) = match inner {
            "bx" => (7, None),
            "si" => (4, None),
            "bx+si" => (0, None),
            _ => match inner.strip_prefix("bx+") {
                Some(d) => (7, Some(number(d).expect(s))),
                None => return mem(0x06, number(inner).expect(s).to_le_bytes(), 2, word),
            },
        };
        match disp {
            Some(d) => mem(0x40 | base, [u8::try_from(d).expect(s), 0], 1, word),
            None => mem(base, [0; 2], 0, word),
        }
    } else {
        // An unknown name is a label of the second pass.
        Operand::Imm(number(s).unwrap_or_else(|| labels.get(s).copied().unwrap_or(0)))
    }
}

fn mem(modrm: u8, disp: [u8; 2], len: usize, word: bool) -> Operand {
    Operand::Mem(modrm, disp, len, word)
}

/// Opcode, then ModRM with `reg` for a register or memory operand.
fn modrm(opcode: u8, reg: u8, rm: Operand) -> Vec<u8> {
    match rm {
        Operand::Reg8(r) | Operand::Reg16(r) => vec![opcode, 0xC0 | reg << 3 | r],
        Operand::Mem(m, disp, len, _) => {
            let mut v = vec![opcode, m | reg << 3];
            v.extend(&disp[..len]);
            v
        }
        _ => panic!("not a register or memory operand"),
    }
}

fn encode(line: &str, at: u16, labels: &Labels) -> Vec<u8> {
    use Operand::{Imm, Mem, Reg16, Reg8, Sreg};
    let fixed: &[u8] = match line {
        "cli" => &[0xFA],
        "cld" => &[0xFC],
        "ret" => &[0xC3],
        "iret" => &[0xCF],
        "rep movsb" => &[0xF3, 0xA4],
        "rep stosb" => &[0xF3, 0xAA],
        _ => &[],
    };
    if !fixed.is_empty() {
        return fixed.to_vec();
    }
    let (op, args) = line.split_once(' ').expect(line);
    if op == "db" {
        return match args.strip_prefix('"') {
            Some(text) => text.trim_end_matches('"').bytes().collect(),
            None => vec![number(args).expect(line) as u8],
        };
    }
    let target = |l: &str| *labels.get(l).unwrap_or(&at);
    let short = |opcode: u8| {
        let rel = i32::from(target(args)) - i32::from(at) - 2;
        assert!(
            !labels.contains_key(args) || (-128..128).contains(&rel),
            "{line}"
        );
        vec![opcode, rel as u8]
    };
    match op {
        "jb" => return short(0x72),
        "jae" => return short(0x73),
        "jz" | "je" => return short(0x74),
        "jnz" | "jne" => return short(0x75),
        "jmp" if args.starts_with("near ") => {
            let [lo, hi] = target(&args[5..]).wrapping_sub(at + 3).to_le_bytes();
            return vec![0xE9, lo, hi];
        }
        "jmp" => {
            return match args.split_once(':') {
                Some((seg, off)) => {
                    let [ol, oh] = target(off).to_le_bytes();
                    let [sl, sh] = number(seg).expect(line).to_le_bytes();
                    vec![0xEA, ol, oh, sl, sh]
                }
                None => short(0xEB),
            }
        }
        "call" => {
            return match args.strip_prefix("far ") {
                Some(m) => modrm(0xFF, 3, operand(m, labels)),
                None => {
                    let [lo, hi] = target(args).wrapping_sub(at + 3).to_le_bytes();
                    vec![0xE8, lo, hi]
                }
            }
        }
        _ => {}
    }
    let mut parts = args.split(", ");
    let a = operand(parts.next().expect(line), labels);
    let b = parts.next().map(|s| operand(s, labels));
    let group = |n: u8, a: Operand| match a {
        Mem(_, _, _, true) => modrm(0xF7, n, a),
        _ => panic!("{line}"),
    };
    let shift = |n: u8, count: Operand| {
        let by_cl = matches!(count, Reg8(1));
        let wide = matches!(a, Reg16(_) | Mem(_, _, _, true));
        modrm(0xD0 + u8::from(wide) + 2 * u8::from(by_cl), n, a)
    };
    // Immediate arithmetic (opcode group 80/81).
    let immediate = |n: u8, v: u16| {
        let wide = matches!(a, Reg16(_) | Mem(_, _, _, true));
        let mut code = modrm(0x80 + u8::from(wide), n, a);
        code.extend(&v.to_le_bytes()[..1 + usize::from(wide)]);
        code
    };
    match (op, a, b) {
        ("mul", _, None) => group(4, a),
        ("imul", _, None) => group(5, a),
        ("div", _, None) => group(6, a),
        ("idiv", _, None) => group(7, a),
        ("shl", _, Some(n)) => shift(4, n),
        ("shr", _, Some(n)) => shift(5, n),
        ("rcl", _, Some(n)) => shift(2, n),
        ("in", Reg8(0), Some(Imm(p))) => vec![0xE4, p as u8],
        ("out", Imm(p), Some(Reg8(0))) => vec![0xE6, p as u8],
        ("test", Reg8(0), Some(Imm(v))) => vec![0xA8, v as u8],
        ("mov", Reg8(r), Some(Imm(v))) => vec![0xB0 + r, v as u8],
        ("mov", Reg16(r), Some(Imm(v))) => {
            let [lo, hi] = v.to_le_bytes();
            vec![0xB8 + r, lo, hi]
        }
        ("mov", Mem(.., wide), Some(Imm(v))) => {
            let mut code = modrm(0xC6 + u8::from(wide), 0, a);
            code.extend(&v.to_le_bytes()[..1 + usize::from(wide)]);
            code
        }
        ("mov", Sreg(s), Some(r @ Reg16(_))) => modrm(0x8E, s, r),
        ("mov", Reg8(r), Some(src)) => modrm(0x8A, r, src),
        ("mov", Reg16(r), Some(src)) => modrm(0x8B, r, src),
        ("mov", _, Some(Reg8(r))) => modrm(0x88, r, a),
        ("mov", _, Some(Reg16(r))) => modrm(0x89, r, a),
        ("xor", Reg8(r), Some(src)) => modrm(0x32, r, src),
        ("xor", Reg16(r), Some(src)) => modrm(0x33, r, src),
        ("cmp", Reg8(r), Some(src @ Mem(..))) => modrm(0x3A, r, src),
        ("cmp", Reg8(0), Some(Imm(v))) => vec![0x3C, v as u8],
        ("and", Reg8(0), Some(Imm(v))) => vec![0x24, v as u8],
        ("add", _, Some(Imm(v))) => immediate(0, v),
        ("and", _, Some(Imm(v))) => immediate(4, v),
        ("sub", _, Some(Imm(v))) => immediate(5, v),
        ("cmp", _, Some(Imm(v))) => immediate(7, v),
        ("les", Reg16(r), Some(src)) => modrm(0xC4, r, src),
        ("lds", Reg16(r), Some(src)) => modrm(0xC5, r, src),
        _ => panic!("unknown instruction: {line}"),
    }
}

fn assemble() -> Vec<u8> {
    let mut labels = Labels::new();
    let mut image = vec![0; 0x1000];
    // Two passes: the first one only collects the labels.
    for _ in 0..2 {
        let mut at = 0u16;
        for raw in SOURCE.lines() {
            let mut line = raw.split(';').next().unwrap().trim();
            if let Some((label, rest)) = line.split_once(": ") {
                labels.insert(label, at);
                line = rest.trim();
            }
            if line.is_empty() {
            } else if let Some(org) = line.strip_prefix("org ") {
                let org = number(org).expect(line);
                assert!(org >= at, "code runs past {line}");
                at = org;
            } else {
                let code = encode(line, at, &labels);
                image[usize::from(at)..][..code.len()].copy_from_slice(&code);
                at += code.len() as u16;
            }
        }
    }
    image
}

#[test]
fn binary_matches_source() {
    let image = assemble();
    if std::env::var_os("AD8088_ROM_WRITE").is_some() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../roms/AD8088.rom");
        std::fs::write(path, &image).unwrap();
        return;
    }
    assert_eq!(apple2_roms::AD8088, image);
}
