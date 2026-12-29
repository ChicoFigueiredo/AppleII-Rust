//! Per-instruction tests with values from the Motorola MC6809 datasheet: cycle counts, flags,
//! stacks, interrupts, `SYNC`/`CWAI` and state save/load (the last four are not covered by the
//! single-instruction vectors).

mod common;

use apple2_cpu6809::*;
use common::{boot, Ram};

/// Runs one instruction and returns (cpu, ram, cycles).
fn one(code: &[u8], setup: impl FnOnce(&mut Cpu6809, &mut Ram)) -> (Cpu6809, Ram, u32) {
    let (mut cpu, mut ram) = boot(code);
    setup(&mut cpu, &mut ram);
    let t = cpu.step(&mut ram);
    (cpu, ram, t)
}

fn cycles(code: &[u8], cc: u8) -> u32 {
    one(code, |c, _| c.cc = cc).2
}

#[test]
fn datasheet_cycles_page1() {
    // Memory read-modify-write group: (direct, inherent, indexed ,X, extended).
    for low in [0x0, 0x3, 0x4, 0x6, 0x7, 0x8, 0x9, 0xA, 0xC, 0xD, 0xF] {
        assert_eq!(cycles(&[low, 0x20], 0), 6, "direct {low:x}");
        assert_eq!(cycles(&[0x40 | low], 0), 2, "A {low:x}");
        assert_eq!(cycles(&[0x50 | low], 0), 2, "B {low:x}");
        assert_eq!(cycles(&[0x60 | low, 0x84], 0), 6, "indexed {low:x}");
        assert_eq!(cycles(&[0x70 | low, 0x20, 0], 0), 7, "extended {low:x}");
    }
    assert_eq!(cycles(&[0x0E, 0], 0), 3);
    assert_eq!(cycles(&[0x6E, 0x84], 0), 3);
    assert_eq!(cycles(&[0x7E, 0, 0], 0), 4);

    // $80-$FF: cycles for (immediate, direct, indexed ,X, extended) by low nibble.
    for high in 0x8..=0xF_u8 {
        for low in 0..=0xF_u8 {
            let mode = usize::from(high & 3);
            let table: [u32; 4] = match low {
                0x3 => [4, 6, 6, 7],
                0x7 if mode == 0 => continue,
                0xC if high < 0xC => [4, 6, 6, 7],
                0xC | 0xE => [3, 5, 5, 6],
                0xD if high < 0xC => [7, 7, 7, 8],
                0xD | 0xF if mode == 0 => continue,
                0xD | 0xF => [0, 5, 5, 6],
                _ => [2, 4, 4, 5],
            };
            let op = high << 4 | low;
            let code = if mode == 2 {
                [op, 0x84, 0]
            } else {
                [op, 0x20, 0]
            };
            assert_eq!(cycles(&code, 0), table[mode], "opcode {op:02x}");
        }
    }

    for (code, want) in [
        (&[0x12][..], 2),
        (&[0x16, 0, 0], 5),
        (&[0x17, 0, 0], 9),
        (&[0x19], 2),
        (&[0x1A, 0], 3),
        (&[0x1C, 0xFF], 3),
        (&[0x1D], 2),
        (&[0x1E, 0x12], 8),
        (&[0x1F, 0x12], 6),
        (&[0x30, 0x84], 4),
        (&[0x31, 0x84], 4),
        (&[0x32, 0x84], 4),
        (&[0x33, 0x84], 4),
        (&[0x39], 5),
        (&[0x3A], 3),
        (&[0x3D], 11),
        (&[0x3F], 19),
        (&[0x10, 0x3F], 20),
        (&[0x11, 0x3F], 20),
    ] {
        assert_eq!(cycles(code, 0), want, "{code:02x?}");
    }
    assert_eq!(cycles(&[0x3B], 0), 6, "RTI, E clear");
    let (cpu, _, t) = one(&[0x3B], |c, r| r.put(c.s, &[CC_E]));
    assert_eq!((t, cpu.s), (15, 0x800C), "RTI, E set");
}

#[test]
fn datasheet_cycles_pages_2_and_3() {
    for (page, op, mode, want) in [
        (0x10, 0x83, 0, [5, 7, 7, 8]),
        (0x10, 0x8C, 0, [5, 7, 7, 8]),
        (0x11, 0x83, 0, [5, 7, 7, 8]),
        (0x11, 0x8C, 0, [5, 7, 7, 8]),
        (0x10, 0x8E, 0, [4, 6, 6, 7]),
        (0x10, 0xCE, 0, [4, 6, 6, 7]),
        (0x10, 0x8F, 1, [0, 6, 6, 7]),
        (0x10, 0xCF, 1, [0, 6, 6, 7]),
    ] {
        for (m, &want) in want.iter().enumerate().skip(mode) {
            let op = op + 0x10 * m as u8;
            let post = if m == 2 { 0x84 } else { 0x20 };
            assert_eq!(cycles(&[page, op, post, 0], 0), want, "{page:02x}{op:02x}");
        }
    }
}

#[test]
fn branch_conditions_and_long_branch_cycles() {
    let taken = |op: u8, cc: u8| -> bool {
        let (cpu, _, t) = one(&[op, 0x10], |c, _| c.cc = cc);
        assert_eq!(t, 3, "short branches always take 3");
        let short = cpu.pc == 0x1012;
        let (cpu, _, t) = one(&[0x10, op, 0x01, 0x00], |c, _| c.cc = cc);
        assert_eq!(t, if short { 6 } else { 5 }, "long {op:02x} cc {cc:02x}");
        assert_eq!(cpu.pc, if short { 0x1104 } else { 0x1004 });
        short
    };
    for cc in 0..16u8 {
        let (c, v, z, n) = (cc & 1 != 0, cc & 2 != 0, cc & 4 != 0, cc & 8 != 0);
        let want = [
            true,
            false,
            !c && !z,
            c || z,
            !c,
            c,
            !z,
            z,
            !v,
            v,
            !n,
            n,
            n == v,
            n != v,
            !z && n == v,
            z || n != v,
        ];
        for (i, &w) in want.iter().enumerate() {
            assert_eq!(taken(0x20 + i as u8, cc), w, "{i:x} cc {cc:x}");
        }
    }
}

/// Indexed postbytes: (postbytes, effective address, extra cycles) with X = `$4000`,
/// A = `$10`, B = `$F0`.
#[test]
fn indexed_modes_address_and_extra_cycles() {
    let direct: &[(&[u8], u16, u32)] = &[
        (&[0x00], 0x4000, 1),
        (&[0x0F], 0x400F, 1),
        (&[0x10], 0x3FF0, 1),
        (&[0x80], 0x4000, 2),
        (&[0x81], 0x4000, 3),
        (&[0x82], 0x3FFF, 2),
        (&[0x83], 0x3FFE, 3),
        (&[0x84], 0x4000, 0),
        (&[0x85], 0x3FF0, 1),
        (&[0x86], 0x4010, 1),
        (&[0x88, 0x80], 0x3F80, 1),
        (&[0x89, 0x01, 0x00], 0x4100, 4),
        (&[0x8B], 0x50F0, 4),
        (&[0x8C, 0x10], 0x1013, 1),
        (&[0x8D, 0x02, 0x00], 0x1204, 5),
        // Register field.
        (&[0xA4], 0x5000, 0),
        (&[0xC4], 0x7000, 0),
        (&[0xE4], 0x8000, 0),
    ];
    let acc = |c: &mut Cpu6809| (c.a, c.b) = (0x10, 0xF0);
    for &(post, ea, extra) in direct {
        // LEAY: 4 cycles plus the mode.
        let mut code = vec![0x31];
        code.extend(post);
        let (cpu, _, t) = one(&code, |c, _| acc(c));
        assert_eq!((cpu.y, t), (ea, 4 + extra), "{post:02x?}");
    }
    let indirect: &[(&[u8], u16, u32)] = &[
        (&[0x91], 0x4000, 6),
        (&[0x93], 0x3FFE, 6),
        (&[0x94], 0x4000, 3),
        (&[0x95], 0x3FF0, 4),
        (&[0x96], 0x4010, 4),
        (&[0x98, 0x80], 0x3F80, 4),
        (&[0x99, 0x01, 0x00], 0x4100, 7),
        (&[0x9B], 0x50F0, 7),
        (&[0x9C, 0x10], 0x1013, 4),
        (&[0x9D, 0x02, 0x00], 0x1204, 8),
        (&[0x9F, 0x22, 0x00], 0x2200, 5),
    ];
    for &(post, ptr, extra) in indirect {
        let mut code = vec![0x31];
        code.extend(post);
        let (cpu, _, t) = one(&code, |c, r| {
            acc(c);
            r.put(ptr, &[0xBE, 0xEF]);
        });
        assert_eq!((cpu.y, t), (0xBEEF, 4 + extra), "{post:02x?}");
    }
}

#[test]
fn auto_increment_and_the_index_register_itself() {
    let (cpu, ram, _) = one(&[0xAF, 0x81], |_, _| {}); // STX ,X++
    assert_eq!((cpu.x, ram.word(0x4000)), (0x4002, 0x4002));
    let (cpu, _, _) = one(&[0x30, 0x80], |_, _| {}); // LEAX ,X+
    assert_eq!(cpu.x, 0x4000);
    let (cpu, _, _) = one(&[0x30, 0x01], |_, _| {}); // LEAX 1,X
    assert_eq!(cpu.x, 0x4001);
}

#[test]
fn push_pull_order_and_cycles() {
    for op in [0x34u8, 0x36] {
        for mask in 0..=255u8 {
            let bytes = (mask & 0x0F).count_ones() + 2 * (mask >> 4).count_ones();
            assert_eq!(cycles(&[op, mask], 0), 5 + bytes);
            assert_eq!(cycles(&[op + 1, mask], 0), 5 + bytes);
        }
    }
    let (cpu, ram, _) = one(&[0x34, 0xFF], |c, _| {
        (c.cc, c.a, c.b, c.dp) = (0x01, 0x02, 0x03, 0x04);
        (c.x, c.y, c.u) = (0x0506, 0x0708, 0x090A);
    });
    assert_eq!(cpu.s, 0x7FF4);
    // From the new S upwards: CC, A, B, DP, X, Y, U, PC.
    assert_eq!(
        &ram.0[0x7FF4..0x8000],
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0x10, 0x02]
    );
}

#[test]
fn flags_of_the_datasheet_corner_cases() {
    let add = |a: u8, m: u8, cc: u8, op: u8| {
        let (cpu, _, _) = one(&[op, m], |c, _| (c.a, c.cc) = (a, cc));
        (cpu.a, cpu.cc)
    };
    // ADDA/ADCA: H, V, C.
    assert_eq!(add(0x7F, 0x01, 0, 0x8B), (0x80, CC_H | CC_N | CC_V));
    assert_eq!(add(0xFF, 0x01, 0, 0x8B), (0x00, CC_H | CC_Z | CC_C));
    assert_eq!(add(0x80, 0x7F, CC_C, 0x89), (0x00, CC_H | CC_Z | CC_C));
    // SUBA/SBCA: C is the borrow, H is preserved.
    assert_eq!(add(0x00, 0x01, CC_H, 0x80), (0xFF, CC_H | CC_N | CC_C));
    assert_eq!(add(0x80, 0x00, CC_C, 0x82), (0x7F, CC_V));
    // NEG.
    assert_eq!(add(0x80, 0, 0, 0x40).1, CC_N | CC_V | CC_C);
    let (cpu, _, _) = one(&[0x40], |c, _| c.a = 0);
    assert_eq!((cpu.a, cpu.cc), (0, CC_Z));
    // COM sets C and clears V; INC/DEC keep C.
    let (cpu, _, _) = one(&[0x43], |c, _| (c.a, c.cc) = (0, CC_V));
    assert_eq!((cpu.a, cpu.cc), (0xFF, CC_N | CC_C));
    let (cpu, _, _) = one(&[0x4C], |c, _| (c.a, c.cc) = (0x7F, CC_C));
    assert_eq!((cpu.a, cpu.cc), (0x80, CC_N | CC_V | CC_C));
    let (cpu, _, _) = one(&[0x4A], |c, _| c.a = 0x80);
    assert_eq!((cpu.a, cpu.cc), (0x7F, CC_V));
    // MUL: C is bit 7 of the low byte, only Z and C change.
    let (cpu, _, _) = one(&[0x3D], |c, _| (c.a, c.b, c.cc) = (0x0C, 0x64, CC_N | CC_V));
    assert_eq!((cpu.a, cpu.b, cpu.cc), (0x04, 0xB0, CC_N | CC_V | CC_C));
    let (cpu, _, _) = one(&[0x3D], |c, _| c.cc = CC_C);
    assert_eq!(cpu.cc, CC_Z);
    // SEX leaves V.
    let (cpu, _, _) = one(&[0x1D], |c, _| (c.b, c.cc) = (0x80, CC_V));
    assert_eq!((cpu.a, cpu.cc), (0xFF, CC_N | CC_V));
    // LEAX/LEAY set Z, LEAS/LEAU do not.
    let (cpu, _, _) = one(&[0x30, 0x84], |c, _| c.x = 0);
    assert_eq!(cpu.cc, CC_Z);
    let (cpu, _, _) = one(&[0x33, 0x84], |c, _| c.x = 0);
    assert_eq!(cpu.cc, 0);
    // ABX is unsigned and flagless.
    let (cpu, _, _) = one(&[0x3A], |c, _| c.b = 0xFF);
    assert_eq!((cpu.x, cpu.cc), (0x40FF, 0));
}

#[test]
fn transfer_and_exchange() {
    let regs = |c: &mut Cpu6809| (c.a, c.b, c.dp, c.cc) = (0x12, 0x34, 0x56, 0x05);
    let (cpu, _, _) = one(&[0x1F, 0x89], |c, _| regs(c)); // TFR A,B
    assert_eq!((cpu.a, cpu.b), (0x12, 0x12));
    let (cpu, _, _) = one(&[0x1F, 0x81], |c, _| regs(c)); // TFR A,X
    assert_eq!(cpu.x, 0xFF12);
    let (cpu, _, _) = one(&[0x1E, 0x12], |c, _| regs(c)); // EXG X,Y
    assert_eq!((cpu.x, cpu.y), (0x5000, 0x4000));
    let (cpu, _, _) = one(&[0x1E, 0x8B], |c, _| regs(c)); // EXG A,DP
    assert_eq!((cpu.a, cpu.dp), (0x56, 0x12));
}

fn vectors(ram: &mut Ram) {
    for (i, v) in (0xFFF2..=0xFFFE_u16).step_by(2).enumerate() {
        ram.put(v, &[0x20 + i as u8, 0x00]);
    }
}

#[test]
fn reset_state() {
    let (mut cpu, mut ram) = boot(&[]);
    vectors(&mut ram);
    (cpu.dp, cpu.cc) = (0x44, 0);
    cpu.reset(&mut ram);
    assert_eq!((cpu.pc, cpu.dp, cpu.cc), (0x2600, 0, CC_I | CC_F));
}

#[test]
fn software_interrupts() {
    for (code, pc, cc) in [
        (&[0x3F][..], 0x2400, CC_E | CC_I | CC_F),
        (&[0x10, 0x3F], 0x2100, CC_E),
        (&[0x11, 0x3F], 0x2000, CC_E),
    ] {
        let (cpu, ram, _) = one(code, |_, r| vectors(r));
        assert_eq!((cpu.pc, cpu.cc, cpu.s), (pc, cc, 0x7FF4), "{code:02x?}");
        assert_eq!(ram.0[0x7FF4], CC_E);
    }
}

#[test]
fn irq_and_firq_are_masked_levels() {
    let (mut cpu, mut ram) = boot(&[0x12; 8]);
    vectors(&mut ram);
    cpu.cc = CC_I | CC_F;
    cpu.irq(true);
    cpu.firq(true);
    assert_eq!(cpu.step(&mut ram), 2);

    // FIRQ first: PC and CC only, E clear, both masks set.
    cpu.cc = 0;
    assert_eq!(cpu.step(&mut ram), 10);
    assert_eq!((cpu.pc, cpu.cc, cpu.s), (0x2200, CC_I | CC_F, 0x7FFD));
    assert_eq!(&ram.0[0x7FFD..0x8000], [0, 0x10, 0x01]);

    (cpu.cc, cpu.s, cpu.pc) = (CC_F, 0x8000, 0x1000);
    cpu.irq(false);
    assert_eq!(cpu.step(&mut ram), 2, "FIRQ masked, IRQ released");
    cpu.irq(true);
    assert_eq!(cpu.step(&mut ram), 19);
    assert_eq!(
        (cpu.pc, cpu.cc, cpu.s),
        (0x2300, CC_E | CC_F | CC_I, 0x7FF4)
    );
}

#[test]
fn nmi_is_an_edge_armed_by_loading_s() {
    // LDS #$8000 ; NOP ; NOP
    let (mut cpu, mut ram) = boot(&[0x10, 0xCE, 0x80, 0x00, 0x12, 0x12]);
    vectors(&mut ram);
    ram.put(0xFFFE, &[0x10, 0x00]);
    ram.put(0x2500, &[0x12]);
    cpu.reset(&mut ram);
    cpu.nmi();
    cpu.step(&mut ram);
    assert_eq!(cpu.step(&mut ram), 2, "edge before LDS is lost");
    cpu.nmi();
    assert_eq!(cpu.step(&mut ram), 19);
    // N comes from LDS #$8000.
    assert_eq!((cpu.pc, cpu.cc), (0x2500, CC_E | CC_F | CC_I | CC_N));
    assert_eq!(cpu.step(&mut ram), 2, "served once");

    for arm in [
        &[0x32, 0x84][..],
        &[0x1F, 0x14],
        &[0x1E, 0x14],
        &[0x37, 0x40],
    ] {
        let (mut cpu, mut ram) = boot(arm);
        vectors(&mut ram);
        cpu.step(&mut ram);
        cpu.nmi();
        assert_eq!(cpu.step(&mut ram), 19, "{arm:02x?}");
    }
}

#[test]
fn sync_waits_for_any_line_even_masked() {
    let (mut cpu, mut ram) = boot(&[0x13, 0x4C]);
    vectors(&mut ram);
    cpu.cc = CC_I;
    assert_eq!(cpu.step(&mut ram), 2);
    for _ in 0..3 {
        assert_eq!(cpu.step(&mut ram), 1);
        assert_eq!(cpu.run, Run::Sync);
    }
    cpu.irq(true);
    assert_eq!(cpu.step(&mut ram), 2);
    cpu.step(&mut ram);
    assert_eq!((cpu.a, cpu.run), (1, Run::Running), "masked: falls through");

    // Unmasked: the interrupt is taken on wake-up.
    let (mut cpu, mut ram) = boot(&[0x13]);
    vectors(&mut ram);
    cpu.step(&mut ram);
    cpu.firq(true);
    cpu.step(&mut ram);
    assert_eq!(cpu.step(&mut ram), 10);
    assert_eq!(cpu.pc, 0x2200);
}

#[test]
fn cwai_stacks_first_and_takes_at_least_20_cycles() {
    let (mut cpu, mut ram) = boot(&[0x3C, 0xAF]); // clears I and F
    vectors(&mut ram);
    cpu.cc = CC_I | CC_F;
    assert_eq!(cpu.step(&mut ram), 16);
    assert_eq!((cpu.s, ram.0[0x7FF4]), (0x7FF4, CC_E));
    assert_eq!(cpu.step(&mut ram), 1);
    cpu.firq(true);
    assert_eq!(cpu.step(&mut ram), 4);
    // FIRQ after CWAI keeps the entire state (E set), so RTI restores all of it.
    assert_eq!(
        (cpu.pc, cpu.cc, cpu.s),
        (0x2200, CC_E | CC_I | CC_F, 0x7FF4)
    );

    let (mut cpu, mut ram) = boot(&[0x3C, 0xFF]);
    vectors(&mut ram);
    cpu.cc = CC_I;
    cpu.step(&mut ram);
    cpu.irq(true);
    assert_eq!(cpu.step(&mut ram), 1, "masked IRQ does not end CWAI");
}

#[test]
fn test_mode_walks_the_address_bus_until_reset() {
    for op in [0x14, 0x15, 0xCD] {
        let (mut cpu, mut ram) = boot(&[op]);
        vectors(&mut ram);
        cpu.step(&mut ram);
        cpu.firq(true);
        for n in 1..=5 {
            assert_eq!(cpu.step(&mut ram), 1);
            assert_eq!(cpu.pc, 0x1001 + n);
        }
        cpu.reset(&mut ram);
        assert_eq!(cpu.run, Run::Running);
    }
}

#[test]
fn save_load_roundtrip() {
    let (mut cpu, mut ram) = boot(&[0x3C, 0xEF]);
    (cpu.a, cpu.b, cpu.dp, cpu.pc) = (1, 2, 3, 0x1000);
    cpu.step(&mut ram);
    cpu.irq(true);
    cpu.firq(true);
    let state = cpu.save();
    // Stable layout.
    assert_eq!(
        state,
        [1, 2, 3, CC_E, 0, 0x40, 0, 0x50, 0, 0x70, 0xF4, 0x7F, 2, 0x10, 2, 3]
    );
    let mut other = Cpu6809::new();
    other.load(&state).unwrap();
    assert_eq!(other, cpu);

    let mut bad = state;
    bad[14] = 4;
    assert_eq!(Cpu6809::new().load(&bad), None);
    assert_eq!(Cpu6809::new().load(&state[1..]), None);
}

/// Every opcode, prefix and postbyte on pseudo-random memory: no panic, sane lengths.
#[test]
fn random_programs_never_panic() {
    let mut seed = 0x6809_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut ram = Ram::new();
    ram.0.fill_with(|| next() as u8);
    let mut cpu = Cpu6809::new();
    for i in 0..2_000_000u32 {
        if cpu.run == Run::FreeRun || i % 4096 == 0 {
            cpu.reset(&mut ram);
            cpu.pc = next() as u16;
        }
        let r = next();
        cpu.irq(r & 0x3F == 0);
        cpu.firq(r & 0xFC0 == 0);
        if r & 0x3F000 == 0 {
            cpu.nmi();
        }
        let t = cpu.step(&mut ram);
        // A run of prefixes is one (arbitrarily long) instruction.
        assert!((1..64).contains(&t), "{t} cycles");
    }
}
