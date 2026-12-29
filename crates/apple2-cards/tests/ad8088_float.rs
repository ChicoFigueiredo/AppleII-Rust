//! Floating point of the AD8088 card with our PROM: commands $21-$2F, the direct entry points
//! of page 4-6 of the manual, and the precision measured against `f64`.

use apple2_cards::{Ad8088, Ad8088Ram};

const STACK: u16 = 0x2000;

struct Apple(Vec<u8>);

impl apple2_cpu::Bus for Apple {
    fn read(&mut self, addr: u16) -> u8 {
        self.0[usize::from(addr)]
    }
    fn write(&mut self, addr: u16, value: u8) {
        self.0[usize::from(addr)] = value;
    }
}

type Number = [u8; 5];

fn number(mantissa: u32, exponent: u8) -> Number {
    let [a, b, c, d] = mantissa.to_le_bytes();
    [a, b, c, d, exponent]
}

fn encode(value: f64) -> Number {
    if value == 0.0 {
        return [0; 5];
    }
    let mut e = value.abs().log2().floor() as i32 + 1;
    let mut m = (value / 2f64.powi(e) * 2f64.powi(31)).round() as i64;
    if m == 1 << 31 {
        (m, e) = (1 << 30, e + 1);
    }
    if m == -(1 << 30) {
        (m, e) = (-(1 << 31), e - 1);
    }
    assert!((-128..128).contains(&e), "{value}");
    number(m as u32, (e + 128) as u8)
}

fn decode(n: Number) -> f64 {
    let m = i32::from_le_bytes([n[0], n[1], n[2], n[3]]);
    f64::from(m) / 2f64.powi(31) * 2f64.powi(i32::from(n[4]) - 128)
}

/// The largest positive and negative numbers, which overflows give.
fn max() -> Number {
    number(0x7FFF_FFFF, 0xFF)
}

fn min() -> Number {
    number(0x8000_0000, 0xFF)
}

struct Rig {
    card: Ad8088,
    apple: Apple,
}

impl Rig {
    fn new() -> Self {
        Self {
            card: Ad8088::new(apple2_roms::AD8088, Ad8088Ram::Plus).unwrap(),
            apple: Apple(vec![0; 0x1_0000]),
        }
    }

    fn wait(&mut self) {
        for _ in 0..10_000 {
            if self.card.io_read(0) & 0x80 != 0 {
                return;
            }
            self.card.clock(100, &mut self.apple);
        }
        panic!("card stays busy");
    }

    fn send(&mut self, port: u8, value: u8) {
        self.wait();
        self.card.io_write(port, value);
    }

    fn run(&mut self, code: u8) {
        self.send(0, code);
        self.wait();
    }

    fn address_b(&mut self, b: u16) {
        let [lo, hi] = b.to_le_bytes();
        self.send(14, lo);
        self.send(15, hi);
    }

    fn put(&mut self, at: u16, bytes: &[u8]) {
        self.apple.0[usize::from(at)..][..bytes.len()].copy_from_slice(bytes);
    }

    fn get(&self, at: u16) -> Number {
        self.apple.0[usize::from(at)..][..5].try_into().unwrap()
    }

    fn unary(&mut self, code: u8, x: Number) -> Number {
        self.put(STACK, &x);
        self.address_b(STACK);
        self.run(code);
        self.get(STACK)
    }

    /// `nos` op `tos`; the result replaces NOS.
    fn binary(&mut self, code: u8, nos: Number, tos: Number) -> Number {
        self.put(STACK, &tos);
        self.put(STACK + 5, &nos);
        self.address_b(STACK);
        self.run(code);
        self.get(STACK + 5)
    }
}

/// A xorshift generator, so that the samples are always the same.
struct Random(u64);

impl Random {
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (hi - lo) * (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Any sign, magnitude between 2^lo and 2^hi.
    fn any(&mut self, lo: f64, hi: f64) -> f64 {
        let sign = if self.uniform(-1.0, 1.0) < 0.0 {
            -1.0
        } else {
            1.0
        };
        sign * self.uniform(lo, hi).exp2()
    }
}

const SAMPLES: usize = 3000;

fn check(name: &str, limit: f64, relative: bool, mut sample: impl FnMut() -> (f64, f64)) {
    let mut worst = 0.0f64;
    for _ in 0..SAMPLES {
        let (got, want) = sample();
        let mut error = (got - want).abs();
        if relative && want != 0.0 {
            error /= want.abs();
        }
        worst = worst.max(error);
    }
    let kind = if relative { "relative" } else { "absolute" };
    println!("{name}: worst {kind} error {worst:.2e}");
    assert!(worst <= limit, "{name}: {worst:e}");
}

#[test]
fn precision_against_f64() {
    let mut rig = Rig::new();
    let mut r = Random(0x2545_F491_4F6C_DD1D);
    // One unit of the 31-bit mantissa, with a little room.
    // Up to three units of the 31-bit mantissa.
    const ULP: f64 = 1.5e-9;
    type Op = fn(f64, f64) -> f64;
    let arithmetic: [(&str, u8, Op); 4] = [
        ("add", 0x25, |a, b| a + b),
        ("subtract", 0x26, |a, b| a - b),
        ("multiply", 0x27, |a, b| a * b),
        ("divide", 0x28, |a, b| a / b),
    ];
    for (name, code, op) in arithmetic {
        check(name, ULP, true, || {
            let (a, b) = (encode(r.any(-30.0, 30.0)), encode(r.any(-30.0, 30.0)));
            (decode(rig.binary(code, a, b)), op(decode(a), decode(b)))
        });
    }
    check("subtract close numbers", ULP, true, || {
        let x = r.any(-30.0, 30.0);
        let (a, b) = (encode(x), encode(x * r.uniform(0.999, 1.001)));
        (decode(rig.binary(0x26, a, b)), decode(a) - decode(b))
    });
    let mut unary = |name, code, limit, relative, f: fn(f64) -> f64, x: &mut dyn FnMut() -> f64| {
        check(name, limit, relative, || {
            let x = encode(x());
            (decode(rig.unary(code, x)), f(decode(x)))
        });
    };
    unary("log2", 0x2A, ULP, true, f64::log2, &mut || {
        r.uniform(-127.0, 126.0).exp2()
    });
    unary("log2 near 1", 0x2A, ULP, true, f64::log2, &mut || {
        r.uniform(0.6, 1.4)
    });
    unary("2^x", 0x2B, ULP, true, f64::exp2, &mut || {
        r.uniform(-126.0, 126.0)
    });
    unary("sin", 0x2D, ULP, false, f64::sin, &mut || {
        r.uniform(-30000.0, 30000.0)
    });
    unary(
        "sin of small angles",
        0x2D,
        ULP,
        true,
        f64::sin,
        &mut || r.uniform(-1.0, 1.0),
    );
    unary("cos", 0x2E, ULP, false, f64::cos, &mut || {
        r.uniform(-10.0, 10.0)
    });
    unary("arctan", 0x2F, ULP, true, f64::atan, &mut || {
        r.any(-12.0, 12.0)
    });
    // The error of the logarithm is multiplied by the exponent, up to 2^7 here.
    check("x^y", 6e-8, true, || {
        let (a, b) = (
            encode(r.uniform(0.01, 1000.0)),
            encode(r.uniform(-12.0, 12.0)),
        );
        (decode(rig.binary(0x2C, a, b)), decode(a).powf(decode(b)))
    });
}

#[test]
fn the_format_is_the_one_of_the_manual() {
    // The constants of page 4-5.
    assert_eq!(encode(std::f64::consts::PI), [0x51, 0xED, 0x87, 0x64, 0x82]);
    assert_eq!(
        encode(std::f64::consts::LN_2),
        [0xFC, 0x0B, 0xB9, 0x58, 0x80]
    );
    let mut rig = Rig::new();
    let zero = [0; 5];
    let one = encode(1.0);
    assert_eq!(rig.binary(0x25, one, encode(-1.0)), zero);
    assert_eq!(rig.binary(0x26, zero, one), encode(-1.0));
    assert_eq!(rig.binary(0x27, zero, one), zero);
    assert_eq!(rig.unary(0x29, zero), zero);
    // -0.5 is -1.0 * 2^-1.
    assert_eq!(rig.unary(0x29, encode(0.5)), number(0x8000_0000, 0x7F));
}

#[test]
fn overflow_saturates_and_underflow_gives_zero() {
    let mut rig = Rig::new();
    let zero = [0; 5];
    let two = encode(2.0);
    let tiny = number(0x4000_0000, 0);
    assert_eq!(rig.binary(0x27, max(), two), max());
    assert_eq!(rig.binary(0x27, two, min()), min());
    assert_eq!(rig.binary(0x27, min(), min()), max());
    assert_eq!(rig.unary(0x29, min()), max());
    assert_eq!(rig.binary(0x27, tiny, tiny), zero);
    assert_eq!(rig.binary(0x28, two, zero), max());
    assert_eq!(rig.binary(0x28, encode(-2.0), zero), min());
    assert_eq!(rig.unary(0x2A, zero), min());
    assert_eq!(rig.unary(0x2B, encode(200.0)), max());
    assert_eq!(rig.unary(0x2B, encode(1e9)), max());
    assert_eq!(rig.unary(0x2B, encode(-200.0)), zero);
    assert_eq!(rig.unary(0x2B, encode(-1e9)), zero);
}

#[test]
fn special_powers() {
    let mut rig = Rig::new();
    let mut pow = |a: f64, b: f64| decode(rig.binary(0x2C, encode(a), encode(b)));
    assert_eq!(pow(5.0, 0.0), 1.0);
    assert_eq!(pow(0.0, 2.0), 0.0);
    assert_eq!(pow(-2.0, 3.0), -8.0);
    assert_eq!(pow(-2.0, 4.0), 16.0);
    assert_eq!(pow(-8.0, 0.5), 0.0);
    for n in 1..1000 {
        let n = f64::from(n);
        assert_eq!(pow(n * n, 0.5), n);
    }
}

#[test]
fn float_and_fix_convert_32_bit_integers() {
    let mut rig = Rig::new();
    for i in [0, 1, -1, -2, 1_000_000, i32::MAX, i32::MIN] {
        let n = rig.unary(0x23, number(i as u32, 0x9F));
        assert_eq!(decode(n), f64::from(i));
    }
    for x in [0.0, 1.5, -1.5, 0.25, -0.25, -100_000.7, 3e9, -3e9, 1e20] {
        let n = rig.unary(0x24, encode(x));
        // `as` saturates, as we do beyond 32 bits.
        let want = decode(encode(x)).floor() as i32;
        assert_eq!(n, number(want as u32, 0x9F), "{x}");
    }
}

#[test]
fn push_and_pop_move_the_stack() {
    let mut rig = Rig::new();
    rig.put(STACK, &encode(6.0));
    rig.address_b(STACK);
    rig.run(0x21);
    rig.put(STACK - 5, &encode(7.0));
    rig.run(0x27);
    assert_eq!(decode(rig.get(STACK)), 42.0);
    // The multiplication left the address at the result; POP goes past it.
    rig.put(STACK + 5, &encode(9.0));
    rig.run(0x22);
    rig.run(0x29);
    assert_eq!(decode(rig.get(STACK + 5)), -9.0);
}

/// Calls an entry point as `FTL` does: from a program in the card's RAM, with a far return
/// address on the stack and then the near one of the `RETF` at FF00:019A.
#[test]
fn direct_calls_from_card_ram() {
    let mut rig = Rig::new();
    let (tos, nos) = (encode(2.0), encode(40.0));
    let mut code = vec![0x0E, 0xB8, 0, 0, 0x50, 0xB8, 0x9A, 0x01, 0x50];
    // mov di, bp, dl (TOS) and si, bx, cl (NOS)
    code.extend([0xBF, tos[0], tos[1], 0xBD, tos[2], tos[3], 0xB2, tos[4]]);
    code.extend([0xBE, nos[0], nos[1], 0xBB, nos[2], nos[3], 0xB1, nos[4]]);
    // jmp FF00:0BB4 (ADD)
    code.extend([0xEA, 0xB4, 0x0B, 0x00, 0xFF]);
    let back = 0x500 + code.len() as u16;
    code[2..4].copy_from_slice(&back.to_le_bytes());
    // Stores DI, BP, DL at Apple $3000 and returns to the PROM.
    code.extend([0xB8, 0x00, 0x10, 0x8E, 0xD8]);
    code.extend([0x89, 0x3E, 0x00, 0x30, 0x89, 0x2E, 0x02, 0x30]);
    code.extend([0x88, 0x16, 0x04, 0x30, 0xCB]);

    // MOVE DATA: the program to 0000:0500, the command table and its description to RAM.
    let copy = |rig: &mut Rig, to: u16, data: &[u8]| {
        rig.put(0x4000, data);
        let block = [to, 0, 0x4000, 0x1000, data.len() as u16];
        let bytes: Vec<u8> = block.iter().flat_map(|w| w.to_le_bytes()).collect();
        rig.put(0x300, &bytes);
        rig.address_b(0x300);
        rig.run(0xFE);
    };
    copy(&mut rig, 0x500, &code);
    copy(&mut rig, 0x600, &[0x00, 0x05, 0x00, 0x00]);
    copy(&mut rig, 0x14, &[0x31, 0x00, 0x06, 0x00, 0x00]);
    rig.run(0x30);
    assert_eq!(decode(rig.get(0x3000)), 42.0);
}
