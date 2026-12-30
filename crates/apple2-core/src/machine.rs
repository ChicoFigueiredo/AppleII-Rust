//! The [`Machine`]: CPU plus board, advanced cycle by cycle through `Bus::tick`.

use crate::autonomous::AppleBus;
use crate::card::{card_event_id, AltCpu, CardCtx, CardOp, OpcodeInfo};
use crate::game_port::GamePort;
use crate::hooks::{GameIoDevice, RomTap};
use crate::irq::{Interrupts, IrqSource};
use crate::keyboard::{Keyboard, NavKey};
use crate::language_card::LanguageCards;
use crate::memory::Memory;
use crate::observer::{AccessKind, AccessObserver};
use crate::scheduler::{EventId, Scheduler, SyncEvent};
use crate::slots::Slots;
use crate::speaker::Speaker;
use crate::video_mode::VideoMode;
use crate::video_scanner::VideoScanner;
use crate::Card;
use crate::Model;
use crate::{CardKind, MachineConfig};
use apple2_cpu::{Bus, Cpu, FLAG_I};

mod io;
mod state;

pub use state::{CpuState, MachineState, StateError};

/// What a synchronous event does when it expires. Later slices add device variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EventAction {
    /// Assert the IRQ line for `source` (level; cleared with `Interrupts::set_irq`).
    RaiseIrq(IrqSource),
    /// [`Card::on_event`]`(token)` of the card in `slot`; the handler's return value re-arms it.
    Card {
        slot: u8,
        token: u16,
    },
    Noop,
}

/// Everything except the CPU, so `cpu.step(&mut board)` borrows cleanly.
pub struct Board {
    pub memory: Memory,
    /// Language Card / Saturn 128K cards (spec item 10): [`Slots`] defers to it for those kinds.
    pub lc: LanguageCards,
    /// Every other card, plus the `$C800-$CFFF` expansion-ROM selection.
    pub slots: Slots,
    pub video: VideoMode,
    /// AN0-AN3 (Memory.cpp `g_Annunciator`).
    pub annunciators: [bool; 4],
    pub keyboard: Keyboard,
    pub speaker: Speaker,
    pub game: GamePort,
    model: Model,
    /// The main CPU is a 65C02 (model default or the `MachineConfig::cpu_cmos` override).
    cmos: bool,
    /// `IsAppleIIeOrAbove`: the //e family and the //c.
    is_e: bool,
    pub scheduler: Scheduler,
    pub interrupts: Interrupts,
    actions: Vec<(EventId, EventAction)>,
    cycles: u64,
    cycles_in_frame: u32,
    cycles_per_frame: u32,
    scanner: VideoScanner,
    /// Cycles ticked by the instruction in execution. AppleWin advances the video scanner after
    /// each opcode (cpu6502.h:385), so I/O during it sees the scanner at the opcode's start.
    opcode_ticks: u32,
    frames: u64,
    /// Cycles ticked since the scheduler was last updated (it advances per opcode, as in AppleWin).
    pending: u32,
    opcode_pc: u16,
    opcode: u8,
    /// Slot whose card's [`AltCpu`] runs instead of the 6502 (Z80 SoftCard).
    cpu_owner: Option<u8>,
    /// Slots with cards that want [`Card::io_snoop`].
    snoop_mask: u8,
    /// Slots with cards that run an autonomous CPU.
    autonomous_mask: u8,
    /// [`Board::apple_hz`].
    apple_hz: u32,
    rom_tap: Option<Box<dyn RomTap>>,
    game_io: Option<Box<dyn GameIoDevice>>,
    observer: Option<Box<dyn AccessObserver>>,
    /// `observer` or `rom_tap` is installed: the CPU bus takes the slow path. Kept in sync by the
    /// setters so plain RAM/ROM accesses test a single flag.
    hooked: bool,
}

impl Board {
    /// Opcode address and byte of the instruction in execution (for slice 3, AppleWin GH#700).
    pub fn current_opcode(&self) -> (u16, u8) {
        (self.opcode_pc, self.opcode)
    }

    /// The executing instruction as seen by cards ([`OpcodeInfo`]).
    pub fn opcode_info(&self) -> OpcodeInfo {
        let (pc, opcode) = (self.opcode_pc, self.opcode);
        let byte = |a: u16| self.memory.read(a).unwrap_or(0) as u16;
        let operand = byte(pc.wrapping_add(1)) | byte(pc.wrapping_add(2)) << 8;
        let indexed_base = match opcode {
            0x99 | 0x9D => operand,
            0x91 => {
                let zp = operand & 0xFF;
                byte(zp) | byte((zp + 1) & 0xFF) << 8
            }
            _ => 0,
        };
        let cmos = self.cmos;
        OpcodeInfo {
            pc,
            opcode,
            operand,
            indexed_base,
            cmos,
        }
    }

    /// Absolute cycle counter since power-on.
    pub(crate) fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Apple II CPU clock in Hz, rounded.
    pub(crate) fn apple_hz(&self) -> u32 {
        self.apple_hz
    }

    /// Gives every autonomous CPU the `n` cycles that just elapsed.
    fn run_autonomous(&mut self, n: u32) {
        // Their accesses are not part of the 6502's last instruction (RMW and false-read
        // detection look at it).
        let opcode = std::mem::replace(&mut self.opcode, 0);
        let mut mask = self.autonomous_mask;
        while mask != 0 {
            let slot = mask.trailing_zeros() as u8;
            mask &= mask - 1;
            if let Some(mut card) = self.slots.cards[usize::from(slot)].take() {
                card.run_autonomous(n, &mut AppleBus { board: self, slot });
                self.slots.cards[usize::from(slot)] = Some(card);
            }
        }
        self.opcode = opcode;
    }

    fn refresh_hooked(&mut self) {
        self.hooked = self.observer.is_some() || self.rom_tap.is_some();
    }

    /// Advances the scheduler by the cycles ticked since the last call (CPU.cpp
    /// `CheckSynchronousInterruptSources`). True if an IRQ-capable event expired exactly on the
    /// opcode's last cycle.
    fn update_events(&mut self) -> bool {
        let n = std::mem::take(&mut self.pending) as i32;
        // Hot path: every instruction lands here, almost always with nothing due. Then the update
        // only counts down the head, and the floating bus below is not needed.
        if !self.scheduler.head_due(n) {
            self.scheduler.count_down(n);
            return false;
        }
        let floating_bus = self.floating_bus();
        let (cif, cpf) = (self.cycles_in_frame, self.cycles_per_frame);
        let cmos = self.cmos;
        let Board {
            scheduler,
            interrupts,
            actions,
            slots,
            cycles,
            memory,
            opcode_pc,
            opcode,
            observer,
            ..
        } = self;
        let irq_on_last_cycle = scheduler.update(n, |id, _cycles| {
            // `NTSC_GetCyclesUntilVBlank(cycles)` adds the opcode's cycles to a scanner that is
            // still behind; the frame counter here has already advanced by them.
            let fc = cif;
            match actions.iter().find(|(i, _)| *i == id).map(|(_, a)| *a) {
                Some(EventAction::RaiseIrq(src)) => interrupts.set_irq(src, true),
                Some(EventAction::Card { slot, token }) => {
                    if let Some(card) = slots
                        .cards
                        .get_mut(slot as usize)
                        .and_then(Option::as_deref_mut)
                    {
                        let opcode = OpcodeInfo {
                            pc: *opcode_pc,
                            opcode: *opcode,
                            cmos,
                            ..Default::default()
                        };
                        let mut ctx = CardCtx {
                            slot,
                            cycles: *cycles,
                            access_cycle: *cycles,
                            floating_bus,
                            frame_cycle: fc,
                            cycles_per_frame: cpf,
                            opcode,
                            interrupts,
                            ops: &mut slots.ops,
                            memory,
                            observer,
                        };
                        return card.on_event(token, &mut ctx);
                    }
                }
                Some(EventAction::Noop) | None => {}
            }
            0
        });
        self.flush_card_ops();
        irq_on_last_cycle
    }

    /// Runs `f` on the card in `slot` (None if empty or a RAM card) and applies the scheduling
    /// requests it made. No allocation unless the card schedules something.
    pub(crate) fn card_call<R>(
        &mut self,
        slot: u8,
        f: impl FnOnce(&mut dyn Card, &mut CardCtx) -> R,
    ) -> Option<R> {
        let floating_bus = self.floating_bus();
        let (fc, cpf) = (self.cycles_in_frame, self.cycles_per_frame);
        let access_cycle = self.access_cycle();
        let wants_operands = self
            .slots
            .cards
            .get(slot as usize)?
            .as_deref()?
            .wants_opcode_info();
        let opcode = if wants_operands {
            self.opcode_info()
        } else {
            // Cheap form for cards that ignore the operand peek (Disk II, hard disk).
            OpcodeInfo {
                pc: self.opcode_pc,
                opcode: self.opcode,
                cmos: self.model.cpu_variant() == apple2_cpu::Variant::Cmos65C02,
                ..Default::default()
            }
        };
        let Board {
            slots,
            interrupts,
            cycles,
            memory,
            observer,
            ..
        } = self;
        let card = slots.cards.get_mut(slot as usize)?.as_deref_mut()?;
        let mut ctx = CardCtx {
            slot,
            cycles: *cycles,
            access_cycle,
            floating_bus,
            frame_cycle: fc,
            cycles_per_frame: cpf,
            opcode,
            interrupts,
            ops: &mut slots.ops,
            memory,
            observer,
        };
        let r = f(card, &mut ctx);
        self.flush_card_ops();
        Some(r)
    }

    /// Applies [`CardCtx::schedule`]/[`CardCtx::cancel`]: times are relative to the current cycle,
    /// i.e. including the cycles of the running opcode the scheduler has not seen yet.
    fn flush_card_ops(&mut self) {
        if self.slots.ops.is_empty() {
            return;
        }
        let ops = std::mem::take(&mut self.slots.ops);
        for op in &ops {
            match *op {
                CardOp::Schedule {
                    slot,
                    token,
                    cycles,
                    can_assert_irq,
                } => {
                    let id = card_event_id(slot, token);
                    self.scheduler.remove(id);
                    self.actions.retain(|(i, _)| *i != id);
                    self.actions.push((id, EventAction::Card { slot, token }));
                    let mut ev = SyncEvent::new(id, cycles + self.pending as i32);
                    ev.can_assert_irq = can_assert_irq;
                    self.scheduler.insert(ev);
                }
                CardOp::SetCanAssertIrq {
                    slot,
                    token,
                    can_assert_irq,
                } => {
                    self.scheduler
                        .set_can_assert_irq(card_event_id(slot, token), can_assert_irq);
                }
                CardOp::Cancel { slot, token } => {
                    let id = card_event_id(slot, token);
                    self.scheduler.remove(id);
                    self.actions.retain(|(i, _)| *i != id);
                }
                CardOp::SetCpuOwner { slot, active } => {
                    if active {
                        self.cpu_owner = Some(slot);
                    } else if self.cpu_owner == Some(slot) {
                        self.cpu_owner = None;
                    }
                }
            }
        }
        self.slots.ops = ops;
        self.slots.ops.clear();
    }

    /// Calls `f` on every card with a context (reset, per-run update).
    fn for_each_card(&mut self, mut f: impl FnMut(&mut dyn Card, &mut CardCtx)) {
        for slot in 0..8 {
            self.card_call(slot, &mut f);
        }
    }
}

impl Bus for Board {
    #[inline]
    fn read(&mut self, addr: u16) -> u8 {
        // Fast path: RAM/ROM outside $C000-$CFFF with no observer or ROM tap.
        if !self.hooked && !(0xC000..0xD000).contains(&addr) {
            return match self.memory.read(addr) {
                Some(v) => v,
                None => self.floating_bus(),
            };
        }
        let v = match addr >> 8 {
            0xC0 => self.io_read(addr),
            0xC1..=0xCF => self.cx_access(addr, None),
            _ => match self.f8_tap(addr, None).or_else(|| self.memory.read(addr)) {
                Some(v) => v,
                None => self.floating_bus(),
            },
        };
        if let Some(o) = self.observer.as_mut() {
            o.access(addr, v, AccessKind::Read);
        }
        v
    }

    #[inline]
    fn write(&mut self, addr: u16, value: u8) {
        if !self.hooked && !(0xC000..0xD000).contains(&addr) {
            self.memory.cpu_write(addr, value);
            return;
        }
        if let Some(o) = self.observer.as_mut() {
            o.access(addr, value, AccessKind::Write);
        }
        match addr >> 8 {
            0xC0 => self.io_write(addr, value),
            0xC1..=0xCF => {
                self.cx_access(addr, Some(value));
            }
            _ => {
                self.f8_tap(addr, Some(value));
                self.memory.cpu_write(addr, value)
            }
        }
    }

    fn tick(&mut self) {
        self.cycles = self.cycles.wrapping_add(1);
        self.pending += 1;
        self.opcode_ticks += 1;
        self.cycles_in_frame += 1;
        // `>=`, not `==`: a loaded state can carry a counter past the frame length (AUD-C-060).
        if self.cycles_in_frame >= self.cycles_per_frame {
            self.cycles_in_frame = 0;
            self.frames = self.frames.wrapping_add(1);
        }
    }

    fn opcode_fetched(&mut self, pc: u16, opcode: u8) {
        self.opcode_pc = pc;
        self.opcode = opcode;
    }
}

pub struct Machine {
    config: MachineConfig,
    cpu: Cpu,
    board: Board,
    nmi_line: bool,
    /// CPU.cpp g_irqOnLastOpcodeCycle / g_irqDefer1Opcode.
    irq_on_last_opcode_cycle: bool,
    irq_defer_1_opcode: bool,
    /// Instructions (or interrupt entries) executed by this value. Not machine state: it is not
    /// saved and only counts up (the rewind Timeline reads it).
    steps: u64,
}

impl Machine {
    /// Builds a powered-on machine. Panics on an invalid configuration; use [`Machine::try_new`]
    /// for user-supplied ones (the built-in [`MachineConfig::for_model`] defaults are always valid).
    pub fn new(config: MachineConfig) -> Self {
        Self::try_new(config).expect("invalid MachineConfig")
    }

    /// [`Machine::new`] after [`MachineConfig::validate`].
    pub fn try_new(config: MachineConfig) -> Result<Self, crate::ConfigError> {
        config.validate()?;
        let rom = Self::rom_image(&config);
        let is_e = !config.model.is_apple2();
        let mut memory = Memory::new(
            config.model,
            &rom,
            config.aux_card,
            config.slots[0].is_some(),
            config.ram_init,
        );
        let mut lc = LanguageCards::new(is_e, &config.slots, &config.saturn_banks);
        lc.attach(&mut memory);
        // Kinds backed by `LanguageCards`; a new `CardKind` forces a decision here.
        for kind in config.slots.iter().flatten() {
            match kind {
                CardKind::LanguageCard16K | CardKind::Saturn128K => {}
            }
        }
        let board = Board {
            memory,
            lc,
            slots: Slots::default(),
            video: VideoMode::default(),
            annunciators: [false; 4],
            keyboard: Keyboard::default(),
            speaker: Speaker::default(),
            game: GamePort::default(),
            model: config.model,
            cmos: config.is_cmos(),
            is_e,
            scheduler: Scheduler::new(),
            interrupts: Interrupts::default(),
            actions: Vec::new(),
            cycles: 0,
            cycles_in_frame: 0,
            cycles_per_frame: config.video_standard.cycles_per_frame(),
            scanner: VideoScanner::new(config.video_standard, config.model.value() & 0xFFFE == 0),
            opcode_ticks: 0,
            frames: 0,
            pending: 0,
            opcode_pc: 0,
            opcode: 0,
            cpu_owner: None,
            snoop_mask: 0,
            autonomous_mask: 0,
            apple_hz: config.video_standard.cpu_clock_hz().round() as u32,
            rom_tap: None,
            game_io: None,
            observer: None,
            hooked: false,
        };
        let mut m = Machine {
            cpu: Cpu::new(if config.is_cmos() {
                apple2_cpu::Variant::Cmos65C02
            } else {
                apple2_cpu::Variant::Nmos6502
            }),
            config,
            board,
            nmi_line: false,
            irq_on_last_opcode_cycle: false,
            irq_defer_1_opcode: false,
            steps: 0,
        };
        m.reset();
        Ok(m)
    }

    /// System ROM with the F8 overrides of `MemInitializeCustomF8ROM` (Memory.cpp:2120-2171), applied
    /// after a custom ROM: an original ][ with a 16K Language Card gets the ][+ F8 (autostart)
    /// ROM, and "Freeze's F8" replaces F8 on the ][ family.
    fn rom_image(config: &MachineConfig) -> Vec<u8> {
        const F8_SIZE: usize = 0x800;
        const ROM_SIZE: usize = 0x3000;
        let mut rom = match (&config.custom_rom, config.model.system_rom()) {
            (Some(r), _) => r.clone(),
            (None, Some(r)) => r.to_vec(),
            (None, None) => Vec::new(),
        };
        if rom.len() >= ROM_SIZE {
            let f8 = ROM_SIZE - F8_SIZE..ROM_SIZE;
            if config.model == Model::Apple2 && config.slots[0] == Some(CardKind::LanguageCard16K) {
                rom[f8.clone()].copy_from_slice(&apple2_roms::APPLE2_PLUS[f8.clone()]);
            }
            if let Some(f8r) = &config.custom_f8_rom {
                rom[f8.clone()].copy_from_slice(f8r);
            }
            if config.use_freeze_f8 && config.model.is_apple2() {
                rom[f8].copy_from_slice(apple2_roms::FREEZES_NON_AUTOSTART_F8_ROM);
            }
        }
        rom
    }

    pub fn config(&self) -> &MachineConfig {
        &self.config
    }

    pub fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    pub fn cpu_mut(&mut self) -> &mut Cpu {
        &mut self.cpu
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    /// Installs (or removes, with `None`) the bus-access observer; returns the previous one.
    pub fn set_access_observer(
        &mut self,
        o: Option<Box<dyn AccessObserver>>,
    ) -> Option<Box<dyn AccessObserver>> {
        let old = std::mem::replace(&mut self.board.observer, o);
        self.board.refresh_hooked();
        old
    }

    /// Absolute cycle counter since power-on.
    pub fn cycles(&self) -> u64 {
        self.board.cycles
    }

    pub fn cycles_in_frame(&self) -> u32 {
        self.board.cycles_in_frame
    }

    /// `(vertical line, horizontal cycle)` of the video scanner between instructions
    /// (`NTSC_GetVideoVertHorzForDebugger`).
    pub fn video_position(&self) -> (u32, u32) {
        self.board.scanner.position(self.board.cycles_in_frame)
    }

    /// Scan lines per frame of the current video standard (262 NTSC, 312 PAL).
    pub fn video_lines(&self) -> u32 {
        self.board.cycles_per_frame / 65
    }

    /// Completed frames since power-on.
    pub fn frames(&self) -> u64 {
        self.board.frames
    }

    /// Current `MF_*` paging flags (see [`crate::memory::mf`]).
    pub fn memmode(&self) -> u32 {
        self.board.memory.memmode()
    }

    /// Reads as the CPU would under the current paging, without touching soft switches
    /// ($C000-$C0FF reads the floating bus) or the cycle count (test/debug helper).
    pub fn peek(&self, addr: u16) -> u8 {
        self.board
            .memory
            .read(addr)
            .unwrap_or_else(|| self.board.floating_bus())
    }

    /// Writes as the CPU would under the current paging (ROM and I/O ignore it).
    pub fn poke(&mut self, addr: u16, value: u8) {
        if !(0xC000..0xD000).contains(&addr) {
            self.board.memory.write(addr, value);
        }
    }

    /// Main RAM, ignoring paging.
    pub fn peek_main(&self, addr: u16) -> u8 {
        self.board.memory.peek_main(addr)
    }

    pub fn poke_main(&mut self, addr: u16, value: u8) {
        self.board.memory.poke_main(addr, value);
    }

    /// Language Card RAM bank 1 at `$D000-$DFFF` whatever the paging (frontend status only).
    pub fn peek_lc_bank1(&self, addr: u16) -> u8 {
        self.board.memory.peek_lc_bank1(addr)
    }

    /// Aux RAM of the current RamWorks bank, ignoring paging.
    pub fn peek_aux(&self, addr: u16) -> u8 {
        self.board.memory.peek_aux(addr)
    }

    pub fn poke_aux(&mut self, addr: u16, value: u8) {
        self.board.memory.poke_aux(addr, value);
    }

    /// Schedules `action` to run `cycles` from now.
    pub fn schedule(&mut self, id: EventId, cycles: i32, action: EventAction) {
        self.board.actions.retain(|(i, _)| *i != id);
        self.board.actions.push((id, action));
        self.board.scheduler.insert(SyncEvent::new(id, cycles));
    }

    /// Inserts a card in an empty slot 0-7 not used by a Language Card/Saturn; false if refused.
    /// The card gets a power-on [`Card::reset`].
    pub fn insert_card(&mut self, slot: u8, card: Box<dyn Card>) -> bool {
        if self.board.lc.has_slot(slot) || !self.board.slots.insert(slot, card) {
            return false;
        }
        self.board.card_call(slot, |c, ctx| c.reset(true, ctx));
        if self
            .board
            .slots
            .card(slot)
            .is_some_and(|c| c.wants_io_snoop())
        {
            self.board.snoop_mask |= 1 << slot;
        }
        if self
            .board
            .slots
            .card(slot)
            .is_some_and(|c| c.has_autonomous_cpu())
        {
            self.board.autonomous_mask |= 1 << slot;
        }
        true
    }

    /// Runs `f` on the card in `slot` with a [`CardCtx`] (IRQ lines, scheduling), applying what it
    /// requests. This is how a frontend feeds host input to a card: downcast through
    /// [`Card::as_any_mut`]. None if the slot has no boxed card.
    pub fn with_card<R>(
        &mut self,
        slot: u8,
        f: impl FnOnce(&mut dyn Card, &mut CardCtx) -> R,
    ) -> Option<R> {
        self.board.card_call(slot, f)
    }

    /// Installs (or removes) the device under the system ROM (No-Slot Clock).
    pub fn set_rom_tap(&mut self, tap: Option<Box<dyn RomTap>>) {
        self.board.rom_tap = tap;
        self.board.refresh_hooked();
    }

    pub fn rom_tap_mut(&mut self) -> Option<&mut (dyn RomTap + 'static)> {
        self.board.rom_tap.as_deref_mut()
    }

    /// Installs (or removes) the game I/O connector device (copy-protection dongle).
    pub fn set_game_io(&mut self, dev: Option<Box<dyn GameIoDevice>>) {
        self.board.game_io = dev;
    }

    pub fn game_io(&self) -> Option<&(dyn GameIoDevice + 'static)> {
        self.board.game_io.as_deref()
    }

    pub fn game_io_mut(&mut self) -> Option<&mut (dyn GameIoDevice + 'static)> {
        self.board.game_io.as_deref_mut()
    }

    /// Slot whose card currently owns the CPU instead of the 6502.
    pub fn cpu_owner(&self) -> Option<u8> {
        self.board.cpu_owner
    }

    /// The card in `slot` as its concrete type `T` (it must implement [`Card::as_any_mut`]), for
    /// frontends that insert/eject media or read device status. `None` if the slot is empty or
    /// holds another kind of card.
    pub fn card_mut<T: Card + 'static>(&mut self, slot: u8) -> Option<&mut T> {
        self.board
            .slots
            .cards
            .get_mut(slot as usize)?
            .as_deref_mut()?
            .as_any_mut()?
            .downcast_mut::<T>()
    }

    pub fn card<T: Card + 'static>(&self, slot: u8) -> Option<&T> {
        self.board
            .slots
            .cards
            .get(slot as usize)?
            .as_deref()?
            .as_any()?
            .downcast_ref::<T>()
    }

    // ---- Input and sound (slice 6). Host-key translation is the frontend's job; see
    // [`crate::keyboard`]. ----

    /// Types a character as AppleWin's `WM_CHAR` path sees it (ANSI/Latin-1). Applies the model's
    /// case and remap rules; false if the model has no such key.
    pub fn key_press(&mut self, key: u8) -> bool {
        self.board.keyboard.press(self.config.model, key)
    }

    /// Cursor/edit keys; false if the model lacks the key.
    pub fn key_press_nav(&mut self, key: NavKey) -> bool {
        self.board.keyboard.press_nav(self.config.model, key)
    }

    /// Queues `text` for pasting, one character per strobe clear; false if one is pending. Once
    /// an alternate CPU has run, each character also waits for the program to ask for it.
    pub fn paste(&mut self, text: &str) -> bool {
        self.board.keyboard.paste(text)
    }

    /// Whether any Apple key is held (AKD, $C010 bit 7 on the //e).
    pub fn set_any_key_down(&mut self, down: bool) {
        self.board.keyboard.set_any_key_down(down);
    }

    /// Caps lock (Latin/Cyrillic lock on the Pravets). Has no effect on the ][/][+ itself.
    pub fn set_caps_lock(&mut self, on: bool) {
        self.board.keyboard.set_caps_lock(on);
    }

    /// TK3000 //e |Mode| key (accented-character mode).
    pub fn set_tk3000_mode(&mut self, on: bool) {
        self.board.keyboard.set_tk3000_mode(on);
    }

    pub fn set_open_apple(&mut self, down: bool) {
        self.board.game.open_apple = down;
    }

    pub fn set_closed_apple(&mut self, down: bool) {
        self.board.game.closed_apple = down;
    }

    /// Pushbutton `n` (0-2).
    pub fn set_button(&mut self, n: usize, down: bool) {
        self.board.game.buttons[n] = down;
    }

    /// Paddle `n` (0-3) position, 0-255; read when a $C07x strobe starts its timer.
    pub fn set_paddle(&mut self, n: u8, pos: u8) {
        self.board.game.paddles[usize::from(n)] = pos;
    }

    /// Whether joystick `n` (0 or 1) is plugged in; the default is joystick 0 only. Without
    /// joystick 0 the ][ family reads PB0/PB1 pressed and paddles 0-1 never time out; without
    /// joystick 1 PB2 reads pressed and paddles 2-3 never time out.
    pub fn set_joystick_attached(&mut self, n: usize, attached: bool) {
        self.board.game.attached[n] = attached;
    }

    /// Removes the speaker toggles recorded so far (absolute cycles, oldest first). If the
    /// frontend never drains, only the newest [`crate::speaker::CAPACITY`] are kept.
    /// AppleWin `Spkr_IsActive`: the speaker toggled within the last 0.2 s of Apple time. Does
    /// not touch the saved state.
    pub fn speaker_is_active(&self) -> bool {
        self.board.speaker.is_active(
            self.board.cycles,
            self.config().video_standard.cpu_clock_hz(),
        )
    }

    pub fn drain_speaker_toggles(&mut self) -> impl Iterator<Item = u64> + '_ {
        self.board.speaker.drain()
    }

    /// Toggles discarded because the log was full.
    pub fn speaker_toggles_dropped(&self) -> u64 {
        self.board.speaker.dropped()
    }

    /// CPU reset (the Reset key): pending events and cycle counters are kept.
    pub fn reset(&mut self) {
        self.reset_cpu_and_board(false);
    }

    fn reset_cpu_and_board(&mut self, power_cycle: bool) {
        // Utilities.cpp CtrlReset(): the //e resets paging and the video mode; the annunciators
        // are reset on the //e and Base64A only (the Base64A ROM page is reset by the memory).
        let b = &mut self.board;
        b.memory.reset();
        b.lc.reset(b.is_e);
        if b.is_e {
            b.video = VideoMode::default();
        }
        if b.is_e || b.model == Model::Base64A {
            b.annunciators = [false; 4];
        }
        b.keyboard.reset();
        b.for_each_card(|c, ctx| c.reset(power_cycle, ctx));
        self.cpu.reset(&mut self.board);
        self.irq_on_last_opcode_cycle = false;
        self.irq_defer_1_opcode = false;
        self.board.opcode_ticks = 0;
    }

    /// Power off and on: RAM cleared, counters, events and interrupt lines reset.
    pub fn power_cycle(&mut self) {
        let b = &mut self.board;
        b.memory.power_cycle();
        b.lc.power_cycle(b.is_e, &mut b.memory);
        b.slots.power_cycle();
        b.cpu_owner = None;
        if let Some(t) = b.rom_tap.as_mut() {
            t.reset();
        }
        b.video = VideoMode::default();
        b.annunciators = [false; 4];
        b.speaker.reset();
        b.game.reset();
        b.scheduler.reset();
        b.actions.clear();
        b.interrupts.clear();
        b.cycles = 0;
        b.cycles_in_frame = 0;
        b.frames = 0;
        b.pending = 0;
        b.opcode_ticks = 0;
        self.cpu.cycles = 0;
        // CpuInitialize(): A = X = Y = $FF, S = $1FF; the reset below leaves S at $FC.
        (self.cpu.a, self.cpu.x, self.cpu.y, self.cpu.sp) = (0xFF, 0xFF, 0xFF, 0xFF);
        self.nmi_line = false;
        self.reset_cpu_and_board(true);
    }

    /// Whether the next [`Machine::step`] only enters an interrupt (NMI or IRQ) instead of
    /// fetching an opcode. Pure query that mirrors the decision in `step`; it costs nothing
    /// unless called. The conformance trace uses it: AppleWin's hook runs after the opcode
    /// fetch, so the oracle writes no row for an interrupt entry.
    pub fn next_step_is_interrupt_entry(&self) -> bool {
        if self.board.cpu_owner.is_some() || self.cpu.stopped {
            return false;
        }
        // The NMI line never reaches the CPU (see `step`); only a latent `nmi_pending` counts.
        if self.cpu.nmi_pending() {
            return true;
        }
        let irq = self.board.interrupts.irq_line();
        if !irq || self.cpu.p & FLAG_I != 0 {
            return false;
        }
        // An IRQ that appeared on the last cycle of the previous opcode waits one opcode.
        !(self.irq_on_last_opcode_cycle && !self.irq_defer_1_opcode)
    }

    /// Calls to [`Machine::step`] so far (both the 6502 and a card that owns the CPU).
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Tells every card that a replay of already executed instructions starts or ends
    /// ([`Card::set_replaying`]).
    pub fn set_replaying(&mut self, on: bool) {
        for c in self.board.slots.cards.iter_mut().flatten() {
            c.set_replaying(on);
        }
    }

    /// Executes one instruction (or interrupt entry); returns the cycles it took.
    pub fn step(&mut self) -> u32 {
        self.steps = self.steps.wrapping_add(1);
        if let Some(n) = self.step_alt_cpu() {
            return n;
        }
        self.board.opcode_ticks = 0;
        // AppleWin has no NMI: `NMI()` is dead code (`ENABLE_NMI_SUPPORT` is commented out,
        // CPU.cpp:400-441, "Not used - so don't enable") and no card calls `CpuNmiAssert`
        // (CPU.cpp:893; the only definition, nothing else in the tree references it). The
        // line is tracked for the state snapshot but never delivered to the CPU (AUD-C-054).
        self.nmi_line = self.board.interrupts.nmi_line();

        // CPU.cpp IRQ(): an IRQ that appeared on the previous opcode's last cycle waits one opcode.
        let mut irq = self.board.interrupts.irq_line();
        if irq && self.cpu.p & FLAG_I == 0 {
            if self.irq_on_last_opcode_cycle && !self.irq_defer_1_opcode {
                self.irq_defer_1_opcode = true;
                irq = false;
            } else {
                self.irq_defer_1_opcode = false;
            }
        }
        self.irq_on_last_opcode_cycle = false;
        self.cpu.irq = irq;

        let cycles = self.cpu.step(&mut self.board);
        // SetIrqOnLastOpcodeCycle only matters while interrupts are enabled.
        if self.board.update_events() && self.cpu.p & FLAG_I == 0 {
            self.irq_on_last_opcode_cycle = true;
        }
        self.board.opcode_ticks = 0; // the scanner catches up (CPU.cpp after CheckSynchronousInterruptSources)
        if self.board.autonomous_mask != 0 {
            self.board.run_autonomous(cycles);
        }
        cycles
    }

    /// One instruction of the card that owns the CPU, if any (IRQ/NMI are not delivered to it,
    /// as in AppleWin's Z80 support).
    fn step_alt_cpu(&mut self) -> Option<u32> {
        let slot = self.board.cpu_owner?;
        let mut cpu: Box<dyn AltCpu> = self.board.slots.cards[slot as usize]
            .as_deref_mut()?
            .take_alt_cpu()?;
        self.board.opcode_ticks = 0;
        self.board.keyboard.pace_paste();
        let n = cpu.step(&mut self.board);
        self.board.slots.cards[slot as usize]
            .as_deref_mut()?
            .restore_alt_cpu(cpu);
        for _ in 0..n {
            self.board.tick();
        }
        self.board.flush_card_ops();
        self.board.update_events();
        self.board.opcode_ticks = 0;
        if self.board.autonomous_mask != 0 {
            self.board.run_autonomous(n);
        }
        Some(n)
    }

    /// End of an execution batch: tells every card how many cycles ran since the last call
    /// (AppleWin `GetCardMgr().Update(executedCycles)`). `run_cycles`/`run_frame` call it by
    /// themselves; a caller that drives [`Machine::step`] directly (a tracer) calls it per batch.
    pub fn update_cards(&mut self, cycles: u64) {
        self.board.for_each_card(|c, ctx| c.update(cycles, ctx));
    }

    /// Runs whole instructions until at least `n` cycles passed; returns the cycles executed.
    pub fn run_cycles(&mut self, n: u64) -> u64 {
        let mut done = 0;
        while done < n {
            done += self.step() as u64;
        }
        self.update_cards(done);
        done
    }

    /// Runs until the next frame boundary; returns the cycles executed.
    pub fn run_frame(&mut self) -> u64 {
        let target = self.board.frames + 1;
        let mut done = 0;
        while self.board.frames < target {
            done += self.step() as u64;
        }
        self.board.for_each_card(|c, ctx| c.update(done, ctx));
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Model, VideoStandard};

    const SRC: IrqSource = IrqSource::Mouse;

    /// Machine with a 12K custom ROM whose vectors are RESET=$0300, IRQ=$0400, NMI=$0500.
    fn machine(model: Model, std: VideoStandard) -> Machine {
        let mut rom = vec![0xEAu8; 0x3000];
        for (vec, target) in [(0xFFFAu16, 0x0500u16), (0xFFFC, 0x0300), (0xFFFE, 0x0400)] {
            let o = vec as usize - 0xD000;
            rom[o] = target as u8;
            rom[o + 1] = (target >> 8) as u8;
        }
        let mut cfg = MachineConfig::for_model(model);
        cfg.video_standard = std;
        cfg.custom_rom = Some(rom);
        let mut m = Machine::new(cfg);
        // $0300: CLI, then NOPs (RAM is zeroed = BRK, so fill).
        m.poke(0x300, 0x58);
        for a in 0x301..0x320 {
            m.poke(a, 0xEA);
        }
        m.poke(0x400, 0xE6); // handler: INC $10 ; JMP $0402
        m.poke(0x401, 0x10);
        m.poke(0x402, 0x4C);
        m.poke(0x403, 0x02);
        m.poke(0x404, 0x04);
        m.poke(0x500, 0xE6); // NMI handler: INC $11 ; JMP $0502
        m.poke(0x501, 0x11);
        m.poke(0x502, 0x4C);
        m.poke(0x503, 0x02);
        m.poke(0x504, 0x05);
        m
    }

    #[test]
    fn reset_loads_vector_and_uses_model_cpu() {
        let m = machine(Model::Apple2Plus, VideoStandard::Ntsc);
        assert_eq!(m.cpu().pc, 0x0300);
        assert_eq!(m.cpu().variant, apple2_cpu::Variant::Nmos6502);
        let m = machine(Model::Apple2eEnhanced, VideoStandard::Ntsc);
        assert_eq!(m.cpu().variant, apple2_cpu::Variant::Cmos65C02);
    }

    #[test]
    fn real_rom_reset_vector_is_in_rom() {
        for model in [
            Model::Apple2,
            Model::Apple2Plus,
            Model::Apple2e,
            Model::Apple2eEnhanced,
            Model::Base64A,
            Model::Pravets8A,
        ] {
            let m = Machine::new(MachineConfig::for_model(model));
            assert!(m.cpu().pc >= 0xC000, "{model:?} pc={:#x}", m.cpu().pc);
        }
    }

    #[test]
    fn cycle_counter_follows_executed_cycles() {
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        assert_eq!(m.cycles(), 0);
        let done = m.run_cycles(100);
        assert!((100..107).contains(&done));
        assert_eq!(m.cycles(), done);
        assert_eq!(m.cycles_in_frame() as u64, done);
    }

    #[test]
    fn run_frame_stops_on_frame_boundary_ntsc_and_pal() {
        for (std, len) in [(VideoStandard::Ntsc, 17030u64), (VideoStandard::Pal, 20280)] {
            let mut m = machine(Model::Apple2, std);
            let done = m.run_frame();
            assert!(done >= len && done < len + 7, "{done}");
            assert_eq!(m.frames(), 1);
            assert!(m.cycles_in_frame() < 7);
        }
    }

    #[test]
    fn power_cycle_clears_counters_and_ram() {
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        m.run_frame();
        m.poke(0x10, 7);
        m.power_cycle();
        assert_eq!((m.cycles(), m.frames(), m.peek(0x10)), (0, 0, 0));
    }

    #[test]
    fn reset_keeps_cycle_counter() {
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        m.run_cycles(50);
        let c = m.cycles();
        m.reset();
        assert_eq!((m.cycles(), m.cpu().pc), (c, 0x300));
    }

    #[test]
    fn opcode_is_visible_to_the_board() {
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        m.step();
        assert_eq!(m.board().current_opcode(), (0x300, 0x58));
    }

    #[test]
    fn scheduled_irq_is_taken_after_event_expires() {
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        m.schedule(EventId(1), 3, EventAction::RaiseIrq(SRC));
        m.step(); // CLI
        m.step(); // NOP: event expires mid-opcode (rem -1)
        m.step(); // IRQ taken
        assert_eq!(m.cpu().pc, 0x400);
    }

    #[test]
    fn irq_from_event_on_last_cycle_of_opcode_is_deferred_one_opcode() {
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        m.schedule(EventId(1), 4, EventAction::RaiseIrq(SRC));
        m.step(); // CLI (2 cycles)
        m.step(); // NOP (event expires exactly on its last cycle)
        m.step(); // deferred: runs a NOP
        assert_eq!(m.cpu().pc, 0x303);
        m.step(); // now taken
        assert_eq!(m.cpu().pc, 0x400);
    }

    #[test]
    fn irq_masked_by_i_flag_is_not_taken_until_cli() {
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        m.board_mut().interrupts.set_irq(SRC, true);
        m.poke(0x300, 0xEA);
        m.poke(0x301, 0x58);
        m.step();
        m.step(); // CLI
        assert_eq!(m.cpu().pc, 0x302);
        m.step();
        assert_eq!(m.cpu().pc, 0x400);
    }

    /// Card that records the opcode context of its writes and schedules gated events.
    #[derive(Default)]
    struct Spy {
        seen: std::rc::Rc<std::cell::RefCell<Vec<crate::card::OpcodeInfo>>>,
    }

    impl Card for Spy {
        fn name(&self) -> &'static str {
            "spy"
        }
        fn slot_rom_write(&mut self, _o: u8, _v: u8, ctx: &mut CardCtx) {
            self.seen.borrow_mut().push(ctx.opcode);
        }
        fn io_write(&mut self, lo: u8, _v: u8, ctx: &mut CardCtx) {
            match lo {
                0 => ctx.schedule_gated(1, 40, false),
                1 => ctx.schedule(1, 40),
                _ => ctx.set_can_assert_irq(1, false),
            }
        }
    }

    fn run_code(m: &mut Machine, code: &[u8], steps: usize) {
        for (i, b) in code.iter().enumerate() {
            m.poke(0x300 + i as u16, *b);
        }
        for _ in 0..steps {
            m.step();
        }
    }

    #[test]
    fn card_ctx_exposes_opcode_operand_and_indexed_base() {
        let mut m = machine(Model::Apple2Plus, VideoStandard::Ntsc);
        let spy = Spy::default();
        let seen = spy.seen.clone();
        m.insert_card(4, Box::new(spy));
        m.poke(0x06, 0xF8);
        m.poke(0x07, 0xC3);
        // LDX #$10 ; STA $C400,X ; LDY #8 ; STA ($06),Y
        run_code(
            &mut m,
            &[0xA2, 0x10, 0x9D, 0x00, 0xC4, 0xA0, 0x08, 0x91, 0x06],
            4,
        );
        let v = seen.borrow().clone();
        assert_eq!(v.len(), 2);
        assert_eq!(
            (v[0].pc, v[0].opcode, v[0].operand, v[0].indexed_base),
            (0x302, 0x9D, 0xC400, 0xC400)
        );
        assert!(!v[0].cmos);
        assert_eq!(
            (v[1].pc, v[1].opcode, v[1].indexed_base),
            (0x307, 0x91, 0xC3F8)
        );
    }

    #[test]
    fn card_events_can_be_gated_from_asserting_irq() {
        let mut m = machine(Model::Apple2Plus, VideoStandard::Ntsc);
        m.insert_card(4, Box::new(Spy::default()));
        let flag = |m: &Machine| m.board().scheduler.events()[0].can_assert_irq;
        // STA $C0C0 : gated schedule
        run_code(&mut m, &[0x8D, 0xC0, 0xC0], 1);
        assert!(!flag(&m));
        // plain schedule replaces it with an IRQ-capable event
        run_code(&mut m, &[0x8D, 0xC1, 0xC0], 0);
        m.cpu_mut().pc = 0x300;
        m.poke(0x301, 0xC1);
        m.step();
        assert!(flag(&m));
        // set_can_assert_irq changes the pending event in place
        m.cpu_mut().pc = 0x300;
        m.poke(0x301, 0xC2);
        m.step();
        assert!(!flag(&m));
        assert_eq!(m.board().scheduler.len(), 1);
    }

    #[test]
    fn nmi_line_never_reaches_the_cpu_as_in_applewin() {
        // AUD-C-054: AppleWin's NMI() is compiled out and nothing asserts it.
        let mut m = machine(Model::Apple2, VideoStandard::Ntsc);
        m.board_mut().interrupts.set_nmi(SRC, true);
        assert!(!m.next_step_is_interrupt_entry());
        m.run_cycles(100);
        assert_eq!(m.peek(0x11), 0, "the NMI handler never ran");
        assert_ne!(m.cpu().pc, 0x500);
        m.board_mut().interrupts.set_nmi(SRC, false);
        m.board_mut().interrupts.set_nmi(SRC, true); // a fresh edge changes nothing either
        m.run_cycles(100);
        assert_eq!(m.peek(0x11), 0);
    }

    #[test]
    fn lc_bank1_can_be_peeked_whatever_the_paging() {
        use crate::memory::mf;
        let mut m = machine(Model::Apple2eEnhanced, VideoStandard::Ntsc);
        // LC RAM readable and writable, bank 1
        let mode = (m.memmode() & !(mf::BANK2)) | mf::HIGHRAM | mf::WRITERAM;
        m.board_mut().memory.set_memmode(mode);
        m.poke(0xD356, 9);
        // back to ROM: the CPU no longer sees it, the frontend peek still does
        let mode = m.memmode() & !mf::HIGHRAM;
        m.board_mut().memory.set_memmode(mode);
        assert_ne!(m.peek(0xD356), 9);
        assert_eq!(m.peek_lc_bank1(0xD356), 9);
        assert_eq!(m.peek_lc_bank1(0x0356), 0, "outside $D000-$DFFF");
    }
}
