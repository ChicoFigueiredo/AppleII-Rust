//! MC6809 validation against the neetandev/m6809 single-instruction vectors (data MIT-0,
//! generated with the MAME m6809 core; MOO format).
//!
//! The vectors are not in Git: `tools/conformance/fetch-6809-tests.sh` downloads them at a
//! pinned SHA into `target/conformance-cache/cpu-cards/6809-tests/v1`. Without them the test
//! reports BLOCKED and returns. Compared per vector: all registers, RAM and every bus cycle
//! (address, data, direction), hence also the cycle count.

use apple2_cpu6809::{Bus, Cpu6809};
use std::path::PathBuf;

/// One machine cycle: address, data, is-write. `None` for a cycle without bus access.
type Cycle = Option<(u16, u8, bool)>;

struct Trace {
    ram: Vec<u8>,
    log: Vec<(u16, u8, bool)>,
}

impl Bus for Trace {
    fn read(&mut self, a: u16) -> u8 {
        let v = self.ram[a as usize];
        self.log.push((a, v, false));
        v
    }
    fn write(&mut self, a: u16, v: u8) {
        self.ram[a as usize] = v;
        self.log.push((a, v, true));
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        head
    }
    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().unwrap())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn chunk(&mut self) -> (&'a [u8], Reader<'a>) {
        let tag = self.take(4);
        let len = self.u32() as usize;
        (tag, Reader(self.take(len)))
    }
}

#[derive(Default)]
struct State {
    cpu: Cpu6809,
    ram: Vec<(u16, u8)>,
}

fn state(mut r: Reader) -> State {
    let mut s = State::default();
    while !r.0.is_empty() {
        let (tag, mut c) = r.chunk();
        match tag {
            b"REGS" => {
                assert_eq!(c.u16(), 0x01FF, "every register present");
                let z = &mut s.cpu;
                (z.pc, z.s, z.u, z.x, z.y) = (c.u16(), c.u16(), c.u16(), c.u16(), c.u16());
                z.dp = c.u16() as u8;
                z.a = c.u16() as u8;
                z.b = c.u16() as u8;
                z.cc = c.u16() as u8;
            }
            b"RAM " => s.ram = (0..c.u32()).map(|_| (c.u32() as u16, c.u8())).collect(),
            other => panic!("unknown state chunk {other:?}"),
        }
    }
    s
}

struct Case {
    name: String,
    initial: State,
    fin: State,
    cycles: Vec<Cycle>,
}

fn case(mut r: Reader) -> Case {
    r.u32(); // index
    let (mut name, mut initial, mut fin, mut cycles) = Default::default();
    while !r.0.is_empty() {
        let (tag, mut c) = r.chunk();
        match tag {
            b"NAME" => {
                let n = c.u32() as usize;
                name = String::from_utf8_lossy(c.take(n)).into_owned();
            }
            b"INIT" => initial = state(c),
            b"FINA" => fin = state(c),
            b"CYCL" => {
                cycles = (0..c.u32())
                    .map(|_| {
                        let pins = c.u8();
                        let (addr, data) = (c.u16(), c.u8());
                        let status = c.take(4);
                        (pins != 0).then_some((addr, data, status[1] == b'w'))
                    })
                    .collect();
            }
            _ => {}
        }
    }
    Case {
        name,
        initial,
        fin,
        cycles,
    }
}

fn cases(data: &[u8]) -> Vec<Case> {
    let mut r = Reader(data);
    let (magic, mut header) = r.chunk();
    assert_eq!(magic, b"MOO ");
    header.take(4);
    let count = header.u32() as usize;
    let mut out = Vec::with_capacity(count);
    while !r.0.is_empty() {
        let (tag, body) = r.chunk();
        if tag == b"TEST" {
            out.push(case(body));
        }
    }
    assert_eq!(out.len(), count);
    out
}

#[test]
fn m6809_singlestep_vectors() {
    let dir = std::env::var_os("M6809_TESTS_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/conformance-cache/cpu-cards/6809-tests")
        })
        .join("v1");
    let Ok(manifest) = std::fs::read_to_string(dir.join("manifest.txt")) else {
        println!(
            "BLOCKED: 6809 vectors missing in `{}`; run tools/conformance/fetch-6809-tests.sh",
            dir.display()
        );
        return;
    };

    let (mut files, mut pass, mut fail) = (0, 0u32, 0u32);
    let mut report = Vec::new();
    let mut ram = vec![0u8; 0x10000];
    for line in manifest.lines() {
        let (stem, count) = line.rsplit_once(' ').unwrap();
        let list = cases(&std::fs::read(dir.join(format!("{stem}.moo"))).unwrap());
        assert_eq!(list.len(), count.parse::<usize>().unwrap(), "{stem}");
        files += 1;
        let mut bad = 0;
        for c in &list {
            for &(a, v) in &c.initial.ram {
                ram[a as usize] = v;
            }
            let mut cpu = c.initial.cpu.clone();
            let mut bus = Trace {
                ram: std::mem::take(&mut ram),
                log: Vec::new(),
            };
            let cycles = cpu.step(&mut bus);
            ram = bus.ram;

            let got = [
                cpu.pc,
                cpu.s,
                cpu.u,
                cpu.x,
                cpu.y,
                cpu.dp.into(),
                cpu.a.into(),
                cpu.b.into(),
                cpu.cc.into(),
            ];
            let e = &c.fin.cpu;
            let want = [
                e.pc,
                e.s,
                e.u,
                e.x,
                e.y,
                e.dp.into(),
                e.a.into(),
                e.b.into(),
                e.cc.into(),
            ];
            let want_log: Vec<_> = c.cycles.iter().flatten().copied().collect();
            let ok = got == want
                && cycles as usize == c.cycles.len()
                && bus.log == want_log
                && c.fin.ram.iter().all(|&(a, v)| ram[a as usize] == v);
            if ok {
                pass += 1;
            } else {
                fail += 1;
                bad += 1;
                if bad == 1 {
                    report.push(format!(
                        "{stem} `{}`: regs {got:04x?} want {want:04x?}; cycles {cycles} want {}; bus {:04x?} want {:04x?}",
                        c.name,
                        c.cycles.len(),
                        bus.log,
                        want_log
                    ));
                }
            }
            for &(a, _) in c.initial.ram.iter().chain(&c.fin.ram) {
                ram[a as usize] = 0;
            }
        }
    }
    println!("6809 singlestep: {files} opcode files, {pass} passed, {fail} failed");
    assert_eq!(
        fail,
        0,
        "{} opcodes fail:\n{}",
        report.len(),
        report.join("\n")
    );
}
