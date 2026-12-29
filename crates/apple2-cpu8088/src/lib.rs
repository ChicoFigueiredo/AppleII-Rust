//! Intel 8088 interpreter. Documented instructions plus the known behaviour of the undocumented
//! ones (POP CS, the 60-6F/C0/C1/C8/C9 aliases, SALC, SETMO/SETMOC, the byte forms of FE, REP
//! prefixes negating IMUL/IDIV). Validated against SingleStepTests/8088 v3
//! (`tests/singlestep.rs`).
//!
//! # Execution model
//!
//! [`Cpu8088::step`] executes one instruction (or one iteration of a repeated string
//! instruction) and then, at its retirement, serves whatever interrupt is due: NMI or INTR,
//! followed by the single-step trap. A line raised between two calls is therefore sampled at the
//! end of the next instruction, as on the chip.
//!
//! # Timing limits
//!
//! Clocks are the Intel manual figures plus effective address time and 4 clocks per 16-bit
//! transfer (8-bit bus). The prefetch queue and bus cycles are NOT modelled: instruction fetch
//! costs nothing extra, so sequences of short instructions and the refill after a jump run faster
//! here than on a real 8088. Multiply and divide use the middle of the documented range instead
//! of depending on the operands. Code bytes are read from the bus when executed, so
//! self-modifying code that relies on stale prefetched bytes behaves differently.
//!
//! Not modelled: the 8087 (ESC only computes the address and reads the operand), the LOCK pin,
//! wait states and bus arbitration.

mod alu;
mod exec;

pub const CF: u16 = 0x0001;
pub const PF: u16 = 0x0004;
pub const AF: u16 = 0x0010;
pub const ZF: u16 = 0x0040;
pub const SF: u16 = 0x0080;
pub const TF: u16 = 0x0100;
pub const IF: u16 = 0x0200;
pub const DF: u16 = 0x0400;
pub const OF: u16 = 0x0800;

/// Bits of FLAGS that exist; bit 1 and bits 12-15 always read as 1.
const FLAG_BITS: u16 = 0x0FD5;
const FLAG_ONES: u16 = 0xF002;

/// Size of [`Cpu8088::save`].
pub const STATE_LEN: usize = 45;
const STATE_VERSION: u8 = 1;

/// What the 8088 sees: 1 MB of memory (20-bit physical addresses) and 64K of I/O ports. Word
/// accesses are two byte accesses, low byte first.
pub trait Bus {
    fn read(&mut self, addr: u32) -> u8;
    fn write(&mut self, addr: u32, value: u8);
    fn io_read(&mut self, port: u16) -> u8;
    fn io_write(&mut self, port: u16, value: u8);
}

/// A repeated string instruction between two iterations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rep {
    opcode: u8,
    /// REPE/REP (F3) rather than REPNE (F2).
    equal: bool,
    /// Segment override (0 ES, 1 CS, 2 SS, 3 DS).
    seg: Option<u8>,
    cs: u16,
    /// IP of the first prefix (where the instruction starts).
    start: u16,
    /// IP following the opcode.
    next: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cpu8088 {
    pub ax: u16,
    pub cx: u16,
    pub dx: u16,
    pub bx: u16,
    pub sp: u16,
    pub bp: u16,
    pub si: u16,
    pub di: u16,
    pub es: u16,
    pub cs: u16,
    pub ss: u16,
    pub ds: u16,
    pub ip: u16,
    flags: u16,
    halted: bool,
    /// Vector offered by the device asserting INTR.
    intr: Option<u8>,
    nmi_line: bool,
    nmi_pending: bool,
    trap_pending: bool,
    /// POPF has just set TF: the next instruction is not trapped.
    trap_delay: bool,
    /// MOV/POP to a segment register: no interrupt of any kind after this instruction.
    shadow: bool,
    /// CLI: no INTR after this instruction.
    intr_shadow: bool,
    /// FLAGS as they were before STI/POPF. Those two update FLAGS after the chip has already
    /// sampled the interrupt conditions, so retirement sees the old value.
    late_flags: Option<u16>,
    /// Level of the TEST pin as "busy": WAIT spins while true.
    busy: bool,
    rep: Option<Rep>,
    /// Last effective address offset, visible through the register forms of LEA/LES/LDS.
    last_ea: u16,
    /// Last data word read from memory, visible through the same forms and the far transfers
    /// with a register operand.
    opr: u16,
    /// The string instruction finished its count in this step (IP to rewind to if interrupted).
    rep_done: Option<u16>,
    last_interrupt: Option<u8>,
    /// INTR was acknowledged during the latest step.
    inta: bool,
}

impl Default for Cpu8088 {
    /// State after [`Cpu8088::reset`] with zeroed general registers.
    fn default() -> Self {
        Cpu8088 {
            ax: 0,
            cx: 0,
            dx: 0,
            bx: 0,
            sp: 0,
            bp: 0,
            si: 0,
            di: 0,
            es: 0,
            cs: 0xFFFF,
            ss: 0,
            ds: 0,
            ip: 0,
            flags: FLAG_ONES,
            halted: false,
            intr: None,
            nmi_line: false,
            nmi_pending: false,
            trap_pending: false,
            trap_delay: false,
            shadow: false,
            intr_shadow: false,
            late_flags: None,
            busy: false,
            rep: None,
            last_ea: 0,
            opr: 0,
            rep_done: None,
            last_interrupt: None,
            inta: false,
        }
    }
}

impl Cpu8088 {
    pub fn new() -> Self {
        Self::default()
    }

    /// RESET pin: CS=FFFF, IP=0, DS=ES=SS=0, flags cleared. General registers and the levels of
    /// the input lines are kept.
    pub fn reset(&mut self) {
        *self = Cpu8088 {
            ax: self.ax,
            cx: self.cx,
            dx: self.dx,
            bx: self.bx,
            sp: self.sp,
            bp: self.bp,
            si: self.si,
            di: self.di,
            intr: self.intr,
            nmi_line: self.nmi_line,
            busy: self.busy,
            ..Self::default()
        };
    }

    pub fn flags(&self) -> u16 {
        self.flags
    }

    /// Loads FLAGS; the reserved bits keep their fixed values.
    pub fn set_flags(&mut self, value: u16) {
        self.flags = (value & FLAG_BITS) | FLAG_ONES;
    }

    pub fn halted(&self) -> bool {
        self.halted
    }

    /// INTR line: `Some(vector)` while a device asserts it (level), `None` to release it. The
    /// vector is the byte the interrupt controller would put on the bus during INTA.
    pub fn set_intr(&mut self, vector: Option<u8>) {
        self.intr = vector;
    }

    /// NMI line level; a low-to-high change latches one NMI.
    pub fn set_nmi(&mut self, level: bool) {
        self.nmi_pending |= level && !self.nmi_line;
        self.nmi_line = level;
    }

    /// TEST pin: while `busy`, WAIT does not complete.
    pub fn set_busy(&mut self, busy: bool) {
        self.busy = busy;
    }

    /// True if the latest [`Cpu8088::step`] acknowledged INTR (INTA cycle), so the source may
    /// release the line. A software `INT` with the same vector does not count.
    pub fn intr_acknowledged(&self) -> bool {
        self.inta
    }

    /// Vector of the last interrupt or exception entered during the latest [`Cpu8088::step`].
    pub fn last_interrupt(&self) -> Option<u8> {
        self.last_interrupt
    }

    /// True between two iterations of a repeated string instruction.
    pub fn repeating(&self) -> bool {
        self.rep.is_some()
    }

    /// An interrupt is latched or asserted but the last instruction inhibited it.
    pub fn interrupt_held(&self) -> bool {
        (self.shadow && (self.nmi_pending || self.trap_pending || self.intr_enabled()))
            || (self.intr.is_some()
                && (self.intr_shadow || (self.flags & !self.sampled() & IF != 0)))
    }

    /// FLAGS as seen by the interrupt logic at the end of the last instruction.
    fn sampled(&self) -> u16 {
        self.late_flags.unwrap_or(self.flags)
    }

    fn intr_enabled(&self) -> bool {
        self.intr.is_some() && self.flags & IF != 0
    }

    /// Runs one instruction (or one string iteration, or one idle HLT period) and serves the
    /// interrupts due at its end. Returns the clocks spent.
    pub fn step(&mut self, bus: &mut impl Bus) -> u32 {
        self.last_interrupt = None;
        self.inta = false;
        let mut clocks = 0;
        if self.halted {
            clocks = 2;
        } else {
            let trap = self.flags & TF != 0 && !self.trap_delay;
            self.trap_delay = false;
            self.shadow = false;
            self.intr_shadow = false;
            self.late_flags = None;
            self.rep_done = None;
            clocks += self.execute(bus);
            self.trap_pending |= trap;
        }
        clocks + self.retire(bus)
    }

    fn retire(&mut self, bus: &mut impl Bus) -> u32 {
        if self.shadow {
            return 0;
        }
        let nmi = std::mem::take(&mut self.nmi_pending);
        let external = if nmi {
            Some((2, 70))
        } else if !self.intr_shadow && self.sampled() & IF != 0 {
            self.intr.map(|v| (v, 81))
        } else {
            None
        };
        if external.is_none() && !self.trap_pending {
            return 0;
        }
        // An interrupted string instruction resumes at its last prefix only (8088 erratum).
        // This happens even when the interrupted iteration was the last one.
        if let Some(r) = self.rep.take() {
            if (r.cs, r.start) == (self.cs, self.ip) {
                self.ip = r.next.wrapping_sub(2);
            }
        } else if let Some(next) = self.rep_done.take() {
            self.ip = next.wrapping_sub(2);
        }
        self.halted = false;
        let mut clocks = 0;
        // The NMI/INTR sequence looks at TF again: a trap follows it if TF is set when sampled,
        // whether or not one was already pending.
        let mut trap = std::mem::take(&mut self.trap_pending);
        if external.is_some() {
            trap = self.sampled() & TF != 0;
        }
        if let Some((vector, t)) = external {
            self.inta = !nmi;
            self.interrupt(bus, vector);
            clocks += t;
        }
        if trap {
            self.interrupt(bus, 1);
            clocks += 70;
        }
        clocks
    }

    pub fn save(&self) -> [u8; STATE_LEN] {
        let mut s = [0; STATE_LEN];
        s[0] = STATE_VERSION;
        let words = [
            self.ax, self.cx, self.dx, self.bx, self.sp, self.bp, self.si, self.di, self.es,
            self.cs, self.ss, self.ds, self.ip, self.flags,
        ];
        for (i, w) in words.iter().enumerate() {
            s[1 + 2 * i..3 + 2 * i].copy_from_slice(&w.to_le_bytes());
        }
        let bools = [
            self.halted,
            self.nmi_line,
            self.nmi_pending,
            self.trap_pending,
            self.trap_delay,
            self.shadow,
            self.intr_shadow,
            self.busy,
            self.intr.is_some(),
            self.rep.is_some(),
        ];
        let mut bits = 0u16;
        for (i, b) in bools.iter().enumerate() {
            bits |= u16::from(*b) << i;
        }
        s[29..31].copy_from_slice(&bits.to_le_bytes());
        s[31] = self.intr.unwrap_or(0);
        s[32..34].copy_from_slice(&self.last_ea.to_le_bytes());
        if let Some(r) = self.rep {
            s[34] = r.opcode;
            s[35] = u8::from(r.equal);
            s[36] = r.seg.unwrap_or(0xFF);
            s[37..39].copy_from_slice(&r.cs.to_le_bytes());
            s[39..41].copy_from_slice(&r.start.to_le_bytes());
            s[41..43].copy_from_slice(&r.next.to_le_bytes());
        }
        s[43..45].copy_from_slice(&self.opr.to_le_bytes());
        s
    }

    /// Restores [`Cpu8088::save`]; `None` (CPU untouched) on an unknown version.
    pub fn load(&mut self, s: &[u8; STATE_LEN]) -> Option<()> {
        if s[0] != STATE_VERSION {
            return None;
        }
        let w = |i: usize| u16::from_le_bytes([s[i], s[i + 1]]);
        [
            self.ax, self.cx, self.dx, self.bx, self.sp, self.bp, self.si, self.di, self.es,
            self.cs, self.ss, self.ds, self.ip,
        ] = std::array::from_fn(|i| w(1 + 2 * i));
        self.set_flags(w(27));
        let bit = |i: u16| w(29) & (1 << i) != 0;
        self.halted = bit(0);
        self.nmi_line = bit(1);
        self.nmi_pending = bit(2);
        self.trap_pending = bit(3);
        self.trap_delay = bit(4);
        self.shadow = bit(5);
        self.intr_shadow = bit(6);
        self.busy = bit(7);
        self.intr = bit(8).then_some(s[31]);
        self.last_ea = w(32);
        self.opr = w(43);
        self.rep_done = None;
        self.rep = bit(9).then(|| Rep {
            opcode: s[34],
            equal: s[35] != 0,
            seg: (s[36] < 4).then_some(s[36]),
            cs: w(37),
            start: w(39),
            next: w(41),
        });
        self.late_flags = None;
        self.last_interrupt = None;
        self.inta = false;
        Some(())
    }
}
