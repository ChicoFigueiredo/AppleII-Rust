//! Interrupts, prefixes, string instructions and address wrapping, without the external vectors.

use apple2_cpu8088::{Bus, Cpu8088, CF, IF, STATE_LEN, TF, ZF};

struct Ram(Vec<u8>);

impl Bus for Ram {
    fn read(&mut self, a: u32) -> u8 {
        self.0[a as usize]
    }
    fn write(&mut self, a: u32, v: u8) {
        self.0[a as usize] = v;
    }
    fn io_read(&mut self, port: u16) -> u8 {
        port as u8
    }
    fn io_write(&mut self, port: u16, value: u8) {
        self.0[0x8_0000 + usize::from(port)] = value;
    }
}

const CODE: u32 = 0x1_0000;
const STACK_TOP: u16 = 0x0100;

/// Code at 1000:0000, data segment 2000, stack 3000:0100; vector `n` points at 4000:`n*16`.
fn machine(code: &[u8]) -> (Cpu8088, Ram) {
    let mut ram = Ram(vec![0; 0x10_0000]);
    ram.0[CODE as usize..CODE as usize + code.len()].copy_from_slice(code);
    for n in 0..=255u8 {
        let at = usize::from(n) * 4;
        ram.0[at..at + 4].copy_from_slice(&[n.wrapping_mul(16), n >> 4, 0x00, 0x40]);
    }
    let mut cpu = Cpu8088::new();
    (cpu.cs, cpu.ds, cpu.ss, cpu.es) = (0x1000, 0x2000, 0x3000, 0x2000);
    cpu.sp = STACK_TOP;
    (cpu, ram)
}

fn vector_ip(n: u8) -> u16 {
    u16::from_le_bytes([n.wrapping_mul(16), n >> 4])
}

/// Word `i` of the stack, counting from the top.
fn stacked(cpu: &Cpu8088, ram: &Ram, i: u16) -> u16 {
    let at = 0x3_0000 + usize::from(cpu.sp + 2 * i);
    u16::from_le_bytes([ram.0[at], ram.0[at + 1]])
}

#[test]
fn reset_starts_at_ffff0() {
    let mut cpu = Cpu8088::new();
    cpu.ax = 7;
    cpu.cs = 1;
    cpu.ip = 2;
    cpu.set_flags(0xFFFF);
    cpu.reset();
    assert_eq!((cpu.cs, cpu.ip, cpu.ax), (0xFFFF, 0, 7));
    assert_eq!(cpu.flags(), 0xF002);
}

#[test]
fn intr_waits_for_if_and_reports_acknowledge() {
    let (mut cpu, mut ram) = machine(&[0x90, 0x90, 0xFB, 0x90, 0x90]);
    cpu.set_intr(Some(0x21));
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), None);
    cpu.step(&mut ram);
    // STI: one more instruction runs first.
    cpu.step(&mut ram);
    assert_eq!((cpu.last_interrupt(), cpu.ip), (None, 3));
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), Some(0x21));
    assert!(cpu.intr_acknowledged());
    assert_eq!((cpu.cs, cpu.ip), (0x4000, vector_ip(0x21)));
    assert_eq!(cpu.flags() & (IF | TF), 0);
    assert_eq!(stacked(&cpu, &ram, 0), 4);
    assert_eq!(stacked(&cpu, &ram, 1), 0x1000);
    assert_ne!(stacked(&cpu, &ram, 2) & IF, 0);
}

#[test]
fn nmi_is_edge_triggered() {
    let (mut cpu, mut ram) = machine(&[0x90; 4]);
    cpu.set_nmi(true);
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), Some(2));
    (cpu.cs, cpu.ip) = (0x1000, 1);
    cpu.set_nmi(true);
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), None);
    cpu.set_nmi(false);
    cpu.set_nmi(true);
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), Some(2));
}

#[test]
fn hlt_idles_until_an_accepted_interrupt() {
    let (mut cpu, mut ram) = machine(&[0xF4]);
    cpu.step(&mut ram);
    assert!(cpu.halted());
    cpu.set_intr(Some(8));
    assert_eq!(cpu.step(&mut ram), 2);
    assert!(cpu.halted());
    cpu.set_flags(IF);
    cpu.step(&mut ram);
    assert!(!cpu.halted());
    assert_eq!(cpu.last_interrupt(), Some(8));
    assert_eq!(stacked(&cpu, &ram, 0), 1);
}

#[test]
fn trap_flag_single_steps() {
    let (mut cpu, mut ram) = machine(&[0x40, 0x40]);
    cpu.set_flags(TF);
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), Some(1));
    assert_eq!((cpu.ax, stacked(&cpu, &ram, 0)), (1, 1));
}

#[test]
fn popf_setting_tf_traps_after_the_second_instruction() {
    let (mut cpu, mut ram) = machine(&[0x9D, 0x40, 0x40]);
    cpu.sp = 0x00FE;
    ram.0[0x3_00FE..0x3_0100].copy_from_slice(&TF.to_le_bytes());
    cpu.step(&mut ram);
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), None);
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), Some(1));
    assert_eq!(cpu.ax, 2);
}

#[test]
fn segment_load_holds_off_interrupts() {
    // MOV SS,AX; MOV SP,BX
    let (mut cpu, mut ram) = machine(&[0x8E, 0xD0, 0x89, 0xDC]);
    (cpu.ax, cpu.bx) = (0x3000, 0x0080);
    cpu.set_nmi(true);
    cpu.step(&mut ram);
    assert_eq!((cpu.last_interrupt(), cpu.interrupt_held()), (None, true));
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), Some(2));
    assert_eq!(cpu.sp, 0x0080 - 6);
}

#[test]
fn segment_override_and_lock_prefixes() {
    // LOCK ES: MOV AX,[0010]; CS: MOV BL,[0000]
    let (mut cpu, mut ram) = machine(&[0xF0, 0x26, 0xA1, 0x10, 0x00, 0x2E, 0x8A, 0x1E, 0, 0]);
    cpu.es = 0x5000;
    ram.0[0x5_0010..0x5_0012].copy_from_slice(&[0x34, 0x12]);
    cpu.step(&mut ram);
    assert_eq!((cpu.ax, cpu.ip), (0x1234, 5));
    cpu.step(&mut ram);
    assert_eq!(cpu.bx, 0x00F0);
}

#[test]
fn a_segment_of_prefixes_returns() {
    let (mut cpu, mut ram) = machine(&[]);
    ram.0[CODE as usize..CODE as usize + 0x1_0000].fill(0x26);
    cpu.step(&mut ram);
}

#[test]
fn rep_runs_one_iteration_per_step() {
    // REP MOVSB
    let (mut cpu, mut ram) = machine(&[0xF3, 0xA4]);
    (cpu.cx, cpu.di) = (3, 0x100);
    ram.0[0x2_0000..0x2_0003].copy_from_slice(b"abc");
    cpu.step(&mut ram);
    assert_eq!((cpu.cx, cpu.ip, cpu.repeating()), (2, 0, true));
    cpu.step(&mut ram);
    cpu.step(&mut ram);
    assert_eq!((cpu.cx, cpu.ip, cpu.repeating()), (0, 2, false));
    assert_eq!(&ram.0[0x2_0100..0x2_0103], b"abc");
}

#[test]
fn rep_overwriting_itself_keeps_running() {
    // REP STOSB over its own bytes.
    let (mut cpu, mut ram) = machine(&[0xF3, 0xAA]);
    (cpu.es, cpu.cx, cpu.ax) = (0x1000, 4, 0x90);
    while {
        cpu.step(&mut ram);
        cpu.repeating()
    } {}
    assert_eq!((cpu.cx, cpu.di, cpu.ip), (0, 4, 2));
}

#[test]
fn repe_and_repne_stop_on_the_flag() {
    // REPE CMPSB; REPNE SCASB
    let (mut cpu, mut ram) = machine(&[0xF3, 0xA6, 0xF2, 0xAE]);
    ram.0[0x2_0000..0x2_0004].copy_from_slice(b"abXd");
    ram.0[0x2_0010..0x2_0014].copy_from_slice(b"abcd");
    (cpu.cx, cpu.di) = (4, 0x10);
    while {
        cpu.step(&mut ram);
        cpu.repeating()
    } {}
    assert_eq!((cpu.cx, cpu.si, cpu.flags() & ZF), (1, 3, 0));
    (cpu.cx, cpu.di, cpu.ax) = (4, 0x10, u16::from(b'c'));
    while {
        cpu.step(&mut ram);
        cpu.repeating()
    } {}
    assert_eq!((cpu.cx, cpu.di, cpu.flags() & ZF), (1, 0x13, ZF));
}

#[test]
fn interrupted_rep_keeps_only_the_last_prefix() {
    // ES: REP LODSB resumes at REP (segment override lost); REP ES: LODSB resumes at ES:.
    for (code, resume) in [([0x26, 0xF3, 0xAC], 1), ([0xF3, 0x26, 0xAC], 1)] {
        let (mut cpu, mut ram) = machine(&code);
        cpu.set_flags(IF);
        cpu.cx = 5;
        cpu.step(&mut ram);
        cpu.set_intr(Some(9));
        cpu.step(&mut ram);
        assert_eq!(cpu.last_interrupt(), Some(9));
        assert_eq!((cpu.cx, stacked(&cpu, &ram, 0)), (3, resume));
        assert!(!cpu.repeating());
    }
}

#[test]
fn save_and_load_resume_a_repeated_string() {
    // REP MOVSB
    let (mut cpu, mut ram) = machine(&[0xF3, 0xA4]);
    (cpu.cx, cpu.di) = (3, 0x200);
    ram.0[0x2_0000..0x2_0003].copy_from_slice(b"xyz");
    cpu.step(&mut ram);
    let mut other = Cpu8088::new();
    other.load(&cpu.save()).unwrap();
    assert_eq!((other.save(), other.repeating()), (cpu.save(), true));
    while other.repeating() {
        other.step(&mut ram);
    }
    assert_eq!(&ram.0[0x2_0200..0x2_0203], b"xyz");
    assert_eq!((other.cx, other.ip), (0, 2));
    let mut bad = [0; STATE_LEN];
    bad[0] = 0xEE;
    assert!(other.load(&bad).is_none());
}

#[test]
fn words_wrap_inside_the_segment_and_addresses_at_1mb() {
    // MOV AX,[FFFF]
    let (mut cpu, mut ram) = machine(&[0xA1, 0xFF, 0xFF]);
    (ram.0[0x2_FFFF], ram.0[0x2_0000]) = (0x34, 0x12);
    cpu.step(&mut ram);
    assert_eq!(cpu.ax, 0x1234);
    // DS:0010 with DS=FFFF is physical 00000.
    let (mut cpu, mut ram) = machine(&[0xA0, 0x10, 0x00]);
    cpu.ds = 0xFFFF;
    ram.0[0] = 0x5A;
    cpu.step(&mut ram);
    assert_eq!(cpu.ax, 0x005A);
}

#[test]
fn wait_spins_while_test_is_busy() {
    let (mut cpu, mut ram) = machine(&[0x9B, 0x90]);
    cpu.set_busy(true);
    cpu.step(&mut ram);
    cpu.step(&mut ram);
    assert_eq!(cpu.ip, 0);
    cpu.set_busy(false);
    cpu.step(&mut ram);
    assert_eq!(cpu.ip, 1);
}

#[test]
fn ports_and_divide_error() {
    // IN AX,40; OUT 7,AL; DIV BL (BL=0)
    let (mut cpu, mut ram) = machine(&[0xE5, 0x40, 0xE6, 0x07, 0xF6, 0xF3]);
    cpu.step(&mut ram);
    assert_eq!(cpu.ax, 0x4140);
    cpu.step(&mut ram);
    assert_eq!(ram.0[0x8_0007], 0x40);
    cpu.step(&mut ram);
    assert_eq!(cpu.last_interrupt(), Some(0));
    assert!(!cpu.intr_acknowledged());
    assert_eq!(stacked(&cpu, &ram, 0), 6);
    assert_eq!(cpu.ax, 0x4140);
    assert_eq!(cpu.flags() & CF, 0);
}
