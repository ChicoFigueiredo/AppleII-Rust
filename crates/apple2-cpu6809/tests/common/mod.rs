use apple2_cpu6809::{Bus, Cpu6809};

/// CPU with registers set by `f` (the struct has private interrupt state).
pub fn cpu_with(f: impl FnOnce(&mut Cpu6809)) -> Cpu6809 {
    let mut cpu = Cpu6809::new();
    f(&mut cpu);
    cpu
}

pub struct Ram(pub Vec<u8>);

impl Ram {
    pub fn new() -> Self {
        Ram(vec![0; 0x10000])
    }
    pub fn put(&mut self, addr: u16, bytes: &[u8]) {
        for (i, &b) in bytes.iter().enumerate() {
            self.0[usize::from(addr.wrapping_add(i as u16))] = b;
        }
    }
    #[allow(dead_code)] // not every test binary uses it
    pub fn word(&self, addr: u16) -> u16 {
        u16::from_be_bytes([self.0[usize::from(addr)], self.0[usize::from(addr) + 1]])
    }
}

impl Bus for Ram {
    fn read(&mut self, a: u16) -> u8 {
        self.0[usize::from(a)]
    }
    fn write(&mut self, a: u16, v: u8) {
        self.0[usize::from(a)] = v;
    }
}

/// CPU at `$1000` with `code` there, stacks in free memory.
#[allow(dead_code)] // not every test binary uses it
pub fn boot(code: &[u8]) -> (Cpu6809, Ram) {
    let mut ram = Ram::new();
    ram.put(0x1000, code);
    let cpu = cpu_with(|c| {
        (c.pc, c.s, c.u, c.x, c.y) = (0x1000, 0x8000, 0x7000, 0x4000, 0x5000);
    });
    (cpu, ram)
}
