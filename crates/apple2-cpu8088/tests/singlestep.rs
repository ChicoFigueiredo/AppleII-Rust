//! 8088 validation against the SingleStepTests/8088 v3 vectors (MIT,
//! github.com/SingleStepTests/8088), captured on a real D8088.
//!
//! The vectors are not in Git: `tools/conformance/fetch-8088-tests.sh` downloads them at a pinned
//! SHA into `target/conformance-cache/cpu-cards/8088-tests`. Without them the test reports
//! BLOCKED and returns. The test is `#[ignore]` (millions of cases); run it with
//! `cargo test -p apple2-cpu8088 --release --test singlestep -- --ignored --nocapture`.
//! It writes `tests/conformance/reports/8088-singlestep.md`.
//!
//! Compared per vector: all registers, FLAGS under the vector's own undefined-flag mask, every
//! RAM byte listed or written, and the I/O port sequence. Clocks are only measured: the core
//! does not model the prefetch queue, so they are not part of pass/fail.
//!
//! `tin_halt_tf` is run and reported but not asserted: its pins rise at chosen bus clocks (before
//! the first instruction, or between it and HLT), which an instruction-stepped replay cannot
//! reproduce.
//!
//! Not run: `tin_cycle` and `wait` (pins change at given bus clocks), `acid88` and `8088mph`
//! (timing captures).

use apple2_cpu8088::{Bus, Cpu8088};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Directory under `v3/full` and whether it asserts the interrupt pins.
const SUITES: [(&str, bool); 7] = [
    ("core", false),
    ("supplemental", false),
    ("undefined/core", false),
    ("tin_instruction", true),
    ("undefined/tin_instruction", true),
    ("tin_rep_prefix", true),
    ("tin_halt_tf", true),
];

/// Known divergence: `lock cli` #1274 ends its capture before the padding NOP that the replay
/// runs (same final state otherwise).
const KNOWN_FAILURE: (&str, &str, &str) = ("tin_instruction", "FA", "#1274 `lock cli`: ip got ");

/// Clock-timed suite: reported, not asserted.
const TIMED: &str = "tin_halt_tf";

/// Vector the test hardware drives during INTA.
const INTR_VECTOR: u8 = 0x20;

#[derive(Default)]
struct State {
    regs: [u16; 14],
    present: u16,
    ram: Vec<(u32, u8)>,
    queue: usize,
}

#[derive(Default)]
struct Case {
    name: String,
    bytes: usize,
    init: State,
    fin: State,
    flag_mask: u16,
    clocks: u32,
    io: Vec<(u16, bool)>,
    intr: bool,
    nmi: bool,
}

fn u32le(b: &[u8]) -> u32 {
    u32::from_le_bytes(b[..4].try_into().unwrap())
}

fn u16le(b: &[u8]) -> u16 {
    u16::from_le_bytes(b[..2].try_into().unwrap())
}

fn chunks(mut b: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    std::iter::from_fn(move || {
        if b.len() < 8 {
            return None;
        }
        let len = u32le(&b[4..]) as usize;
        let (id, data) = (&b[..4], &b[8..8 + len]);
        b = &b[8 + len..];
        Some((id, data))
    })
}

/// Register chunk: presence mask, then one word per set bit (AX BX CX DX CS SS DS ES SP BP SI
/// DI IP FLAGS).
fn regs(d: &[u8], out: &mut [u16; 14]) -> u16 {
    let present = u16le(d);
    let mut at = 2;
    for (i, r) in out.iter_mut().enumerate() {
        if present & (1 << i) != 0 {
            *r = u16le(&d[at..]);
            at += 2;
        }
    }
    present
}

fn state(d: &[u8], case_mask: &mut u16) -> State {
    let mut s = State::default();
    for (id, d) in chunks(d) {
        match id {
            b"REGS" => s.present = regs(d, &mut s.regs),
            b"RMSK" => {
                let mut m = [0xFFFF; 14];
                regs(d, &mut m);
                *case_mask &= m[13];
            }
            b"RAM " => s.ram.extend(
                d[4..]
                    .as_chunks::<5>()
                    .0
                    .iter()
                    .take(u32le(d) as usize)
                    .map(|e| (u32le(e), e[4])),
            ),
            b"QUEU" => s.queue = u32le(d) as usize,
            _ => {}
        }
    }
    s
}

fn parse(file: &[u8]) -> Vec<Case> {
    let mut cases = Vec::new();
    let mut file_mask = 0xFFFF;
    for (id, d) in chunks(file) {
        if id == b"RMSK" {
            let mut m = [0xFFFF; 14];
            regs(d, &mut m);
            file_mask = m[13];
        }
        if id != b"TEST" {
            continue;
        }
        let mut c = Case {
            flag_mask: file_mask,
            ..Default::default()
        };
        for (id, d) in chunks(&d[4..]) {
            match id {
                b"NAME" => c.name = String::from_utf8_lossy(&d[4..]).into_owned(),
                b"BYTS" => c.bytes = u32le(d) as usize,
                b"INIT" => c.init = state(d, &mut c.flag_mask),
                b"FINA" => c.fin = state(d, &mut c.flag_mask),
                b"CYCL" => {
                    c.clocks = u32le(d);
                    for r in d[4..].as_chunks::<15>().0 {
                        c.intr |= r[0] & 0x10 != 0;
                        c.nmi |= r[0] & 0x20 != 0;
                        let status = r[11] & 7;
                        if r[0] & 1 != 0 && (status == 1 || status == 2) {
                            c.io.push((u32le(&r[1..]) as u16, status == 2));
                        }
                    }
                }
                _ => {}
            }
        }
        cases.push(c);
    }
    cases
}

struct Machine {
    ram: Vec<u8>,
    written: Vec<u32>,
    io: Vec<(u16, bool)>,
}

impl Bus for Machine {
    fn read(&mut self, a: u32) -> u8 {
        self.ram[a as usize]
    }
    fn write(&mut self, a: u32, v: u8) {
        self.ram[a as usize] = v;
        self.written.push(a);
    }
    fn io_read(&mut self, p: u16) -> u8 {
        self.io.push((p, false));
        0xFF
    }
    fn io_write(&mut self, p: u16, _: u8) {
        self.io.push((p, true));
    }
}

const NAMES: [&str; 14] = [
    "ax", "bx", "cx", "dx", "cs", "ss", "ds", "es", "sp", "bp", "si", "di", "ip", "flags",
];

fn registers(c: &Cpu8088) -> [u16; 14] {
    [
        c.ax,
        c.bx,
        c.cx,
        c.dx,
        c.cs,
        c.ss,
        c.ds,
        c.es,
        c.sp,
        c.bp,
        c.si,
        c.di,
        c.ip,
        c.flags(),
    ]
}

/// Runs one vector; returns the clocks and the differences.
fn run(m: &mut Machine, c: &Case, pins: bool, two: bool) -> (u32, Vec<String>) {
    for &(a, v) in &c.init.ram {
        m.ram[a as usize] = v;
    }
    let r = c.init.regs;
    let mut cpu = Cpu8088::new();
    [
        cpu.ax, cpu.bx, cpu.cx, cpu.dx, cpu.cs, cpu.ss, cpu.ds, cpu.es, cpu.sp, cpu.bp, cpu.si,
        cpu.di, cpu.ip,
    ] = r[..13].try_into().unwrap();
    cpu.set_flags(r[13]);
    if pins {
        cpu.set_intr(c.intr.then_some(INTR_VECTOR));
        cpu.set_nmi(c.nmi);
    }
    let mut clocks = cpu.step(m);
    // Vectors made of a setup instruction followed by the one under test.
    if two && cpu.cs == r[4] && usize::from(cpu.ip.wrapping_sub(r[12])) < c.bytes {
        clocks += cpu.step(m);
    }
    while cpu.repeating() {
        clocks += cpu.step(m);
    }
    let mut stale = Vec::new();
    if pins {
        // The vectors pad with NOPs until a held-off interrupt or trap is taken.
        for _ in 0..3 {
            if !(cpu.interrupt_held() || cpu.flags() & apple2_cpu8088::TF != 0) {
                break;
            }
            // A capture starting with an empty queue ends right after CLI.
            if c.name.ends_with("cli") && c.init.queue == 0 && cpu.flags() & apple2_cpu8088::TF == 0
            {
                break;
            }
            // After POP CS / MOV CS the chip runs the NOPs already in its prefetch queue,
            // which the core does not model: provide them at the new CS:IP.
            if cpu.cs != r[4] && (c.name.ends_with("pop cs") || c.name.contains("mov cs,")) {
                let at = (u32::from(cpu.cs) << 4) + u32::from(cpu.ip);
                for o in 0..2 {
                    let a = (at + o) & 0xF_FFFF;
                    if !c.init.ram.iter().any(|e| e.0 == a) {
                        m.ram[a as usize] = 0x90;
                        stale.push(a);
                    }
                }
            }
            clocks += cpu.step(m);
            while cpu.repeating() {
                clocks += cpu.step(m);
            }
        }
    }

    for &a in &stale {
        m.ram[a as usize] = 0;
    }
    let mut diff = Vec::new();
    let got = registers(&cpu);
    for i in 0..14 {
        let want = if c.fin.present & (1 << i) != 0 {
            c.fin.regs[i]
        } else {
            r[i]
        };
        let mask = if i == 13 { c.flag_mask } else { 0xFFFF };
        if got[i] & mask != want & mask {
            diff.push(format!("{} got {:04x} want {:04x}", NAMES[i], got[i], want));
        }
    }
    let mut want: BTreeMap<u32, u8> = c.init.ram.iter().copied().collect();
    want.extend(c.fin.ram.iter().copied());
    // FLAGS stacked by a divide error carries the same undefined bits.
    let stacked = (cpu.last_interrupt() == Some(0)).then(|| {
        let at = |o: u16| ((u32::from(cpu.ss) << 4) + u32::from(cpu.sp.wrapping_add(o))) & 0xF_FFFF;
        [at(4), at(5)]
    });
    let ram_mask = |a: u32| match stacked {
        Some([lo, _]) if a == lo => c.flag_mask as u8,
        Some([_, hi]) if a == hi => (c.flag_mask >> 8) as u8,
        _ => 0xFF,
    };
    for &a in &m.written {
        if !want.contains_key(&a) {
            diff.push(format!("stray write at {a:05x}"));
        }
    }
    for (&a, &v) in &want {
        let got = m.ram[a as usize];
        if got & ram_mask(a) != v & ram_mask(a) {
            diff.push(format!("ram[{a:05x}] got {got:02x} want {v:02x}"));
        }
    }
    if m.io != c.io {
        diff.push(format!("io {:x?} want {:x?}", m.io, c.io));
    }
    for &a in want.keys().chain(&m.written) {
        m.ram[a as usize] = 0;
    }
    m.written.clear();
    m.io.clear();
    (clocks, diff)
}

#[derive(Default, Clone, Copy)]
struct Clocks {
    n: u64,
    ours: u64,
    real: u64,
    abs: u64,
    exact: u64,
}

impl Clocks {
    fn add(&mut self, o: &Clocks) {
        self.n += o.n;
        self.ours += o.ours;
        self.real += o.real;
        self.abs += o.abs;
        self.exact += o.exact;
    }
}

#[derive(Default)]
struct FileResult {
    pass: u32,
    fail: u32,
    first: Option<String>,
    /// Clocks for vectors starting with an empty and with a full prefetch queue.
    clocks: [Clocks; 2],
}

fn gather(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut v: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.to_string_lossy().ends_with(".MOO.gz"))
        .collect();
    v.sort();
    v
}

#[test]
#[ignore = "needs tools/conformance/fetch-8088-tests.sh; writes tests/conformance/reports/8088-singlestep.md"]
fn i8088_singlestep_vectors() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = std::env::var_os("I8088_TESTS_CACHE")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("target/conformance-cache/cpu-cards/8088-tests"))
        .join("v3/full");
    let mut jobs = Vec::new();
    for (suite, pins) in SUITES {
        let files = gather(&dir.join(suite));
        if files.is_empty() {
            println!(
                "BLOCKED: vetores ausentes em `{}`. Rode `tools/conformance/fetch-8088-tests.sh`.",
                dir.join(suite).display()
            );
            return;
        }
        jobs.extend(files.into_iter().map(|f| (suite, pins, f)));
    }

    let results = Mutex::new(BTreeMap::new());
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut m = Machine {
                    ram: vec![0; 0x10_0000],
                    written: Vec::new(),
                    io: Vec::new(),
                };
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((suite, pins, path)) = jobs.get(i) else {
                        break;
                    };
                    let mut bytes = Vec::new();
                    flate2::read::GzDecoder::new(std::fs::File::open(path).unwrap())
                        .read_to_end(&mut bytes)
                        .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                    let name = path.file_name().unwrap().to_string_lossy();
                    let name = name.trim_end_matches(".MOO.gz").to_string();
                    let two = *suite == "undefined/core"
                        || *suite == "tin_halt_tf"
                        || (*suite == "supplemental" && name == "2F");
                    let mut res = FileResult::default();
                    for (n, c) in parse(&bytes).iter().enumerate() {
                        let (t, diff) = run(&mut m, c, *pins, two);
                        let k = &mut res.clocks[usize::from(c.init.queue > 0)];
                        k.n += 1;
                        k.ours += u64::from(t);
                        k.real += u64::from(c.clocks);
                        k.abs += u64::from(t.abs_diff(c.clocks));
                        k.exact += u64::from(t == c.clocks);
                        if diff.is_empty() {
                            res.pass += 1;
                        } else {
                            res.fail += 1;
                            res.first.get_or_insert_with(|| {
                                format!("#{n} `{}`: {}", c.name, diff.join("; "))
                            });
                        }
                    }
                    results.lock().unwrap().insert((*suite, name), res);
                }
            });
        }
    });
    report(&root, &results.into_inner().unwrap());
}

fn report(root: &Path, results: &BTreeMap<(&str, String), FileResult>) {
    let (mut pass, mut fail) = (0u64, 0u64);
    let mut timed = (0, 0);
    for ((suite, _), r) in results {
        if *suite == TIMED {
            timed = (r.pass, r.fail);
        } else {
            pass += u64::from(r.pass);
            fail += u64::from(r.fail);
        }
    }
    let mut md = String::new();
    let w = &mut md;
    writeln!(w, "# 8088: SingleStepTests/8088 (v3)\n").unwrap();
    writeln!(w, "Vetores: github.com/SingleStepTests/8088 (MIT), SHA fixo em `tools/conformance/fetch-8088-tests.sh`, capturados num D8088 real.").unwrap();
    writeln!(w, "Teste: `cargo test -p apple2-cpu8088 --release --test singlestep -- --ignored --nocapture`.\n").unwrap();
    writeln!(w, "Compara registradores, FLAGS com a máscara de flags indefinidas do próprio vetor, RAM e sequência de portas.").unwrap();
    writeln!(w, "Não executados: `tin_cycle` e `wait` (os pinos mudam em clocks de barramento), `acid88` e `8088mph` (capturas de temporização).\n").unwrap();
    writeln!(w, "## Resultado\n").unwrap();
    writeln!(w, "- Vetores: {}", pass + fail).unwrap();
    writeln!(w, "- Passam: {pass}").unwrap();
    writeln!(w, "- Falham: {fail}\n").unwrap();
    writeln!(w, "A única falha conhecida é `tin_instruction/FA` #1274 (`lock cli`): a captura termina antes do NOP de preenchimento que a repetição executa; só o IP difere.\n").unwrap();
    writeln!(w, "Fora desta conta: `{TIMED}` ({} passam, {} divergem). Nele os pinos sobem em clocks de barramento escolhidos (antes da primeira instrução ou entre ela e o HLT), o que a repetição instrução a instrução não reproduz.\n", timed.0, timed.1).unwrap();
    writeln!(
        w,
        "| Conjunto | Arquivos | Passam | Falham |\n|---|---|---|---|"
    )
    .unwrap();
    for (suite, _) in SUITES {
        let rs: Vec<_> = results
            .iter()
            .filter(|(k, _)| k.0 == suite)
            .map(|(_, r)| r)
            .collect();
        let p: u64 = rs.iter().map(|r| u64::from(r.pass)).sum();
        let f: u64 = rs.iter().map(|r| u64::from(r.fail)).sum();
        writeln!(w, "| `{suite}` | {} | {p} | {f} |", rs.len()).unwrap();
    }
    if fail > 0 {
        writeln!(w, "\n## Arquivos com falha\n").unwrap();
        writeln!(
            w,
            "| Arquivo | Falhas / total | Primeira divergência |\n|---|---|---|"
        )
        .unwrap();
        for ((s, n), r) in results.iter().filter(|(_, r)| r.fail > 0) {
            writeln!(
                w,
                "| `{s}/{n}` | {} / {} | {} |",
                r.fail,
                r.pass + r.fail,
                r.first.as_deref().unwrap_or("").replace('|', "\\|")
            )
            .unwrap();
        }
    }
    writeln!(
        w,
        "\n## Clocks (conjunto `core`, medidos; não contam como falha)\n"
    )
    .unwrap();
    writeln!(w, "O núcleo não modela a fila de prefetch nem o barramento: usa a tabela da Intel, o cálculo do endereço efetivo e 4 clocks por transferência de 16 bits.\n").unwrap();
    writeln!(w, "| Fila inicial | Vetores | Média emulada | Média real | Diferença média | Erro absoluto médio | Exatos |\n|---|---|---|---|---|---|---|").unwrap();
    let mut total = [Clocks::default(); 2];
    for (_, r) in results.iter().filter(|(k, _)| k.0 == "core") {
        total[0].add(&r.clocks[0]);
        total[1].add(&r.clocks[1]);
    }
    for (label, k) in ["vazia", "cheia"].iter().zip(total) {
        let n = k.n.max(1) as f64;
        writeln!(
            w,
            "| {label} | {} | {:.2} | {:.2} | {:+.2} | {:.2} | {:.1}% |",
            k.n,
            k.ours as f64 / n,
            k.real as f64 / n,
            (k.ours as f64 - k.real as f64) / n,
            k.abs as f64 / n,
            100.0 * k.exact as f64 / n
        )
        .unwrap();
    }
    writeln!(w, "\n### Por arquivo (`core`)\n").unwrap();
    writeln!(
        w,
        "| Arquivo | Passam | Falham | Média emulada | Média real |\n|---|---|---|---|---|"
    )
    .unwrap();
    for ((_, n), r) in results.iter().filter(|(k, _)| k.0 == "core") {
        let mut k = r.clocks[0];
        k.add(&r.clocks[1]);
        let d = k.n.max(1) as f64;
        writeln!(
            w,
            "| `{n}` | {} | {} | {:.1} | {:.1} |",
            r.pass,
            r.fail,
            k.ours as f64 / d,
            k.real as f64 / d
        )
        .unwrap();
    }
    std::fs::write(
        root.join("tests/conformance/reports/8088-singlestep.md"),
        &md,
    )
    .unwrap();
    println!("{}", md.split("\n### Por arquivo").next().unwrap());
    let (suite, file, first) = KNOWN_FAILURE;
    let known = results.iter().any(|((s, n), r)| {
        *s == suite
            && n == file
            && r.first
                .as_ref()
                .is_some_and(|d| d.starts_with(first) && !d.contains(';'))
    });
    assert!(
        fail == 1 && known,
        "veja tests/conformance/reports/8088-singlestep.md"
    );
}
