//! Issue #125: the language chosen in Configuration is in force at once, is saved, and keeps the
//! windows where they were. No window: the screens are drawn by the host of `screens`.

// the host is shared with `ui_screens`, which also paints
#[allow(dead_code)]
mod screens;

use apple2_config::settings::Language;
use apple2_config::Settings;
use apple2_rust_shell::emu::EmuStatus;
use apple2_rust_shell::help::HelpViewer;
use apple2_rust_shell::lang::{self, Lang};
use apple2_rust_shell::printer_panels::{CenterUi, Tab};
use apple2_rust_shell::printer_window::{demo_view_model, draw_center, PreviewCache, PreviewState};
use apple2_rust_shell::ui::{UiEvent, UiState};
use egui::Theme;
use screens::Host;

const SIZE: [f32; 2] = [1280.0, 720.0];

struct Main {
    ui: UiState,
    help: HelpViewer,
    events: Vec<UiEvent>,
}

impl Main {
    fn new(settings: &Settings) -> Self {
        Main {
            ui: UiState::new(settings),
            help: HelpViewer::new(),
            events: Vec::new(),
        }
    }

    fn draw(&mut self, ctx: &egui::Context) {
        let ev = self.ui.draw(ctx, &EmuStatus::default(), false);
        self.events.extend(ev);
        self.help.draw(ctx);
    }

    fn settle(&mut self, host: &mut Host) {
        for _ in 0..6 {
            host.frame(Vec::new(), |c| self.draw(c));
        }
    }
}

/// Scrolls the open page to its end, where the Interface section is.
fn scroll_down(host: &mut Host, m: &mut Main) {
    let wheel = egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -5000.0),
        modifiers: egui::Modifiers::NONE,
    };
    let over = egui::Event::PointerMoved(egui::pos2(SIZE[0] / 2.0, SIZE[1] / 2.0));
    host.frame(vec![over, wheel], |c| m.draw(c));
    m.settle(host);
}

fn place(host: &Host, text: &str) -> egui::Pos2 {
    let found = host.texts().into_iter().find(|(t, _)| t == text);
    found
        .unwrap_or_else(|| panic!("no `{text}`: {:?}", host.texts()))
        .1
        .center()
}

#[test]
fn choosing_a_language_changes_the_screen_and_is_saved() {
    lang::isolate_thread(Lang::En);
    let settings = Settings::default();
    let mut host = Host::new(SIZE, 1.0, Theme::Dark);
    let mut m = Main::new(&settings);
    m.ui.settings.open_at(&settings, "Configuration");
    m.settle(&mut host);
    assert!(host.has_text("Configuration") && host.has_text("Cancel"));
    let window = host
        .ctx
        .memory(|mem| mem.area_rect(egui::Id::new(("dialog", "settings"))));
    assert!(window.is_some(), "the dialog keeps a fixed id");

    // the combo of the Interface section
    scroll_down(&mut host, &mut m);
    host.click(Lang::En.language_name(Language::System), |c| m.draw(c));
    m.settle(&mut host);
    host.click("Português", |c| m.draw(c));
    m.settle(&mut host);
    assert_eq!(lang::current(), Lang::Pt);
    assert!(host.has_text("Cancelar") && !host.has_text("Cancel"));
    assert!(host.has_text(Lang::Pt.page_configuration()));
    let after = host
        .ctx
        .memory(|mem| mem.area_rect(egui::Id::new(("dialog", "settings"))));
    assert_eq!(window.map(|r| r.min.y), after.map(|r| r.min.y));
    assert!(m.ui.settings.open);

    // OK: applied live (no restart) and written to the file
    m.events.clear();
    host.click("OK", |c| m.draw(c));
    let applied = match m.events.as_slice() {
        [UiEvent::ApplyLive(s)] => s.clone(),
        other => panic!("{other:?}"),
    };
    let path = std::env::temp_dir().join(format!("lang-switch-{}.toml", std::process::id()));
    applied.save(&path).unwrap();
    assert_eq!(
        Settings::load(&path).unwrap().misc.language,
        Language::Portuguese
    );
    let _ = std::fs::remove_file(&path);
    m.settle(&mut host);
    assert_eq!(lang::current(), Lang::Pt);
}

#[test]
fn cancel_brings_the_language_back() {
    lang::isolate_thread(Lang::En);
    let settings = Settings::default();
    let mut host = Host::new(SIZE, 1.0, Theme::Dark);
    let mut m = Main::new(&settings);
    m.ui.settings.open_at(&settings, "Configuration");
    m.settle(&mut host);
    m.ui.settings.draft.misc.language = Language::Portuguese;
    m.settle(&mut host);
    host.click("Cancelar", |c| m.draw(c));
    m.settle(&mut host);
    assert!(!m.ui.settings.open);
    assert_eq!(lang::current(), Lang::En);
}

#[test]
fn windows_keep_their_state_across_a_change_of_language() {
    lang::isolate_thread(Lang::En);
    let mut settings = Settings::default();
    let mut host = Host::new(SIZE, 1.0, Theme::Dark);
    let mut m = Main::new(&settings);
    m.help.toggle();
    m.settle(&mut host);
    let title = place(&host, "AppleII-Rust manual");
    lang::isolate_thread(Lang::Pt);
    m.settle(&mut host);
    assert!(m.help.open);
    assert_eq!(place(&host, "Manual do AppleII-Rust").y, title.y);
    assert_eq!(m.help.docs()[3].title, "Teclado e atalhos");
    lang::isolate_thread(Lang::En);
    assert_eq!(m.help.docs()[3].title, "Keyboard and shortcuts");
    lang::isolate_thread(Lang::Pt);
    m.help.toggle();

    // the page of Configuration stays
    m.ui.settings.open_at(&settings, "Sound");
    m.settle(&mut host);
    settings.misc.language = Language::English;
    m.ui.settings.draft.misc.language = Language::English;
    m.settle(&mut host);
    assert!(host.has_text("Disable all sound"));
}

#[test]
fn the_printer_center_keeps_its_tab_and_selection() {
    lang::isolate_thread(Lang::En);
    let mut vm = demo_view_model(3);
    vm.selected_job = Some(1);
    let (mut preview, mut cache, mut ui, mut events) = (
        PreviewState::default(),
        PreviewCache::default(),
        CenterUi::default(),
        Vec::new(),
    );
    ui.tab = Tab::Archive;
    let mut host = Host::new([960.0, 720.0], 1.0, Theme::Dark);
    for language in [Lang::En, Lang::Pt] {
        lang::isolate_thread(language);
        for _ in 0..6 {
            host.frame(Vec::new(), |c| {
                draw_center(c, &mut preview, &mut cache, &mut ui, &vm, &mut events)
            });
        }
        assert!(host.has_text(language.tab_archive()));
        assert_eq!((ui.tab, vm.selected_job), (Tab::Archive, Some(1)));
    }
}
