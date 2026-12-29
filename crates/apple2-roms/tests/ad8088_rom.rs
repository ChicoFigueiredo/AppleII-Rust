//! A minimal assembler for the instructions `roms/AD8088.asm` uses, to prove that the committed
//! binary matches its source (no 8086 assembler is assumed on the build machine).

use std::collections::HashMap;

const SOURCE: &str = include_str!("../../../roms/AD8088.asm");

fn number(s: &str) -> Option<u16> {
    let s = s.trim();
    match s.strip_suffix('h') {
        Some(h) => u16::from_str_radix(h, 16).ok(),
        None => s.parse().ok(),
    }
}

fn encode(line: &str, at: u16, labels: &HashMap<&str, u16>) -> Vec<u8> {
    let target = |l: &str| labels.get(l).copied().unwrap_or(at);
    let short = |op: u8, l: &str| {
        let rel = i32::from(target(l)) - i32::from(at) - 2;
        assert!(
            !labels.contains_key(l) || (-128..128).contains(&rel),
            "{line}"
        );
        vec![op, rel as u8]
    };
    let byte = |s: &str| number(s).expect(line) as u8;
    let fixed: &[u8] = match line {
        "cli" => &[0xFA],
        "cld" => &[0xFC],
        "rep movsb" => &[0xF3, 0xA4],
        "mov ds, ax" => &[0x8E, 0xD8],
        "mov ah, al" => &[0x88, 0xC4],
        "mov bl, al" => &[0x88, 0xC3],
        "mov bh, al" => &[0x88, 0xC7],
        "les di, [bx]" => &[0xC4, 0x3F],
        "mov cx, [bx+8]" => &[0x8B, 0x4F, 0x08],
        "lds si, [bx+4]" => &[0xC5, 0x77, 0x04],
        "jmp far [bx]" => &[0xFF, 0x2F],
        _ => &[],
    };
    if !fixed.is_empty() {
        return fixed.to_vec();
    }
    let (op, arg) = line.split_once(' ').expect(line);
    let last = arg.rsplit(',').next().unwrap().trim();
    match op {
        "db" => match arg.strip_prefix('"') {
            Some(text) => text.trim_end_matches('"').bytes().collect(),
            None => vec![byte(arg)],
        },
        "mov" if arg.starts_with("ax,") => {
            let [lo, hi] = number(last).expect(line).to_le_bytes();
            vec![0xB8, lo, hi]
        }
        "in" => vec![0xE4, byte(last)],
        "out" => vec![0xE6, byte(arg.split(',').next().unwrap())],
        "test" => vec![0xA8, byte(last)],
        "cmp" if arg.starts_with("al,") => vec![0x3C, byte(last)],
        "cmp" if arg.starts_with("ah,") => vec![0x80, 0xFC, byte(last)],
        "jz" | "je" => short(0x74, arg),
        "jne" => short(0x75, arg),
        "jmp" => match arg.split_once(':') {
            Some((seg, off)) => {
                let [ol, oh] = target(off).to_le_bytes();
                let [sl, sh] = number(seg).expect(line).to_le_bytes();
                vec![0xEA, ol, oh, sl, sh]
            }
            None => short(0xEB, arg),
        },
        _ => panic!("unknown instruction: {line}"),
    }
}

fn assemble() -> Vec<u8> {
    let mut labels = HashMap::new();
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
                at = number(org).expect(line);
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
