//! A minimal 8086 assembler for the instruction forms `roms/AD8088.asm` uses, to prove that the
//! committed binary matches its source (no assembler is assumed on the build machine).

use std::collections::HashMap;

const SOURCE: &str = include_str!("../../../roms/AD8088.asm");
const REG8: [&str; 8] = ["al", "cl", "dl", "bl", "ah", "ch", "dh", "bh"];
const REG16: [&str; 8] = ["ax", "cx", "dx", "bx", "sp", "bp", "si", "di"];
const SREG: [&str; 4] = ["es", "cs", "ss", "ds"];

type Labels<'a> = HashMap<&'a str, u16>;

const ALU: [&str; 8] = ["add", "or", "adc", "sbb", "and", "sub", "xor", "cmp"];
const UNARY: [&str; 6] = ["not", "neg", "mul", "imul", "div", "idiv"];
const JUMPS: [(&str, u8); 20] = [
    ("jo", 0x70),
    ("jno", 0x71),
    ("jb", 0x72),
    ("jc", 0x72),
    ("jae", 0x73),
    ("jnc", 0x73),
    ("jz", 0x74),
    ("je", 0x74),
    ("jnz", 0x75),
    ("jne", 0x75),
    ("jbe", 0x76),
    ("ja", 0x77),
    ("js", 0x78),
    ("jns", 0x79),
    ("jl", 0x7C),
    ("jge", 0x7D),
    ("jle", 0x7E),
    ("jg", 0x7F),
    ("jp", 0x7A),
    ("jnp", 0x7B),
];

#[derive(Clone, Copy)]
enum Operand {
    Reg8(u8),
    Reg16(u8),
    Sreg(u8),
    /// ModRM byte with a zero `reg` field and the displacement; whether it has the `cs:`
    /// prefix, and whether the size keyword says word.
    Mem {
        modrm: u8,
        disp: [u8; 2],
        len: usize,
        cs: bool,
        word: bool,
    },
    Imm(u16),
}

fn number(s: &str) -> Option<u16> {
    if let Some(n) = s.strip_prefix('-') {
        return number(n).map(u16::wrapping_neg);
    }
    match s.strip_suffix('h') {
        Some(h) => u16::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

/// A number or a label; an unknown name is a label of the second pass.
fn value(s: &str, labels: &Labels) -> u16 {
    number(s).unwrap_or_else(|| labels.get(s).copied().unwrap_or(0))
}

fn operand(s: &str, labels: &Labels) -> Operand {
    let (s, word) = match (s.strip_prefix("byte "), s.strip_prefix("word ")) {
        (Some(rest), _) => (rest, false),
        (_, Some(rest)) => (rest, true),
        _ => (s, false),
    };
    let (s, cs) = match s.strip_prefix("cs:") {
        Some(rest) => (rest, true),
        None => (s, false),
    };
    let find = |names: &[&str]| names.iter().position(|n| *n == s).map(|i| i as u8);
    if let Some(r) = find(&REG8) {
        return Operand::Reg8(r);
    } else if let Some(r) = find(&REG16) {
        return Operand::Reg16(r);
    } else if let Some(r) = find(&SREG) {
        return Operand::Sreg(r);
    }
    let Some(inner) = s.strip_prefix('[') else {
        return Operand::Imm(value(s, labels));
    };
    let mut base = Vec::new();
    let mut disp = None;
    for part in inner.strip_suffix(']').expect(s).split('+') {
        match part {
            "bx" | "si" | "di" => base.push(part),
            _ => disp = Some(part),
        }
    }
    let rm = match base[..] {
        ["bx", "si"] => 0,
        ["si"] => 4,
        ["di"] => 5,
        ["bx"] => 7,
        [] => 6,
        _ => panic!("{s}"),
    };
    let (mode, len) = match disp {
        None => (0, 0),
        Some(_) if base.is_empty() => (0, 2),
        // A label takes two bytes in both passes.
        Some(d) if number(d).is_some_and(|n| n < 0x80) => (0x40, 1),
        Some(_) => (0x80, 2),
    };
    Operand::Mem {
        modrm: mode | rm,
        disp: disp.map_or(0, |d| value(d, labels)).to_le_bytes(),
        len,
        cs,
        word,
    }
}

/// Prefix, opcode, then ModRM with `reg` for a register or memory operand.
fn modrm(opcode: u8, reg: u8, rm: Operand) -> Vec<u8> {
    match rm {
        Operand::Reg8(r) | Operand::Reg16(r) => vec![opcode, 0xC0 | reg << 3 | r],
        Operand::Mem {
            modrm,
            disp,
            len,
            cs,
            ..
        } => {
            let mut v = if cs { vec![0x2E] } else { Vec::new() };
            v.extend([opcode, modrm | reg << 3]);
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
        "clc" => &[0xF8],
        "stc" => &[0xF9],
        "ret" => &[0xC3],
        "retf" => &[0xCB],
        "iret" => &[0xCF],
        "rep movsb" => &[0xF3, 0xA4],
        "rep stosb" => &[0xF3, 0xAA],
        _ => &[],
    };
    if !fixed.is_empty() {
        return fixed.to_vec();
    }
    let (op, args) = line.split_once(' ').expect(line);
    let args = args.trim();
    if op == "db" {
        return match args.strip_prefix('"') {
            Some(text) => text.trim_end_matches('"').bytes().collect(),
            None => vec![value(args, labels) as u8],
        };
    }
    if op == "dw" {
        return args
            .split(", ")
            .flat_map(|w| value(w, labels).to_le_bytes())
            .collect();
    }
    let target = |l: &str| *labels.get(l).unwrap_or(&at);
    let short = |opcode: u8| {
        let rel = i32::from(target(args).wrapping_sub(at) as i16) - 2;
        assert!(
            !labels.contains_key(args) || (-128..128).contains(&rel),
            "{line}"
        );
        vec![opcode, rel as u8]
    };
    if let Some((_, opcode)) = JUMPS.iter().find(|j| j.0 == op) {
        return short(*opcode);
    }
    match op {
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
            if let Some(m) = args.strip_prefix("far ") {
                return modrm(0xFF, 3, operand(m, labels));
            }
            if let Some(r) = REG16.iter().position(|n| *n == args) {
                return modrm(0xFF, 2, Reg16(r as u8));
            }
            let [lo, hi] = target(args).wrapping_sub(at + 3).to_le_bytes();
            return vec![0xE8, lo, hi];
        }
        _ => {}
    }
    let mut parts = args.split(", ");
    let a = operand(parts.next().expect(line), labels);
    let b = parts.next().map(|s| operand(s, labels));
    let wide = |o: Operand| matches!(o, Reg16(_) | Mem { word: true, .. });
    let w = u8::from(wide(a) || matches!(b, Some(Reg16(_))));
    // Appends an immediate of the operation's size.
    let imm = |mut code: Vec<u8>, v: u16| {
        code.extend(&v.to_le_bytes()[..1 + usize::from(w)]);
        code
    };
    if let (Some(n), Some(b)) = (ALU.iter().position(|o| *o == op), b) {
        let n = n as u8;
        return match (a, b) {
            // A word operation takes a sign-extended byte when the value fits.
            (Reg16(_) | Mem { .. }, Imm(v)) if w == 1 && i8::try_from(v as i16).is_ok() => {
                let mut code = modrm(0x83, n, a);
                code.push(v as u8);
                code
            }
            (Reg8(r) | Reg16(r), Imm(v)) => imm(
                modrm(0x80 + w, n, if w == 1 { Reg16(r) } else { Reg8(r) }),
                v,
            ),
            (Mem { .. }, Imm(v)) => imm(modrm(0x80 + w, n, a), v),
            (Reg8(r) | Reg16(r), _) => modrm(n * 8 + 2 + w, r, b),
            (Mem { .. }, Reg8(r) | Reg16(r)) => modrm(n * 8 + w, r, a),
            _ => panic!("{line}"),
        };
    }
    if let (Some(n), None) = (UNARY.iter().position(|o| *o == op), b) {
        return modrm(0xF6 + w, n as u8 + 2, a);
    }
    let shift = |n: u8, count: Operand| {
        let by_cl = matches!(count, Reg8(1));
        modrm(0xD0 + w * u8::from(wide(a)) + 2 * u8::from(by_cl), n, a)
    };
    // The accumulator has shorter moves from and to a direct address.
    let direct = |o: Operand| match o {
        Mem {
            modrm: 6,
            disp,
            cs: false,
            ..
        } => Some(disp),
        _ => None,
    };
    if let ("mov", Some(b)) = (op, b) {
        match (a, b, direct(a), direct(b)) {
            (Reg8(0), _, _, Some([lo, hi])) => return vec![0xA0, lo, hi],
            (Reg16(0), _, _, Some([lo, hi])) => return vec![0xA1, lo, hi],
            (_, Reg8(0), Some([lo, hi]), _) => return vec![0xA2, lo, hi],
            (_, Reg16(0), Some([lo, hi]), _) => return vec![0xA3, lo, hi],
            _ => {}
        }
    }
    match (op, a, b) {
        ("shl", _, Some(n)) => shift(4, n),
        ("shr", _, Some(n)) => shift(5, n),
        ("rcl", _, Some(n)) => shift(2, n),
        ("rcr", _, Some(n)) => shift(3, n),
        ("push", Reg16(r), None) => vec![0x50 + r],
        ("push", Sreg(s), None) => vec![0x06 + 8 * s],
        ("pop", Reg16(r), None) => vec![0x58 + r],
        ("pop", Sreg(s), None) => vec![0x07 + 8 * s],
        ("inc", Reg16(r), None) => vec![0x40 + r],
        ("dec", Reg16(r), None) => vec![0x48 + r],
        ("inc", _, None) => modrm(0xFE + w, 0, a),
        ("dec", _, None) => modrm(0xFE + w, 1, a),
        ("in", Reg8(0), Some(Imm(p))) => vec![0xE4, p as u8],
        ("out", Imm(p), Some(Reg8(0))) => vec![0xE6, p as u8],
        ("test", Reg8(0), Some(Imm(v))) => vec![0xA8, v as u8],
        ("test", Reg16(r), Some(src @ Reg16(_))) => modrm(0x85, r, src),
        ("test", _, Some(Imm(v))) => imm(modrm(0xF6 + w, 0, a), v),
        ("mov", Reg8(r), Some(Imm(v))) => vec![0xB0 + r, v as u8],
        ("mov", Reg16(r), Some(Imm(v))) => {
            let [lo, hi] = v.to_le_bytes();
            vec![0xB8 + r, lo, hi]
        }
        ("mov", Mem { .. }, Some(Imm(v))) => imm(modrm(0xC6 + w, 0, a), v),
        ("mov", Sreg(s), Some(src)) => modrm(0x8E, s, src),
        ("mov", _, Some(Sreg(s))) => modrm(0x8C, s, a),
        ("mov", Reg8(r), Some(src)) => modrm(0x8A, r, src),
        ("mov", Reg16(r), Some(src)) => modrm(0x8B, r, src),
        ("mov", _, Some(Reg8(r))) => modrm(0x88, r, a),
        ("mov", _, Some(Reg16(r))) => modrm(0x89, r, a),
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
