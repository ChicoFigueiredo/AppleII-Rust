//! Real 6809 code: the OS-9 kernel's module CRC routine, taken from a The Mill disk, run over
//! every module found on the disks and compared with a Rust implementation of the same CRC.
//!
//! The disks are not in Git (`target/conformance-cache/cpu-cards/mill`, or `M6809_MILL_DIR`);
//! without them the test reports BLOCKED and returns.

mod common;

use apple2_cpu6809::Run;
use common::{cpu_with, Ram};
use std::path::PathBuf;

/// `EORA ,U ; PSHS A ; LDD 1,U`
const ENTRY: [u8; 6] = [0xA8, 0xC4, 0x34, 0x02, 0xEC, 0x41];

/// OS-9 CRC-24, polynomial `$800063`.
fn crc(data: &[u8]) -> u32 {
    data.iter().fold(0xFF_FFFF, |acc, &b| {
        (0..8).fold(acc ^ u32::from(b) << 16, |r, _| {
            let r = r << 1;
            if r & 0x100_0000 != 0 {
                r & 0xFF_FFFF ^ 0x80_0063
            } else {
                r
            }
        })
    })
}

#[test]
fn os9_crc_routine_from_the_mill_disks() {
    let dir = std::env::var_os("M6809_MILL_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/conformance-cache/cpu-cards/mill")
        });
    let disks: Vec<Vec<u8>> = ["MILLGOOD.DSK", "Stellation The Mill OS9.po"]
        .iter()
        .filter_map(|n| std::fs::read(dir.join(n)).ok())
        .collect();
    let Some(routine) = disks.iter().find_map(|d| {
        let start = d.windows(ENTRY.len()).position(|w| w == ENTRY)?;
        let len = d[start..].iter().position(|&b| b == 0x39)? + 1; // RTS
        Some(d[start..start + len].to_vec())
    }) else {
        println!(
            "BLOCKED: The Mill OS-9 disks missing in `{}`",
            dir.display()
        );
        return;
    };

    let mut ram = Ram::new();
    ram.put(0x0200, &routine);
    let (mut modules, mut intact, mut bytes) = (0, 0, 0);
    for disk in &disks {
        for (at, header) in disk.windows(9).enumerate() {
            // Sync bytes and header parity.
            if header[..2] != [0x87, 0xCD] || header.iter().fold(0, |p, b| p ^ b) != 0xFF {
                continue;
            }
            let len = usize::from(u16::from_be_bytes([header[2], header[3]]));
            let Some(module) = disk.get(at..at + len).filter(|_| len < 0x8000) else {
                continue;
            };
            ram.put(0x4000, module);
            let [eh, el] = (0x4000 + len as u16).to_be_bytes();
            // Loop at $0100: LDA ,X+ ; LBSR $0200 ; CMPX #end ; BNE loop ; SYNC
            let [bh, bl] = (0x0200u16 - 0x0105).to_be_bytes();
            ram.put(
                0x0100,
                &[0xA6, 0x80, 0x17, bh, bl, 0x8C, eh, el, 0x26, 0xF6, 0x13],
            );
            ram.put(0x0300, &[0xFF, 0xFF, 0xFF]);
            let mut cpu = cpu_with(|c| (c.pc, c.x, c.u, c.s) = (0x0100, 0x4000, 0x0300, 0x0800));
            let mut steps = 0;
            while cpu.run == Run::Running {
                cpu.step(&mut ram);
                steps += 1;
                assert!(steps < 100 * len + 100, "runaway at {:04x}", cpu.pc);
            }
            let got = ram.0[0x0300..0x0303]
                .iter()
                .fold(0, |a, &b| a << 8 | u32::from(b));
            assert_eq!(got, crc(module), "module at {at:#x}");
            modules += 1;
            // A module stored contiguously ends with its own CRC.
            intact += usize::from(got == 0x80_0FE3);
            bytes += len;
        }
    }
    println!("OS-9 CRC: {modules} modules, {bytes} bytes, {intact} intact");
    assert!(intact > 0);
}
