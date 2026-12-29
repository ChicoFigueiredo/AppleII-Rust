//! Draws every screen of the interface without a window. `UI_SCREENS_OUT=<dir>` also saves them as
//! PNG, to compare before and after a visual change. Every screen is drawn in both languages.

mod screens;

use apple2_config::card::{PrinterPaper, PrinterProfile, PrinterSpec};
use apple2_config::settings::Language;
use apple2_config::{CardType, Settings, SlotCardSpec};
use apple2_rust_shell::actions::Action;
use apple2_rust_shell::app::window_size;
use apple2_rust_shell::backend::{DriveActivity, DriveStatus};
use apple2_rust_shell::emu::EmuStatus;
use apple2_rust_shell::help::HelpViewer;
use apple2_rust_shell::lang::{self, Lang};
use apple2_rust_shell::printer_model::{
    CenterEvent, JobState, Message, PrinterViewModel, VersionEntry,
};
use apple2_rust_shell::printer_panels::{CenterUi, Tab};
use apple2_rust_shell::printer_window::{demo_view_model, draw_center, PreviewCache, PreviewState};
use apple2_rust_shell::theme::size;
use apple2_rust_shell::ui::{UiEvent, UiState};
use apple2_rust_shell::video::Frame;
use egui::{Context, Key, Theme};
use screens::Host;
use std::path::PathBuf;

const SIZE: [f32; 2] = [1280.0, 720.0];

fn save(host: &Host, name: &str) {
    if let Some(dir) = std::env::var_os("UI_SCREENS_OUT").map(PathBuf::from) {
        std::fs::create_dir_all(&dir).unwrap();
        host.paint().save(dir.join(format!("{name}.png"))).unwrap();
    }
}

/// Colour bars, so any change of size, colour or scale of the Apple screen shows.
fn pattern() -> Frame {
    let mut f = Frame::new(560, 384);
    for (i, p) in f.rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = (i % 560, i / 560);
        let on = |b: usize| if (x / 70) >> b & 1 == 1 { 200 } else { 20 };
        let line = if y % 2 == 0 { 55 } else { 0 };
        *p = [on(0) + line, on(1) + line, on(2) + line, 255];
    }
    f
}

fn status() -> EmuStatus {
    let drive = |image: &str, track, activity, write_protected| DriveStatus {
        present: true,
        image: Some(image.into()),
        track,
        activity,
        write_protected,
    };
    EmuStatus {
        model: "Apple2eEnhanced".into(),
        video: "Color TV".into(),
        speed_label: "1.0x".into(),
        mhz: 1.02,
        caps_lock: true,
        drives: [
            drive("DOS 3.3 System Master.dsk", 17, DriveActivity::Read, false),
            drive("ProDOS 2.4.3.po", 3, DriveActivity::Write, true),
        ],
        sectors: [Some(5), None],
        ..Default::default()
    }
}

/// The main window with everything it can open.
struct Main {
    ui: UiState,
    help: HelpViewer,
    status: EmuStatus,
    fullscreen: bool,
    frame: Frame,
    events: Vec<UiEvent>,
}

impl Main {
    fn new(settings: &Settings) -> Self {
        let mut ui = UiState::new(settings);
        ui.disk.recent = vec![
            "/disks/Choplifter.woz".into(),
            "/disks/Lode Runner.dsk".into(),
        ];
        Main {
            ui,
            help: HelpViewer::new(),
            status: status(),
            fullscreen: false,
            frame: pattern(),
            events: Vec::new(),
        }
    }

    fn draw(&mut self, ctx: &Context) {
        self.ui.upload(ctx, &self.frame);
        let ev = self.ui.draw(ctx, &self.status, self.fullscreen);
        self.events.extend(ev);
        self.help.draw(ctx);
    }

    fn settle(&mut self, host: &mut Host) {
        for _ in 0..12 {
            host.frame(Vec::new(), |c| self.draw(c));
        }
    }

    fn shot(&mut self, host: &mut Host, name: &str) {
        self.settle(host);
        save(host, name);
    }
}

/// Every theme in every language. The language is this thread's alone, so the tests that run at
/// the same time do not change it for one another.
fn themes() -> impl Iterator<Item = (Theme, &'static str)> {
    [(Lang::En, "en"), (Lang::Pt, "pt")]
        .into_iter()
        .flat_map(|(language, name)| {
            [(Theme::Dark, "dark"), (Theme::Light, "light")]
                .into_iter()
                .map(move |(theme, t)| {
                    lang::isolate_thread(language);
                    (theme, &*format!("{name}-{t}").leak())
                })
        })
}

/// The default settings, with the preference that gives the language of this thread.
fn defaults() -> Settings {
    let mut s = Settings::default();
    s.misc.language = match lang::current() {
        Lang::En => Language::English,
        Lang::Pt => Language::Portuguese,
    };
    s
}

#[test]
fn main_window() {
    for (theme, t) in themes() {
        let scale = |n| {
            let w = window_size(n, true);
            [w.width as f32, w.height as f32]
        };
        for (window, ppp, s) in [
            (SIZE, 1.0, "1280x720"),
            (scale(1), 1.0, "1x"),
            (scale(2), 1.0, "2x"),
            ([640.0, 360.0], 2.0, "200"),
        ] {
            let mut host = Host::new(window, ppp, theme);
            let mut m = Main::new(&defaults());
            m.ui.printer_available = true;
            m.shot(&mut host, &format!("main-{s}-{t}"));
            let key = if window[1] < 700.0 {
                size::KEY_COMPACT
            } else {
                size::KEY
            };
            assert!(host.whole_rects(key) >= 12, "{s}: a key is cut");
            // a narrow bar shortens the names, so that both drives fit
            let disk = match s {
                "1x" | "200" => "DOS 3.…er.dsk",
                _ => "DOS 3.3 System Master.dsk",
            };
            assert!(host.has_text(disk) && host.has_text("D2"));
        }
        let mut host = Host::new(SIZE, 1.0, theme);
        let mut m = Main::new(&defaults());
        m.status.paused = true;
        m.status.speed_label = "2.5x".into();
        m.status.drives[1] = DriveStatus::default();
        m.ui.message = lang::current().state_saved(&"SaveState.aws.yaml");
        m.ui.mouse.usable = true;
        m.ui.mouse.over_screen = true;
        m.shot(&mut host, &format!("main-paused-{t}"));
        assert!(host.has_text(lang::current().paused()));

        let mut host = Host::new(SIZE, 1.0, theme);
        m.fullscreen = true;
        m.status = status();
        m.status.full_speed = true;
        m.ui.message.clear();
        m.shot(&mut host, &format!("fullscreen-{t}"));
        assert!(host.has_text(lang::current().max_speed()));

        let mut host = Host::new(SIZE, 1.0, theme);
        let mut m = Main::new(&defaults());
        m.status.debugger_active = true;
        let mut grid = apple2_debugger::Grid::new((0, 0, 0), (200, 200, 200));
        for (i, c) in "300:LDA #$41  ; debugger".chars().enumerate() {
            grid.cells[i].ch = c;
        }
        apple2_rust_shell::debug_view::render_grid(&grid, true, &mut m.frame);
        m.shot(&mut host, &format!("debugger-{t}"));
        assert!(host.has_text(lang::current().debugger()));
    }
}

/// The emulated picture keeps its size, colours and scale.
#[test]
fn the_apple_screen_is_untouched() {
    let mut host = Host::new([1229.0, 802.0], 1.0, Theme::Dark);
    let mut m = Main::new(&defaults());
    m.ui.integer_scale = true;
    m.settle(&mut host);
    let r = m.ui.screen_rect.unwrap();
    let k = (r.width() / 560.0) as u32;
    let png = host.paint();
    for y in 0..384 {
        for x in 0..560 {
            let o = ((y * 560 + x) * 4) as usize;
            let p = png.get_pixel(
                r.min.x.round() as u32 + x * k,
                r.min.y.round() as u32 + y * k,
            );
            assert_eq!(p.0[..3], m.frame.rgba[o..o + 3], "pixel {x},{y}");
        }
    }
    let mut full = Host::new([1920.0, 1080.0], 1.0, Theme::Dark);
    m.ui.integer_scale = false;
    m.fullscreen = true;
    m.settle(&mut full);
    assert_eq!(m.ui.screen_rect.unwrap().height(), 1080.0);
}

fn all_cards() -> Vec<(&'static str, SlotCardSpec)> {
    let mut v: Vec<_> = [
        ("disk2", CardType::Disk2),
        ("hdd", CardType::GenericHdd),
        ("ssc", CardType::Ssc),
        ("printer", CardType::GenericPrinter),
        ("mouse", CardType::MouseInterface),
        ("saturn", CardType::Saturn128K),
        ("mockingboard", CardType::MockingboardC),
        ("phasor", CardType::Phasor),
        ("uthernet2", CardType::Uthernet2),
    ]
    .map(|(n, c)| (n, SlotCardSpec::new(c)))
    .into();
    for m in apple2_cardkit::all().filter(|m| !m.options.is_empty() || !m.roms.is_empty()) {
        v.push((
            m.id,
            SlotCardSpec::Module {
                id: m.id.to_string(),
                options: Default::default(),
            },
        ));
    }
    v
}

#[test]
fn settings_pages() {
    for (theme, t) in themes() {
        for page in ["Configuration", "Input", "Sound", "Slots", "Advanced"] {
            for (window, ppp, s) in [(SIZE, 1.0, ""), ([640.0, 360.0], 2.0, "-200")] {
                let mut host = Host::new(window, ppp, theme);
                let set = defaults();
                let mut m = Main::new(&set);
                m.ui.settings.open_at(&set, page);
                m.shot(
                    &mut host,
                    &format!("settings-{}{s}-{t}", page.to_lowercase()),
                );
                let l = lang::current();
                for b in [l.ok_button(), l.cancel(), l.apply()] {
                    let (_, r) = host.texts().into_iter().find(|(x, _)| x == b).unwrap();
                    assert!(
                        r.max.y < window[1] && r.max.x < window[0],
                        "{page}: {b} at {r:?}"
                    );
                }
            }
        }
    }
}

/// The end of the Configuration page, where the Theme and Language choices are.
#[test]
fn settings_interface_section() {
    for (theme, t) in themes() {
        for (window, ppp, s) in [(SIZE, 1.0, ""), ([640.0, 360.0], 2.0, "-200")] {
            let mut host = Host::new(window, ppp, theme);
            let set = defaults();
            let mut m = Main::new(&set);
            m.ui.settings.open_at(&set, "Configuration");
            m.settle(&mut host);
            let wheel = egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -5000.0),
                modifiers: egui::Modifiers::NONE,
            };
            let over = egui::Event::PointerMoved(egui::pos2(window[0] / 2.0, window[1] / 2.0));
            host.frame(vec![over, wheel], |c| m.draw(c));
            m.shot(&mut host, &format!("settings-interface{s}-{t}"));
            assert!(host.has_text(lang::current().language_label()), "{s} {t}");
        }
    }
}

#[test]
fn card_dialogs() {
    for (theme, t) in themes() {
        for (name, card) in all_cards() {
            let mut set = defaults();
            set.slots.0[2] = card;
            let mut host = Host::new(SIZE, 1.0, theme);
            let mut m = Main::new(&set);
            m.ui.settings.open_at(&set, "slots:2");
            m.shot(&mut host, &format!("card-{name}-{t}"));
            let ok = host
                .texts()
                .into_iter()
                .rfind(|(x, _)| x == lang::current().ok_button())
                .unwrap()
                .1;
            assert!(ok.max.y < SIZE[1], "{name}: OK at {ok:?}");
        }
        let mut set = defaults();
        set.aux.card = SlotCardSpec::new(CardType::RamWorksIII);
        let mut host = Host::new(SIZE, 1.0, theme);
        let mut m = Main::new(&set);
        m.ui.settings.open_at(&set, "slots:aux");
        m.shot(&mut host, &format!("card-ramworks-{t}"));
    }
}

#[test]
fn questions_and_notices() {
    for (theme, t) in themes() {
        let mut host = Host::new(SIZE, 1.0, theme);
        let set = defaults();
        let mut m = Main::new(&set);
        m.ui.request_reboot(true);
        m.shot(&mut host, &format!("confirm-reboot-{t}"));
        let l = lang::current();
        host.click(l.cancel(), |c| m.draw(c));
        assert!(!m.ui.confirm_reboot && m.events.is_empty());
        m.ui.request_reboot(true);
        m.settle(&mut host);
        host.click(l.reboot_title(), |c| m.draw(c));
        assert!(matches!(m.events.as_slice(), [UiEvent::RebootConfirmed]));

        m.ui.benchmark_running = true;
        m.shot(&mut host, &format!("benchmark-running-{t}"));
        m.ui.benchmark_running = false;
        m.ui.benchmark_report =
            Some("Pure Video FPS:\t61 hires, 60 text\nPure CPU MHz:\t312.5 (video off)".into());
        m.shot(&mut host, &format!("benchmark-report-{t}"));
        host.click(l.ok_button(), |c| m.draw(c));
        assert!(m.ui.benchmark_report.is_none());

        m.ui.settings.open_at(&set, "slots");
        m.settle(&mut host);
        host.click(l.reset_default(), |c| m.draw(c));
        m.shot(&mut host, &format!("confirm-reset-slots-{t}"));

        m.ui.settings.open_at(&set, "advanced");
        m.ui.settings.draft.machine.no_slot_clock = false;
        m.settle(&mut host);
        host.click(l.ok_button(), |c| m.draw(c));
        m.shot(&mut host, &format!("confirm-restart-{t}"));
        m.events.clear();
        host.click(l.save_state_first(), |c| m.draw(c));
        let saving = [UiEvent::Action(Action::SaveState)];
        assert_eq!(format!("{:?}", m.events), format!("{saving:?}"));
        m.events.clear();
        m.ui.settings.save_finished(false); // cancelled
        m.settle(&mut host);
        assert!(host.has_text(l.switch_title()) && m.events.is_empty());
        host.click(l.save_state_first(), |c| m.draw(c));
        m.events.clear();
        m.ui.show_notice(l.save_state_failed(&"disk full"), true);
        m.shot(&mut host, &format!("save-first-error-{t}"));
        host.click(l.ok_button(), |c| m.draw(c));
        m.settle(&mut host);
        assert!(host.has_text(l.switch_title()) && m.events.is_empty());
        host.click(l.save_state_first(), |c| m.draw(c));
        m.events.clear();
        m.ui.show_notice(l.state_saved(&"Save-State-AppleRust.star"), false);
        m.settle(&mut host);
        assert!(matches!(m.events.as_slice(), [UiEvent::Apply(_)]));
        assert!(!host.has_text(l.switch_title()));

        let mut host = Host::new(SIZE, 1.0, theme);
        let mut m = Main::new(&set);
        m.ui.show_notice(l.state_saved(&"Save-State-AppleRust.star"), false);
        m.shot(&mut host, &format!("state-saved-{t}"));
        m.ui.show_notice(l.load_state_failed(&"bad header"), true);
        m.shot(&mut host, &format!("state-error-{t}"));
        host.click(l.ok_button(), |c| m.draw(c));
        m.settle(&mut host);
        assert!(!host.has_text(&l.load_state_failed(&"bad header")));

        let mut host = Host::new(SIZE, 1.0, theme);
        let mut m = Main::new(&set);

        m.ui.settings.open_at(&set, "slots");
        m.ui.settings.draft.slots.0[3] = SlotCardSpec::new(CardType::Ssc);
        m.settle(&mut host);
        host.click(l.ok_button(), |c| m.draw(c));
        m.shot(&mut host, &format!("settings-error-{t}"));
        assert!(m.ui.settings.open);
    }
}

#[test]
fn tab_reaches_the_interface_only_inside_a_dialog() {
    let mut host = Host::new(SIZE, 1.0, Theme::Dark);
    let set = defaults();
    let mut m = Main::new(&set);
    let focused = |h: &Host| h.ctx.memory(|m| m.focused());
    m.settle(&mut host);
    host.key(Key::Tab, |c| m.draw(c));
    assert_eq!(focused(&host), None);
    // the manual leaves the keyboard to the Apple too
    m.help.toggle();
    m.settle(&mut host);
    host.key(Key::Tab, |c| m.draw(c));
    assert_eq!(focused(&host), None);
    m.help.toggle();

    m.ui.settings.open_at(&set, "input");
    m.settle(&mut host);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..60 {
        host.key(Key::Tab, |c| m.draw(c));
        let id = focused(&host).expect("a control of the dialog");
        let rect = host.ctx.read_response(id).unwrap().rect;
        assert!(rect.left() > size::RAIL_WIDTH, "{rect:?}");
        seen.insert(id);
    }
    assert!(seen.len() > 10, "{}", seen.len());
    m.ui.settings.open = false;
    m.settle(&mut host);
    assert_eq!(focused(&host), None);
}

/// The picture of docs/manual/imagens/impressora/opcoes-placa.png, cut to the dialog.
#[test]
fn manual_printer_card() {
    let mut set = defaults();
    set.slots.0[1] = SlotCardSpec::GenericPrinter(PrinterSpec {
        model: PrinterProfile::Jx80,
        paper: PrinterPaper::Letter,
        ..Default::default()
    });
    let mut host = Host::new([1280.0, 1000.0], 1.0, Theme::Dark);
    let mut m = Main::new(&set);
    m.ui.settings.open_at(&set, "slots:1");
    m.shot(&mut host, "manual-printer-card");
    assert!(host.has_text(lang::current().ok_button()));
}

#[test]
fn disk_menu() {
    for (theme, t) in themes() {
        let mut set = defaults();
        set.slots.0[7] = SlotCardSpec::new(CardType::GenericHdd);
        let mut host = Host::new(SIZE, 1.0, theme);
        let mut m = Main::new(&set);
        m.ui.drive_menu = Some(0);
        m.shot(&mut host, &format!("disk-menu-{t}"));
        host.click(lang::current().create_disk_button(), |c| m.draw(c));
        m.shot(&mut host, &format!("disk-create-{t}"));
        m.status.drives[1].image = None;
        m.ui.drive_menu = Some(1);
        m.shot(&mut host, &format!("disk-menu-empty-{t}"));
    }
}

#[test]
fn help_window() {
    for (theme, t) in themes() {
        for (window, ppp, s) in [(SIZE, 1.0, ""), ([640.0, 360.0], 2.0, "-200")] {
            let mut host = Host::new(window, ppp, theme);
            let mut m = Main::new(&defaults());
            m.help.toggle();
            m.shot(&mut host, &format!("help{s}-{t}"));
            host.key(Key::Escape, |c| m.draw(c));
            assert!(!m.help.open);
        }
    }
}

/// The Printer Center.
struct Printer {
    vm: PrinterViewModel,
    preview: PreviewState,
    cache: PreviewCache,
    ui: CenterUi,
    events: Vec<CenterEvent>,
}

impl Printer {
    fn new(vm: PrinterViewModel) -> Self {
        Printer {
            vm,
            preview: Default::default(),
            cache: Default::default(),
            ui: Default::default(),
            events: Vec::new(),
        }
    }

    fn demo() -> Self {
        let mut vm = demo_view_model(3);
        let job = &mut vm.jobs[2];
        job.note = "Listagem para o manual".into();
        job.versions = (1..=2)
            .map(|id| VersionEntry {
                id,
                options: Default::default(),
                pages: 3,
                created: "01/01/2026 10:05".into(),
            })
            .collect();
        job.exports = vec![(1, "/home/user/Trabalho 1.pdf".into())];
        assert_eq!(job.state, JobState::Finished);
        vm.messages = vec![
            Message {
                text: lang::current().pdf_saved(&"/home/user/Trabalho 1.pdf", 3),
                error: false,
            },
            Message {
                text: lang::current().storage_error("disk full"),
                error: true,
            },
        ];
        Printer::new(vm)
    }

    fn draw(&mut self, ctx: &Context) {
        draw_center(
            ctx,
            &mut self.preview,
            &mut self.cache,
            &mut self.ui,
            &self.vm,
            &mut self.events,
        );
    }

    fn shot(&mut self, host: &mut Host, name: &str) {
        for _ in 0..12 {
            host.frame(Vec::new(), |c| self.draw(c));
        }
        save(host, name);
    }
}

#[test]
fn printer_center() {
    let size = [960.0, 720.0];
    for (theme, t) in themes() {
        let mut host = Host::new(size, 1.0, theme);
        let mut p = Printer::demo();
        p.shot(&mut host, &format!("printer-preview-{t}"));
        let l = lang::current();
        host.click(l.save_pdf(), |c| p.draw(c));
        p.shot(&mut host, &format!("printer-pdf-{t}"));
        host.click(l.cancel(), |c| p.draw(c));
        assert!(p.ui.pdf.is_none());
        host.click(l.cancel_job(), |c| p.draw(c));
        p.shot(&mut host, &format!("printer-confirm-{t}"));
        host.click(l.back(), |c| p.draw(c));
        assert!(p.ui.confirm.is_none() && p.events.is_empty());

        p.ui.tab = Tab::Archive;
        p.vm.selected_job = Some(2);
        p.shot(&mut host, &format!("printer-archive-{t}"));
        // any place of the row selects it
        host.click(p.vm.jobs[1].state.label(), |c| p.draw(c));
        let id = p.vm.jobs[1].id.clone();
        assert!(p.events.contains(&CenterEvent::SelectJob(id)));

        let mut empty = Printer::new(PrinterViewModel::default());
        let mut host = Host::new(size, 1.0, theme);
        empty.shot(&mut host, &format!("printer-empty-{t}"));

        let mut host = Host::new([640.0, 360.0], 2.0, theme);
        Printer::demo().shot(&mut host, &format!("printer-preview-200-{t}"));
    }
}
