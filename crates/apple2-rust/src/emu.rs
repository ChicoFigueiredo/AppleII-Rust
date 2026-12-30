//! The emulation side of the shell (ADR 0003): [`Emulator`] is the synchronous, deterministic
//! unit (machine + mixer + video source + card hooks); [`spawn`] wraps it in a thread that paces
//! it against the audio ring or a timer and talks to the UI through [`Shared`] and [`Command`]s.

use crate::audio::AudioRing;
use crate::backend::{Backend, BackendFactory, DiskSink, DriveStatus, MouseSink, MouseStatus};
use crate::debug_view::render_grid;
use crate::joy::{HostPads, JoyOutput};
use crate::keymap::{DebugKey, KeyEvent};
use crate::lang;
use crate::pacing::{audio_frames_due, Speed, TimerPacer};
use crate::video::{Frame, FrameSource};
use apple2_audio::{volume_gain, AudioBus, Mixer};
use apple2_config::Settings;
use apple2_core::Machine;
use apple2_debugger::keys::{Key as DbgKey, KeyMods as DbgMods};
use apple2_debugger::timetravel::TimeRequest;
use apple2_debugger::{Debugger, RunMode};
use apple2_hostio::{CaptureReceiver, ParallelPrinterCard};
use apple2_printer::capture::CloseReason;
use apple2_rewind::{state_hash, Event, RewindConfig, RewindError, Timeline};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// AppleWin's volume scale: 0 = loudest, `VOLUME_MAX` = silent.
pub const VOLUME_MAX: u32 = 59;

/// Memory for the debugger's time travel history (checkpoints and input log).
const REWIND_RAM_MB: usize = 64;

/// UI -> emulation thread.
#[derive(Debug)]
pub enum Command {
    /// Startup warning from the frontend; appended to the ones the emulator already raised.
    Notice(String),
    Key(KeyEvent),
    /// Joystick `index` (0 or 1) state.
    Joy {
        index: usize,
        out: JoyOutput,
    },
    JoyAttached {
        index: usize,
        attached: bool,
    },
    /// Host controls of the SNES MAX and 4Play cards (every such card in any slot gets them).
    HostPads(HostPads),
    /// "SHIFT key mod": PB2 level with no joystick 1 (`None`: floats high).
    JoyPb2Shift(Option<bool>),
    Paste(String),
    /// Ctrl+Print Screen: publish the text screen for the clipboard ([`EmuStatus::copied_text`]).
    CopyScreenText,
    Reset,
    PowerCycle,
    SetPaused(bool),
    TogglePause,
    SetSpeed(Speed),
    ToggleFullSpeed,
    /// One instruction (works while paused: the debugger's step).
    Step,
    SaveState(PathBuf),
    LoadState(PathBuf),
    /// The user picked another state file (F11/F12 dialog): used for "Save State On Exit".
    SetStatePath(PathBuf),
    /// Rebuilds the machine (power cycle) with new settings.
    ApplySettings(Box<Settings>),
    /// New settings that need no machine rebuild (video, speed, input...): swaps the settings and
    /// the renderer, keeps the machine running.
    UpdateSettings(Box<Settings>),
    SetWriteProtect {
        drive: usize,
        on: bool,
    },
    SetVolume(u32),
    InsertDisk {
        drive: usize,
        path: PathBuf,
        /// "Open as Read Only": mounts write-protected whatever the file's attributes.
        read_only: bool,
    },
    /// A disk file dropped on the window: inserted in `drive`, then the machine reboots if
    /// `reboot` and the disk was accepted (WinFrame.cpp `WM_DROPFILES`).
    DropDisk {
        drive: usize,
        path: PathBuf,
        reboot: bool,
    },
    /// Hot-plugs (or, with `None`, unplugs) a hard disk image into unit `unit` of the controller
    /// in `slot`; the machine keeps running (AppleWin `HarddiskInterfaceCard::Insert`).
    SetHdd {
        slot: u8,
        unit: usize,
        image: Option<PathBuf>,
    },
    EjectDisk {
        drive: usize,
    },
    SwapDrives,
    VideoMode(i32),
    ToggleScanlines,
    RockerSwitch,
    MouseMove {
        dx: i32,
        dy: i32,
    },
    MouseButton {
        button: u8,
        down: bool,
    },
    ToggleDebugger,
    /// Console input while the debugger is on screen.
    Debug(DebugKey),
    Shutdown,
}

/// Emulation thread -> UI, refreshed once per published frame.
#[derive(Clone, Debug, Default)]
pub struct EmuStatus {
    pub paused: bool,
    pub full_speed: bool,
    pub speed_label: String,
    pub caps_lock: bool,
    pub cycles: u64,
    pub frames: u64,
    /// Measured emulated clock in MHz (about 1.02 at 1.0x).
    pub mhz: f32,
    pub drives: [DriveStatus; 2],
    /// Sector each drive was last seen working on (`None`: "S??").
    pub sectors: [Option<u8>; 2],
    pub model: String,
    pub video: String,
    pub underruns: u64,
    /// Stopped at the debugger's prompt: it has the screen, the keyboard and the mouse.
    pub debugger_active: bool,
    /// Running under the debugger (breakpoints or a trace file): the Apple has them.
    pub stepping: bool,
    pub debugger_available: bool,
    pub mouse_available: bool,
    /// Mouse card state, `None` without one.
    pub mouse: Option<MouseStatus>,
    /// Last user-visible message and a counter that changes whenever it does.
    pub message: String,
    pub message_seq: u64,
    /// Outcome of the last save / load state, with the bare file name, for the on-screen notice.
    pub notice: String,
    pub notice_error: bool,
    pub notice_seq: u64,
    /// Text screen from the last [`Command::CopyScreenText`] and a counter that changes with it.
    pub copied_text: String,
    pub copied_seq: u64,
}

/// State shared with the UI thread.
#[derive(Default)]
pub struct Shared {
    frame: Mutex<Frame>,
    frame_seq: AtomicU64,
    status: Mutex<EmuStatus>,
}

impl Default for Frame {
    fn default() -> Self {
        Frame::new(0, 0)
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Shared {
    pub fn frame_seq(&self) -> u64 {
        self.frame_seq.load(Ordering::Acquire)
    }

    /// Copies the latest frame into `out` (reusing its buffer).
    pub fn copy_frame(&self, out: &mut Frame) {
        let f = lock(&self.frame);
        out.width = f.width;
        out.height = f.height;
        out.rgba.clear();
        out.rgba.extend_from_slice(&f.rgba);
    }

    pub fn status(&self) -> EmuStatus {
        lock(&self.status).clone()
    }

    fn publish(&self, frame: &Frame, status: EmuStatus) {
        {
            let mut f = lock(&self.frame);
            f.width = frame.width;
            f.height = frame.height;
            f.rgba.clear();
            f.rgba.extend_from_slice(&frame.rgba);
        }
        *lock(&self.status) = status;
        self.frame_seq.fetch_add(1, Ordering::Release);
    }
}

/// Where F11/F12 keep the state unless the user picked a file (see [`crate::state_io`]).
pub fn default_state_path(settings: &Settings) -> PathBuf {
    crate::state_io::default_state_path(settings, &std::env::current_dir().unwrap_or_default())
}

/// Settings "Emulation Speed" (tenths, 40 = unbounded) to [`Speed`].
pub fn speed_from_settings(s: &Settings) -> Speed {
    if let Some(m) = s.machine.clock_multiplier {
        return Speed::Multiplier(m.max(0.05));
    }
    match s.machine.speed {
        40.. => Speed::Max,
        n => Speed::Multiplier(f64::from(n.max(1)) / 10.0),
    }
}

/// `FsHost` that serves `-debugger-auto-run <file>` when the debugger asks for its
/// `DebuggerAutoRun.txt` (Debug.cpp:9435: only once per run, not on a restart).
struct AutoRunHost {
    fs: apple2_debugger::host::FsHost,
    script: Option<PathBuf>,
}

impl apple2_debugger::host::Host for AutoRunHost {
    fn read(&mut self, name: &str) -> std::io::Result<Vec<u8>> {
        match (&self.script, name) {
            (Some(p), "DebuggerAutoRun.txt") => {
                let r = std::fs::read(p);
                self.script = None;
                r
            }
            _ => self.fs.read(name),
        }
    }
    fn write(&mut self, name: &str, data: &[u8]) -> std::io::Result<()> {
        self.fs.write(name, data)
    }
    fn create(&mut self, name: &str) -> std::io::Result<Box<dyn std::io::Write>> {
        self.fs.create(name)
    }
    fn dir(&self) -> String {
        self.fs.dir()
    }
    fn set_dir(&mut self, dir: &str) -> bool {
        self.fs.set_dir(dir)
    }
}

fn new_debugger(m: &mut Machine, auto_run: Option<&Path>) -> Debugger {
    let mut d = Debugger::new();
    let fs = apple2_debugger::host::FsHost::new(std::env::current_dir().unwrap_or_default());
    d.set_host(Box::new(AutoRunHost {
        fs,
        script: auto_run.map(Path::to_path_buf),
    }));
    d.initialize(m);
    d.time_travel = true;
    d
}

/// Disk images mounted: a change restarts the time travel history.
fn mounted(m: &Machine) -> Vec<String> {
    use apple2_storage::disk2::Disk2Card;
    (0..8u8)
        .filter_map(|s| m.card::<Disk2Card>(s))
        .flat_map(|c| [c.pathname(0).to_string(), c.pathname(1).to_string()])
        .collect()
}

/// A Breakpoint Card that takes over the debugger's hits changes the machine behind the history.
fn intercepting(m: &Machine) -> bool {
    (0..8u8).any(|s| {
        m.card::<apple2_cards::BreakpointCard>(s)
            .is_some_and(apple2_cards::BreakpointCard::intercepting)
    })
}

/// Machine + everything driven synchronously. No threads, no clocks: tests and the headless
/// mode use it directly.
pub struct Emulator {
    pub settings: Settings,
    backend: Box<dyn Backend>,
    pub machine: Machine,
    bus: AudioBus,
    mixer: Mixer,
    video: Box<dyn FrameSource>,
    disks: Box<dyn DiskSink>,
    mouse: Box<dyn MouseSink>,
    debugger: Debugger,
    audio_rate: u32,
    frame: Frame,
    pub paused: bool,
    pub speed: Speed,
    pub full_speed: bool,
    caps: bool,
    message: String,
    message_seq: u64,
    notice: String,
    notice_error: bool,
    notice_seq: u64,
    copied_text: String,
    copied_seq: u64,
    mhz: f32,
    underruns: u64,
    rom_report: Vec<apple2_config::roms::RomInfo>,
    /// Last host controls given to the SNES MAX / 4Play cards (given again after a rebuild).
    host_pads: HostPads,
    /// Sector monitor: per drive, kept while the other drive is selected (`g_nSector`).
    sectors: [Option<u8>; 2],
    /// History for `REWIND`/`STEPBACK`/`REPLAY`: only while the debugger is in use.
    timeline: Option<Timeline>,
    /// State hash before host changes the history has no event for (mouse, pads...).
    unlogged: Option<u64>,
}

/// Writes the ROMs in use to the start-up log (stderr) and returns them.
/// Invalid user ROMs fell back to the embedded ones: those warnings are logged and returned too.
fn log_roms(settings: &Settings) -> (Vec<apple2_config::roms::RomInfo>, Vec<String>) {
    let r = settings.resolve_roms();
    for w in &r.warnings {
        eprintln!("warning: {w}");
    }
    for i in &r.report {
        eprintln!("rom: {i}");
    }
    (r.report, r.warnings)
}

impl Emulator {
    pub fn new(
        settings: Settings,
        mut backend: Box<dyn Backend>,
        audio_rate: u32,
    ) -> Result<Self, String> {
        // AppleWin leaves a duplicate single-instance card's slot empty and ignores invalid slot 0
        // cards; the factory does the same and we add a visible warning (AUD-P-019/020).
        let (slot_warnings, _) = crate::factory::check_slots(&settings);
        for w in &slot_warnings {
            eprintln!("warning: {w}");
        }
        let bus = AudioBus::new(audio_rate, settings.to_machine_config().video_standard);
        let mut machine = backend.build_machine(&settings, &bus)?;
        let mixer = Mixer::new(&bus);
        let video = backend.frame_source(&settings);
        let disks = backend.disks_for(&machine, &settings);
        let mouse = backend.mouse_for(&machine, &settings);
        let debugger = new_debugger(&mut machine, settings.debugger.auto_run_script.as_deref());
        let (rom_report, rom_warnings) = log_roms(&settings);
        let speed = speed_from_settings(&settings);
        let settings_caps = settings.keyboard.caps_lock; // `-capslock=off`
        machine.set_caps_lock(settings_caps);
        let mut emu = Emulator {
            settings,
            backend,
            machine,
            bus,
            mixer,
            video,
            disks,
            mouse,
            debugger,
            audio_rate,
            frame: Frame::new(0, 0),
            paused: false,
            speed: if speed == Speed::Max {
                Speed::NORMAL
            } else {
                speed
            },
            full_speed: speed == Speed::Max,
            caps: settings_caps,
            message: String::new(),
            message_seq: 0,
            notice: String::new(),
            notice_error: false,
            notice_seq: 0,
            copied_text: String::new(),
            copied_seq: 0,
            mhz: 0.0,
            underruns: 0,
            rom_report,
            host_pads: HostPads::default(),
            sectors: [None; 2],
            timeline: None,
            unlogged: None,
        };
        let mut startup_warnings = rom_warnings;
        startup_warnings.extend(slot_warnings);
        if !startup_warnings.is_empty() {
            emu.say(startup_warnings.join("; "));
        }
        Ok(emu)
    }

    /// The ROMs in use (embedded or file, size, SHA-256), for the conformance manifest.
    pub fn rom_report(&self) -> &[apple2_config::roms::RomInfo] {
        &self.rom_report
    }

    /// Gives the SNES MAX / 4Play cards (any slot) the host pads' state.
    fn push_host_pads(&mut self) {
        let hp = self.host_pads;
        for slot in 1..=7u8 {
            if let Some(c) = self.machine.card_mut::<apple2_cards::SnesMax>(slot) {
                c.set_controller(0, hp.snes[0]);
                c.set_controller(1, hp.snes[1]);
            }
            if let Some(c) = self.machine.card_mut::<apple2_cards::FourPlay>(slot) {
                for (port, st) in hp.sticks.iter().enumerate() {
                    c.set_stick(port, *st);
                }
            }
        }
    }

    /// Full speed requested by the user (Scroll Lock) or by a spinning drive.
    pub fn effective_full_speed(&self) -> bool {
        self.full_speed
            || (self.disks.wants_full_speed(&self.machine) && !self.sound_prevents_full_speed())
            || (self.debugger.is_stepping() && self.debugger.full_speed)
    }

    /// AppleWin.cpp:183: the spinning-drive speed-up needs `!Spkr_IsActive()` and
    /// `!MockingboardCardManager::IsActiveToPreventFullSpeed()` (any Mockingboard-family card in
    /// a slot). Scroll Lock and the debugger's full speed ignore the sound.
    fn sound_prevents_full_speed(&self) -> bool {
        let now = self.machine.cycles();
        self.machine.speaker_is_active()
            || (1..=7u8).any(|slot| {
                self.machine
                    .card::<apple2_audio::MockingboardCard>(slot)
                    .is_some_and(|c| c.is_active_to_prevent_full_speed(now))
            })
    }

    pub fn clock_hz(&self) -> f64 {
        self.machine.config().video_standard.cpu_clock_hz()
    }

    pub fn cycles_per_frame(&self) -> u64 {
        u64::from(self.machine.config().video_standard.cycles_per_frame())
    }

    /// Audio sample frames one machine frame produces (at 1.0x).
    pub fn audio_frames_per_machine_frame(&self) -> usize {
        (self.cycles_per_frame() as f64 / self.clock_hz() * f64::from(self.audio_rate)).round()
            as usize
    }

    /// Shows the host I/O errors the cards queued since the last frame (pcap, serial and printer
    /// files that did not open: AUD-P-023/030/033). The emulation carries on with the card
    /// disconnected, as AppleWin does; the message goes to the status line and to stderr.
    fn show_host_io_errors(&mut self) {
        for msg in apple2_hostio::diagnostics::drain() {
            eprintln!("warning: {msg}");
            self.say(msg);
        }
    }

    pub fn say(&mut self, msg: impl Into<String>) {
        self.message = msg.into();
        self.message_seq += 1;
    }

    pub fn set_measured(&mut self, mhz: f32, underruns: u64) {
        self.mhz = mhz;
        self.underruns = underruns;
    }

    /// Runs one video frame and returns the audio it produced (interleaved stereo).
    pub fn run_frame(&mut self) -> (u64, Vec<f32>) {
        self.show_host_io_errors();
        let cpf = self.cycles_per_frame();
        self.sync_timeline();
        let cycles = match self.debugger.mode {
            RunMode::Running => self.video.run_frame(&mut self.machine),
            RunMode::Stepping => {
                self.flush_unlogged();
                let cycles = self.recording(|e| e.debugger.run(&mut e.machine, cpf));
                // The debugger single-steps the machine, so no `Machine::run_frame` told the
                // cards how many cycles ran: do it here (AppleWin's `CardManager::Update`). The
                // frame sources do it themselves (`FrameSource::run_frame`).
                if self.debugger.mode == RunMode::Stepping && cycles > 0 {
                    self.input(Event::CardUpdate(cycles));
                }
                cycles
            }
            RunMode::Debug => 0,
        };
        let audio = self.mixer.produce_machine(&mut self.machine);
        let (drive, sector) = self.disks.guest_sector(&self.machine);
        self.sectors[drive.min(1)] = sector;
        (cycles, audio)
    }

    /// The time travel history, while the debugger is in use.
    pub fn timeline(&self) -> Option<&Timeline> {
        self.timeline.as_ref()
    }

    /// Records only while the debugger is in use, so running free costs nothing.
    fn sync_timeline(&mut self) {
        if self.debugger.mode == RunMode::Running {
            if self.timeline.take().is_some() {
                self.unlogged = None;
                // A rewind may have left old host controls in the machine.
                self.push_host_pads();
                self.machine.set_caps_lock(self.caps);
            }
        } else if self.timeline.is_none() {
            self.unlogged = None;
            let cfg = RewindConfig::default().with_ram_mb(REWIND_RAM_MB);
            self.timeline = Some(Timeline::new(&self.machine, cfg));
        }
    }

    /// Forgets the history and starts again from the current state.
    fn restart_history(&mut self) {
        self.timeline = None;
        self.unlogged = None;
        self.sync_timeline();
    }

    /// A host input: recorded while there is a history.
    fn input(&mut self, e: Event) {
        self.flush_unlogged();
        let r = match &mut self.timeline {
            Some(tl) => tl.input(&mut self.machine, e),
            None => e.apply(&mut self.machine),
        };
        if let Err(e) = r {
            self.say(e.to_string());
        }
    }

    /// A change of the machine that has no [`Event`]: the history cannot replay across it.
    fn unlogged_change(&mut self, f: impl FnOnce(&mut Self)) {
        if self.timeline.is_some() && self.unlogged.is_none() {
            self.unlogged = Some(state_hash(&self.machine));
        }
        f(self);
    }

    /// Called before anything that records or moves in time.
    fn flush_unlogged(&mut self) {
        if let (Some(before), Some(tl)) = (self.unlogged.take(), &mut self.timeline) {
            if state_hash(&self.machine) != before {
                tl.note_external_change(&self.machine);
            }
        }
    }

    /// Runs `f`, in which the debugger may execute instructions, and records them.
    fn recording<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let reason = self.debugger.stop_reason.take();
        let r = f(self);
        let hit = self.debugger.stop_reason.is_some();
        if !hit {
            self.debugger.stop_reason = reason;
        }
        if hit && intercepting(&self.machine) {
            self.restart_history();
        } else if let Some(tl) = &mut self.timeline {
            tl.advance(&self.machine);
        }
        r
    }

    /// Runs a debugger action (a key, the step button) and records what it did to the machine.
    /// `may_write`: it can change the machine without executing instructions.
    fn debugger_action(&mut self, may_write: bool, f: impl FnOnce(&mut Self)) {
        self.sync_timeline();
        self.flush_unlogged();
        let recording = self.timeline.is_some();
        let before = (recording && may_write).then(|| state_hash(&self.machine));
        let steps = self.machine.steps();
        let scripts = self.debugger.scripts_run;
        let disks = mounted(&self.machine);
        self.recording(f);
        if let Some(request) = self.debugger.time_request.take() {
            self.time_travel(request);
        } else if recording {
            let stepped = self.machine.steps() != steps;
            let changed = !stepped && before.is_some_and(|h| h != state_hash(&self.machine));
            // A script may mix writes and execution: that cannot be replayed.
            let mixed = self.debugger.scripts_run != scripts && (stepped || changed);
            if mixed || mounted(&self.machine) != disks {
                self.restart_history();
            } else if let Some(tl) = &mut self.timeline {
                if stepped {
                    // Every T or P is an exact point to come back to.
                    tl.checkpoint_now(&self.machine);
                } else if changed {
                    tl.note_external_change(&self.machine);
                }
            }
        }
        self.sync_timeline();
    }

    /// Serves `REWIND`, `STEPBACK` and `REPLAY`.
    fn time_travel(&mut self, request: TimeRequest) {
        let Some(tl) = &mut self.timeline else {
            return;
        };
        let r =
            apple2_rewind::commands::perform(tl, &mut self.debugger, &mut self.machine, request);
        match r {
            Ok(()) => {
                // Sound and picture of the other time are not to be heard or seen.
                self.machine.drain_speaker_toggles().for_each(drop);
                self.mixer.skip_to(self.machine.cycles());
                self.video.reset();
                self.video.redraw(&self.machine);
            }
            // The machine was left half restored.
            Err(RewindError::Restore(_) | RewindError::Disk(_)) => self.restart_history(),
            Err(RewindError::OutOfRange { .. } | RewindError::BeyondHead { .. }) => {}
        }
    }

    /// The debugger (read-only access for the frontend and tests).
    pub fn debugger(&self) -> &Debugger {
        &self.debugger
    }

    /// True while the debugger owns the machine (stopped at the prompt).
    pub fn debugger_halted(&self) -> bool {
        self.debugger.mode == RunMode::Debug
    }

    pub fn render(&mut self) -> &Frame {
        // AppleWin shows the Apple while stepping (`ContinueExecution`: VideoPresentScreen).
        if self.debugger.mode == RunMode::Debug && self.debugger.output_view.is_none() {
            let grid = self.debugger.render(&self.machine);
            render_grid(&grid, true, &mut self.frame);
        } else {
            if self.debugger.mode != RunMode::Running {
                self.video.redraw(&self.machine);
            }
            self.video.render(&self.machine, &mut self.frame);
        }
        &self.frame
    }

    /// `Video_RedrawAndTakeScreenShot`: repaints the whole screen from the machine's current
    /// state (no frames are run) and returns it. Used by `-screenshot-and-exit`.
    pub fn redraw_now(&mut self) -> &Frame {
        self.video.redraw(&self.machine);
        self.render()
    }

    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    pub fn status(&self) -> EmuStatus {
        EmuStatus {
            paused: self.paused,
            full_speed: self.full_speed,
            speed_label: if self.full_speed {
                "max".into()
            } else if let Speed::Multiplier(m) = self.speed {
                format!("{m:.1}x")
            } else {
                "max".into()
            },
            caps_lock: self.caps,
            cycles: self.machine.cycles(),
            frames: self.machine.frames(),
            mhz: self.mhz,
            drives: self.disks.status(&self.machine),
            sectors: self.sectors,
            model: format!("{:?}", self.settings.machine.model),
            video: self.video.description(),
            underruns: self.underruns,
            debugger_active: self.debugger.mode == RunMode::Debug,
            stepping: self.debugger.mode == RunMode::Stepping,
            debugger_available: true,
            mouse_available: self.mouse.available(),
            mouse: self.mouse.status(&self.machine),
            message: self.message.clone(),
            message_seq: self.message_seq,
            notice: self.notice.clone(),
            notice_error: self.notice_error,
            notice_seq: self.notice_seq,
            copied_text: self.copied_text.clone(),
            copied_seq: self.copied_seq,
        }
    }

    fn rebuild(&mut self, settings: Settings) {
        // The new machine reopens the image files: the old one must write its pending track first
        // (AUD-C-030; AppleWin's EjectDisk -> FlushCurrentTrack).
        self.disks.flush(&mut self.machine);
        // The new machine will not carry the old printer card: end its virtual job first.
        self.close_virtual_printer(CloseReason::CardRemoved);
        // The cards hold the bus they were built with, so build everything again with one bus.
        let bus = AudioBus::new(self.audio_rate, settings.to_machine_config().video_standard);
        match self.backend.build_machine(&settings, &bus) {
            Ok(m) => {
                self.machine = m;
                self.timeline = None;
                self.machine.set_caps_lock(self.caps);
                self.mixer = Mixer::new(&bus);
                self.bus = bus;
                self.video = self.backend.frame_source(&settings);
                self.disks = self.backend.disks_for(&self.machine, &settings);
                self.mouse = self.backend.mouse_for(&self.machine, &settings);
                self.debugger = new_debugger(&mut self.machine, None);
                let sp = speed_from_settings(&settings);
                self.full_speed = sp == Speed::Max;
                if let Speed::Multiplier(_) = sp {
                    self.speed = sp;
                }
                let (report, warnings) = log_roms(&settings);
                self.rom_report = report;
                self.settings = settings;
                self.push_host_pads();
                if warnings.is_empty() {
                    self.say(lang::current().settings_applied());
                } else {
                    self.say(warnings.join("; "));
                }
            }
            Err(e) => self.say(lang::current().cannot_apply(&e)),
        }
    }

    /// Ends the virtual printer's open job (if any) with `reason`, delivering its pending bytes.
    fn close_virtual_printer(&mut self, reason: CloseReason) {
        for slot in 0..8u8 {
            if let Some(c) = self.machine.card_mut::<ParallelPrinterCard>(slot) {
                c.close_virtual(reason);
            }
        }
    }

    pub fn save_state(&mut self, path: &Path) {
        self.unlogged_change(|e| e.disks.flush(&mut e.machine));
        let r = crate::state_io::save_machine(&self.machine).and_then(|saved| {
            if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            apple2_savestate::write_atomic(path, saved.text.as_bytes())
                .map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(saved.warnings)
        });
        match r {
            Ok(w) => self.report_state(true, path, &w),
            Err(e) => self.report_state_error(lang::current().save_state_failed(&e)),
        }
    }

    pub fn load_state(&mut self, path: &Path) {
        match self.try_load_state(path) {
            Ok(w) => self.report_state(false, path, &w),
            Err(e) => self.report_state_error(lang::current().load_state_failed(&e)),
        }
    }

    /// Status line with the full path, on-screen notice with the file name.
    fn report_state(&mut self, saved: bool, path: &Path, warnings: &[String]) {
        let t = lang::current();
        let text = |shown: &std::path::Display| match (saved, warnings.is_empty()) {
            (true, true) => t.state_saved(shown),
            (true, false) => t.state_saved_warnings(shown, &warnings.join("; ")),
            (false, true) => t.state_loaded(shown),
            (false, false) => t.state_loaded_warnings(shown, &warnings.join("; ")),
        };
        let name = Path::new(path.file_name().unwrap_or(path.as_os_str()));
        self.notify(text(&name.display()), false);
        self.say(text(&path.display()));
    }

    fn report_state_error(&mut self, msg: String) {
        self.notify(msg.clone(), true);
        self.say(msg);
    }

    fn notify(&mut self, msg: String, error: bool) {
        self.notice = msg;
        self.notice_error = error;
        self.notice_seq += 1;
    }

    /// Replaces the machine by the one in the state file at `path`. Returns the loader's warnings.
    fn try_load_state(&mut self, path: &Path) -> Result<Vec<String>, String> {
        crate::state_io::check_loadable(path)?;
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        crate::state_io::check_complete(path, &text)?;
        // The loaded machine reopens the images the old one may still have a dirty track for
        // (AUD-C-031; AppleWin flushes in LoadSnapshot through EjectDisk).
        self.disks.flush(&mut self.machine);
        // The cards the state builds hold their own audio bus; the mixer must read the same one.
        let bus = AudioBus::new(
            self.audio_rate,
            self.settings.to_machine_config().video_standard,
        );
        let dir = path
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .map(Path::to_path_buf);
        let loaded = crate::state_io::load_machine(&text, &self.settings, &bus, dir.as_deref())?;
        let mut machine = loaded.machine;
        let cfg = machine.config().clone();
        bus.set_clock(apple2_audio::SampleClock::new(
            self.audio_rate,
            cfg.video_standard,
        ));
        self.settings.machine.model = cfg.model;
        self.settings.machine.refresh_rate = match cfg.video_standard {
            apple2_core::VideoStandard::Pal => apple2_config::settings::RefreshRate::Hz50,
            apple2_core::VideoStandard::Ntsc => apple2_config::settings::RefreshRate::Hz60,
        };
        self.debugger = new_debugger(&mut machine, None);
        self.disks = self.backend.disks_for(&machine, &self.settings);
        self.mouse = self.backend.mouse_for(&machine, &self.settings);
        self.mixer = Mixer::new(&bus);
        self.bus = bus;
        // The virtual job belongs to the machine being replaced (ADR 0008).
        self.close_virtual_printer(CloseReason::StateLoaded);
        self.machine = machine;
        self.timeline = None;
        self.push_host_pads();
        self.video.reset();
        Ok(loaded.warnings)
    }

    /// `Snapshot_Startup`: with "Save State On Exit" the previous session's state comes back.
    pub fn startup_state(&mut self) {
        if self.settings.storage.save_state_on_exit {
            let p = default_state_path(&self.settings);
            if p.is_file() {
                self.load_state(&p);
            }
        }
    }

    /// `Snapshot_Shutdown`: with "Save State On Exit" the state is saved when quitting.
    pub fn shutdown_state(&mut self) {
        if self.settings.storage.save_state_on_exit {
            let p = default_state_path(&self.settings);
            self.save_state(&p);
        }
    }

    /// Applies a UI command. Returns false on [`Command::Shutdown`].
    pub fn apply(&mut self, cmd: Command) -> bool {
        // New media is not in the history: going back would write old tracks into it.
        let new_media = matches!(
            cmd,
            Command::InsertDisk { .. }
                | Command::DropDisk { .. }
                | Command::EjectDisk { .. }
                | Command::SwapDrives
                | Command::SetHdd { .. }
        );
        match cmd {
            Command::Key(k) => match k {
                KeyEvent::Ascii(c) => self.input(Event::Key(c)),
                KeyEvent::Nav(n) => self.input(Event::KeyNav(n)),
                KeyEvent::OpenApple(d) => self.input(Event::OpenApple(d)),
                KeyEvent::ClosedApple(d) => self.input(Event::ClosedApple(d)),
                KeyEvent::AnyKeyDown(d) => self.input(Event::AnyKeyDown(d)),
                KeyEvent::CapsLock(on) => {
                    self.caps = on;
                    self.input(Event::CapsLock(on));
                }
                KeyEvent::ScrollLock(on) => self.unlogged_change(|e| e.machine.set_tk3000_mode(on)),
                KeyEvent::Reset => self.soft_reset(),
                KeyEvent::Paste => {}
            },
            Command::Joy { index, out } => {
                let i = index.min(1);
                for (n, pos) in [(i * 2, out.x), (i * 2 + 1, out.y)] {
                    self.input(Event::Paddle { n: n as u8, pos });
                }
                let buttons = if i == 0 { 2 } else { 1 };
                for (b, down) in out.buttons.into_iter().take(buttons).enumerate() {
                    self.input(Event::Button { n: i * 2 + b, down });
                }
            }
            Command::JoyAttached { index, attached } => self.input(Event::JoystickAttached {
                n: index.min(1),
                attached,
            }),
            Command::HostPads(hp) => {
                self.host_pads = hp;
                self.unlogged_change(Self::push_host_pads);
            }
            Command::JoyPb2Shift(v) => {
                self.unlogged_change(|e| e.machine.board_mut().game.pb2_shift_mod = v)
            }
            Command::CopyScreenText => {
                // Util_GetTextScreen: 40 or 80 columns (aux + main) and page 2, one line per row
                self.copied_text =
                    apple2_video::screen_text::screen_text(&self.machine).join("\n") + "\n";
                self.copied_seq += 1;
                self.say(lang::current().screen_copied());
            }
            Command::Notice(n) => {
                let joined = if self.message.is_empty() {
                    n
                } else {
                    format!("{}; {n}", self.message)
                };
                self.say(joined);
            }
            Command::Paste(t) => self.input(Event::Paste(t)),
            Command::Reset => self.soft_reset(),
            Command::PowerCycle => self.power_cycle(),
            Command::SetPaused(p) => self.paused = p,
            Command::TogglePause => self.paused = !self.paused,
            Command::SetSpeed(s) => match s {
                Speed::Max => self.full_speed = true,
                m => {
                    self.speed = m;
                    self.full_speed = false;
                }
            },
            Command::ToggleFullSpeed => self.full_speed = !self.full_speed,
            Command::Step => {
                if self.debugger.mode == RunMode::Debug {
                    self.debugger_action(false, |e| {
                        e.debugger.execute(&mut e.machine, "T");
                    });
                } else {
                    self.unlogged_change(|e| {
                        e.video.step(&mut e.machine);
                        e.mixer.produce_machine(&mut e.machine);
                    });
                }
            }
            Command::SaveState(p) => self.save_state(&p),
            Command::LoadState(p) => self.load_state(&p),
            Command::SetStatePath(p) => self.settings.storage.savestate_filename = Some(p),
            Command::ApplySettings(s) => self.rebuild(*s),
            Command::UpdateSettings(s) => {
                self.video = self.backend.frame_source(&s);
                let sp = speed_from_settings(&s);
                self.full_speed = sp == Speed::Max;
                if let Speed::Multiplier(_) = sp {
                    self.speed = sp;
                }
                self.unlogged_change(|e| {
                    apple2_storage::disk2::manager::set_enhance_disk(
                        &mut e.machine,
                        s.storage.enhance_disk_speed,
                    );
                });
                self.settings = *s;
            }
            Command::SetWriteProtect { drive, on } => {
                self.unlogged_change(|e| e.disks.set_write_protect(&mut e.machine, drive, on))
            }
            Command::SetVolume(v) => {
                self.settings.sound.master_volume = v;
            }
            Command::InsertDisk {
                drive,
                path,
                read_only,
            } => match self
                .disks
                .insert(&mut self.machine, drive, &path, read_only)
            {
                Ok(()) => self.say(lang::current().drive_inserted(drive + 1, &path.display())),
                Err(e) => self.say(e),
            },
            Command::DropDisk {
                drive,
                path,
                reboot,
            } => match self.disks.insert(&mut self.machine, drive, &path, false) {
                Ok(()) => {
                    self.say(lang::current().drive_inserted(drive + 1, &path.display()));
                    if reboot {
                        self.power_cycle();
                    }
                }
                Err(e) => self.say(e),
            },
            Command::SetHdd { slot, unit, image } => {
                match self
                    .machine
                    .card_mut::<apple2_storage::hdd::HardDiskCard>(slot)
                {
                    None => self.say(lang::current().no_hdd_controller(slot)),
                    Some(c) => match image {
                        None => {
                            c.unplug(unit);
                            self.say(lang::current().hdd_unplugged(unit + 1));
                        }
                        Some(p) => match c.insert_path(unit, &p) {
                            Ok(()) => {
                                self.say(lang::current().hdd_inserted(unit + 1, &p.display()))
                            }
                            Err(e) => self.say(format!("{}: {e:?}", p.display())),
                        },
                    },
                }
            }
            Command::EjectDisk { drive } => self.disks.eject(&mut self.machine, drive),
            Command::SwapDrives => self.disks.swap(&mut self.machine),
            Command::VideoMode(d) => {
                self.video.cycle_video_mode(d);
                let d = self.video.description();
                self.say(lang::current().video_changed(&d));
            }
            Command::ToggleScanlines => self.video.toggle_scanlines(),
            Command::RockerSwitch => self.video.toggle_rocker_switch(),
            Command::MouseMove { dx, dy } => {
                self.unlogged_change(|e| e.mouse.motion(&mut e.machine, dx, dy))
            }
            Command::MouseButton { button, down } => {
                self.unlogged_change(|e| e.mouse.button(&mut e.machine, button, down))
            }
            Command::ToggleDebugger => {
                if self.debugger.mode == RunMode::Running {
                    self.debugger.enter(&mut self.machine);
                } else if self.debugger.mode == RunMode::Stepping {
                    self.debugger.stop_stepping();
                } else {
                    self.debugger.exit(&mut self.machine);
                }
                self.sync_timeline();
            }
            Command::Debug(k) => {
                let (key, mods) = match k {
                    DebugKey::Char(c) => (DbgKey::Char(c), DbgMods::default()),
                    DebugKey::Press(key, mods) => (key, mods),
                };
                let may_write = mods.ctrl || matches!(key, DbgKey::Enter | DbgKey::Char(' '));
                self.debugger_action(may_write, |e| {
                    e.debugger.process_key(&mut e.machine, key, mods);
                });
            }
            Command::Shutdown => {
                self.shutdown_state();
                self.disks.flush(&mut self.machine);
                return false;
            }
        }
        if new_media {
            self.restart_history();
        }
        true
    }

    fn power_cycle(&mut self) {
        self.machine.power_cycle();
        self.mixer.reset();
        self.video.reset();
        self.restart_history();
        self.say(lang::current().machine_rebooted());
    }

    fn soft_reset(&mut self) {
        self.input(Event::Reset);
        self.video.reset();
    }

    /// Volume gain for the host-side master control.
    pub fn master_gain(&self) -> f32 {
        volume_gain(self.settings.sound.master_volume, VOLUME_MAX)
    }
}

/// Handle to the emulation thread.
pub struct EmuHandle {
    pub tx: Sender<Command>,
    pub shared: Arc<Shared>,
    printer_events: CaptureReceiver,
    join: Option<std::thread::JoinHandle<()>>,
}

impl EmuHandle {
    /// The virtual printer's capture events (Open / Bytes / Close), in order, for the spool
    /// service. Clones share one queue; draining never blocks the emulation thread. See
    /// `apple2_hostio::printer_capture` for the no-silent-loss policy.
    pub fn printer_events(&self) -> CaptureReceiver {
        self.printer_events.clone()
    }

    pub fn send(&self, c: Command) {
        let _ = self.tx.send(c);
    }

    pub fn shutdown(&mut self) {
        let _ = self.tx.send(Command::Shutdown);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for EmuHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Starts the emulation thread. `ring` is the audio ring (None: no sound device); `notify` is
/// called whenever a new frame was published (it wakes the UI).
pub fn spawn(
    settings: Settings,
    factory: BackendFactory,
    ring: Option<Arc<AudioRing>>,
    audio_rate: u32,
    notify: Box<dyn Fn() + Send>,
) -> Result<EmuHandle, String> {
    let (tx, rx) = mpsc::channel();
    let (ready_tx, ready_rx) = mpsc::channel();
    let shared = Arc::new(Shared::default());
    let sh = shared.clone();
    let (capture_tx, printer_events) = apple2_hostio::capture_channel();
    let join = std::thread::Builder::new()
        .name("emulation".into())
        .spawn(move || {
            crate::factory::set_thread_capture(Some(capture_tx));
            match Emulator::new(settings, factory(), audio_rate) {
                Ok(mut emu) => {
                    emu.startup_state();
                    let _ = ready_tx.send(Ok(()));
                    drive(emu, rx, &sh, ring, &*notify);
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                }
            }
        })
        .map_err(|e| e.to_string())?;
    ready_rx.recv().map_err(|e| e.to_string())??;
    Ok(EmuHandle {
        tx,
        shared,
        printer_events,
        join: Some(join),
    })
}

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Paused,
    Max,
    AudioPaced,
    Timer,
}

const PUBLISH_PERIOD: Duration = Duration::from_millis(15);
const AUDIO_TARGET_SECS: f64 = 0.08;

fn drive(
    mut emu: Emulator,
    rx: Receiver<Command>,
    shared: &Shared,
    ring: Option<Arc<AudioRing>>,
    notify: &dyn Fn(),
) {
    let start = Instant::now();
    let mut pacer = TimerPacer::new(emu.clock_hz());
    let mut done: u64 = 0;
    let mut mode = Mode::Timer;
    let mut last_publish = Instant::now() - PUBLISH_PERIOD;
    let mut rate_anchor = (Instant::now(), emu.machine.cycles());
    let mut running = true;
    let mut dirty = true;
    if let Some(r) = &ring {
        r.set_gain(emu.master_gain());
    }

    while running {
        // 1. commands
        while let Ok(c) = rx.try_recv() {
            if let Command::SetVolume(v) = &c {
                if let Some(r) = &ring {
                    r.set_gain(volume_gain(*v, VOLUME_MAX));
                }
            }
            if matches!(c, Command::ApplySettings(_)) {
                if let Some(r) = &ring {
                    r.clear();
                }
            }
            running &= emu.apply(c);
            dirty = true;
        }
        if !running {
            break;
        }

        // 2. pick the pacing mode
        let new_mode = if emu.paused || emu.debugger_halted() {
            Mode::Paused
        } else if emu.effective_full_speed() {
            Mode::Max
        } else if emu.speed.is_normal() && ring.is_some() {
            Mode::AudioPaced
        } else {
            Mode::Timer
        };
        let now = start.elapsed();
        if new_mode != mode {
            mode = new_mode;
            pacer.set_clock(now, done, emu.clock_hz());
            if let Speed::Multiplier(m) = emu.speed {
                pacer.set_multiplier(now, m);
            }
            if let Some(r) = &ring {
                // Leaving audio pacing fades the output out and then empties the ring.
                r.set_active(mode == Mode::AudioPaced);
            }
        }

        // 3. run
        let mut ran = false;
        match mode {
            Mode::Paused => {
                wait_command(&rx, &mut emu, Duration::from_millis(8), &mut running);
            }
            Mode::Max => {
                let t0 = Instant::now();
                while t0.elapsed() < Duration::from_millis(12) {
                    let (c, _) = emu.run_frame();
                    done += c;
                    ran = true;
                }
            }
            Mode::AudioPaced => {
                let r = ring.as_ref().expect("audio mode needs a ring");
                let per = emu.audio_frames_per_machine_frame();
                let target = (f64::from(emu.audio_rate) * AUDIO_TARGET_SECS) as usize;
                let n = audio_frames_due(r.fill_frames(), target, per, 4);
                for _ in 0..n {
                    let (c, audio) = emu.run_frame();
                    done += c;
                    r.push(&audio);
                    ran = true;
                }
                if n == 0 {
                    wait_command(&rx, &mut emu, Duration::from_millis(2), &mut running);
                }
            }
            Mode::Timer => {
                let cpf = emu.cycles_per_frame();
                let mut due = pacer.due(now, done);
                let mut n = 0;
                while due >= cpf && n < 8 {
                    let (c, _) = emu.run_frame();
                    done += c;
                    due = due.saturating_sub(c);
                    ran = true;
                    n += 1;
                }
                if !ran {
                    wait_command(&rx, &mut emu, Duration::from_millis(2), &mut running);
                }
            }
        }

        // 4. publish
        if (ran || dirty)
            && last_publish.elapsed()
                >= if mode == Mode::Max {
                    PUBLISH_PERIOD
                } else {
                    Duration::from_millis(8)
                }
            || (mode == Mode::Paused && last_publish.elapsed() >= Duration::from_millis(33))
        {
            let t = rate_anchor.0.elapsed().as_secs_f32();
            if t >= 0.5 {
                let mhz = (emu.machine.cycles().saturating_sub(rate_anchor.1)) as f32 / t / 1e6;
                emu.set_measured(mhz, ring.as_ref().map_or(0, |r| r.underruns()));
                rate_anchor = (Instant::now(), emu.machine.cycles());
            }
            emu.render();
            let st = emu.status();
            shared.publish(emu.frame(), st);
            last_publish = Instant::now();
            dirty = false;
            notify();
        }
    }
}

/// Sleeps up to `dur` but wakes (and applies the command) as soon as one arrives.
fn wait_command(rx: &Receiver<Command>, emu: &mut Emulator, dur: Duration, running: &mut bool) {
    match rx.recv_timeout(dur) {
        Ok(c) => *running &= emu.apply(c),
        Err(RecvTimeoutError::Timeout) => {}
        Err(RecvTimeoutError::Disconnected) => *running = false,
    }
}
