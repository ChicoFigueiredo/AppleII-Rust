//! The Machines dialog without a window. `UI_SCREENS_OUT=<dir>` also saves the PNGs. One test:
//! the interface language is global. The drawing of the motherboard shows when the window has
//! room (1280x720); at 200% the dialog is the list alone.

#[allow(dead_code)]
mod screens;

use apple2_config::machines::MachineStore;
use apple2_config::settings::Language;
use apple2_config::{CardType, Settings};
use apple2_rust_shell::boards::Spot;
use apple2_rust_shell::lang::{self, Lang};
use apple2_rust_shell::machines::builtin_name;
use apple2_rust_shell::machines_dialog::board::{about, card_at};
use apple2_rust_shell::machines_dialog::View;
use apple2_rust_shell::ui::{UiEvent, UiState};
use apple2_rust_shell::video::Frame;
use egui::{Context, Theme};
use screens::Host;
use std::path::PathBuf;

fn save(host: &Host, name: &str) {
    if let Some(dir) = std::env::var_os("UI_SCREENS_OUT").map(PathBuf::from) {
        std::fs::create_dir_all(&dir).unwrap();
        host.paint().save(dir.join(format!("{name}.png"))).unwrap();
    }
}

struct Main {
    ui: UiState,
    events: Vec<UiEvent>,
}

impl Main {
    fn new(store: &MachineStore, settings: &Settings) -> Self {
        let mut ui = UiState::new(settings);
        ui.printer_available = true;
        ui.machines.open(store.clone(), settings, settings);
        Main {
            ui,
            events: Vec::new(),
        }
    }

    fn draw(&mut self, ctx: &Context) {
        self.ui.upload(ctx, &Frame::new(560, 384));
        let ev = self.ui.draw(ctx, &Default::default(), false);
        self.events.extend(ev);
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

    fn click(&mut self, host: &mut Host, text: &str) {
        host.click(text, |c| self.draw(c));
        self.settle(host);
    }

    /// Clicks a card of the inspector, which may be further down its panel.
    fn click_card(&mut self, host: &mut Host, name: &str) {
        host.click_scrolled(name, |c| self.draw(c));
        self.settle(host);
    }

    /// Clicks the middle of `spot` in the drawing of the motherboard.
    fn click_spot(&mut self, host: &mut Host, spot: Spot) {
        let at = self.ui.machines.spot_rect(spot).expect("spot on the board");
        host.click_at(at.center(), |c| self.draw(c));
        self.settle(host);
    }

    fn card(&self, spot: Spot) -> CardType {
        card_at(&self.ui.machines.draft().unwrap(), spot)
    }
}

/// The drawing: choose a slot, add a card, see it in the list, take it out; the auxiliary slot;
/// the keyboard on the slot numbers.
fn board(m: &mut Main, host: &mut Host, l: Lang, tag: &str) {
    let window = host.size;
    assert!(host.has_text(l.view_board()) && host.has_text(l.view_list()));
    assert!(m.ui.machines.spot_rect(Spot::Slot(0)).is_none(), "a //e");
    let free = (1..8)
        .find(|&n| m.card(Spot::Slot(n)) == CardType::Empty)
        .unwrap();
    let spot = Spot::Slot(free);
    for s in (1..8).map(Spot::Slot).chain([Spot::Aux]) {
        for r in [m.ui.machines.spot_rect(s), m.ui.machines.spot_badge(s)] {
            let r = r.unwrap_or_else(|| panic!("{tag}: {s:?} is not drawn"));
            assert!(
                r.min.x >= 0.0 && r.min.y >= 0.0 && r.max.x <= window.x && r.max.y <= window.y,
                "{tag}: {s:?} at {r:?}"
            );
            assert!(
                r.width() >= 20.0 && r.height() >= 18.0,
                "{tag}: {s:?} {r:?}"
            );
        }
    }

    m.click_spot(host, spot);
    assert_eq!(m.ui.machines.spot(), spot);
    assert!(host.has_text(&l.slot_name(free).to_uppercase()), "{tag}");
    assert!(host.has_text(l.about_empty()), "{tag}");
    m.shot(host, &format!("machines-board-empty-{tag}"));

    m.click_card(host, "Phasor");
    assert_eq!(m.card(spot), CardType::Phasor, "{tag}");
    assert!(host.has_text(about(l, CardType::Phasor)), "{tag}");
    m.shot(host, &format!("machines-board-card-{tag}"));

    // the list tells the same, with the same slot chosen
    m.click(host, l.view_list());
    assert_eq!(m.ui.machines.view(), View::List);
    assert!(m.ui.machines.spot_rect(spot).is_none());
    assert!(host.has_text("Phasor"), "{tag}");
    m.shot(host, &format!("machines-board-list-{tag}"));
    m.click(host, l.view_board());

    // on the card itself, which is wider than the bare connector was
    m.click_spot(host, Spot::Slot(1));
    assert_eq!(m.ui.machines.spot(), Spot::Slot(1));
    m.click_spot(host, spot);
    assert_eq!(m.ui.machines.spot(), spot);
    m.click(host, l.remove_card());
    assert_eq!(m.card(spot), CardType::Empty, "{tag}");

    m.click_spot(host, Spot::Aux);
    assert_eq!(m.ui.machines.spot(), Spot::Aux);
    assert!(host.has_text(&l.aux_slot().to_uppercase()), "{tag}");
    assert!(host.has_text(about(l, CardType::Extended80Col)), "{tag}");
    m.shot(host, &format!("machines-board-aux-{tag}"));
    m.click_card(host, "RamWorks III");
    assert_eq!(m.card(Spot::Aux), CardType::RamWorksIII, "{tag}");
    m.click(host, l.remove_card());
    assert_eq!(m.card(Spot::Aux), CardType::Empty, "{tag}");

    // keyboard: Tab reaches the slot numbers and Enter chooses
    let badges: Vec<(Spot, egui::Rect)> = (1..8)
        .map(Spot::Slot)
        .map(|s| (s, m.ui.machines.spot_badge(s).unwrap()))
        .collect();
    let mut reached = None;
    for _ in 0..80 {
        host.key(egui::Key::Tab, |c| m.draw(c));
        let focus = host.ctx.memory(|mem| mem.focused());
        let rect = focus
            .and_then(|id| host.ctx.read_response(id))
            .map(|r| r.rect);
        reached = badges.iter().find(|b| Some(b.1) == rect).map(|b| b.0);
        if reached.is_some_and(|s| s != m.ui.machines.spot()) {
            break;
        }
    }
    let reached = reached.unwrap_or_else(|| panic!("{tag}: Tab never reached a slot"));
    m.shot(host, &format!("machines-board-focus-{tag}"));
    host.key(egui::Key::Enter, |c| m.draw(c));
    m.settle(host);
    assert_eq!(m.ui.machines.spot(), reached, "{tag}");
    assert!(m.ui.machines.open, "Enter on a slot is not the main button");
}

impl Main {
    fn list(&mut self) {
        self.ui.machines.set_view(View::List);
    }
}

fn setup(tag: &str, language: Lang) -> (PathBuf, MachineStore, Settings) {
    let dir = std::env::temp_dir().join(format!("a2-screens-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = MachineStore::new(dir.join("machines"));
    let mut s = Settings::default();
    s.disk_drives_mut(6)[0].image = Some("/disks/DOS 3.3 System Master.dsk".into());
    store
        .adopt(&mut s, language.my_apple(), |b| {
            builtin_name(language, b).to_string()
        })
        .unwrap();
    std::fs::write(dir.join("machines/broken.toml"), "name = [").unwrap();
    (dir, store, s)
}

#[test]
fn machines_dialog() {
    for (language, l, lang_tag) in [
        (Language::English, Lang::En, "en"),
        (Language::Portuguese, Lang::Pt, "pt"),
    ] {
        lang::apply(language);
        let (dir, store, set) = setup(lang_tag, l);
        for (theme, t) in [(Theme::Dark, "dark"), (Theme::Light, "light")] {
            for (window, ppp, size) in [
                ([1280.0, 720.0], 1.0, ""),
                ([640.0, 360.0], 2.0, "-200"),
                ([1280.0, 1400.0], 1.0, "-tall"),
            ] {
                let tag = format!("{lang_tag}{size}-{t}");
                let mut host = Host::new(window, ppp, theme);
                let mut m = Main::new(&store, &set);
                m.shot(&mut host, &format!("machines-{tag}"));
                // the drawing only where it fits
                let drawn = m.ui.machines.spot_rect(Spot::Slot(1)).is_some();
                assert_eq!(drawn, ppp == 1.0, "{tag}");
                assert_eq!(host.has_text(l.view_board()), drawn, "{tag}");
                for b in [l.use_machine(), l.save(), l.cancel(), l.machines_restore()] {
                    let found = host.texts().into_iter().find(|(x, _)| x == b);
                    let (_, r) = found.unwrap_or_else(|| panic!("{tag}: no {b}"));
                    assert!(
                        r.max.y <= window[1] && r.max.x <= window[0],
                        "{tag}: {b} at {r:?}"
                    );
                }
                for (id, name) in [("ad8088-cp-m-86-and-ms-dos", "ad8088"), ("mill", "mill")] {
                    let id = match (l, id) {
                        (Lang::Pt, "ad8088-cp-m-86-and-ms-dos") => "ad8088-cp-m-86-e-ms-dos",
                        (Lang::Pt, _) => "the-mill-6809",
                        (Lang::En, "mill") => "the-mill-6809",
                        (_, id) => id,
                    };
                    m.ui.machines.select(id.into());
                    m.shot(&mut host, &format!("machines-{name}-{tag}"));
                    assert!(host.has_text(l.use_machine()), "{id}");
                    assert_eq!(
                        host.has_text(l.msdos_insert()),
                        name == "ad8088",
                        "{tag}: {id}"
                    );
                    // The Mill is on an Apple ][ Plus: slot 0 and no auxiliary slot
                    let slot0 = m.ui.machines.spot_rect(Spot::Slot(0)).is_some();
                    let aux = m.ui.machines.spot_rect(Spot::Aux).is_some();
                    assert_eq!(
                        (slot0, aux),
                        (drawn && name == "mill", drawn && name != "mill")
                    );
                }
                if drawn {
                    m.list();
                    m.shot(&mut host, &format!("machines-list-{tag}"));
                    assert!(host.has_text(l.view_board()), "{tag}");
                }
            }

            let tag = format!("{lang_tag}-{t}");
            let mut host = Host::new([1280.0, 720.0], 1.0, theme);
            let mut m = Main::new(&store, &set);
            m.settle(&mut host);
            board(&mut m, &mut host, l, &tag);

            let tag = format!("{lang_tag}-{t}");
            let mut host = Host::new([1280.0, 720.0], 1.0, theme);
            let mut m = Main::new(&store, &set);
            m.list();
            m.settle(&mut host);
            m.click(&mut host, l.machine_new());
            m.shot(&mut host, &format!("machines-name-{tag}"));
            m.click(&mut host, l.cancel());
            m.ui.machines.select("broken".into());
            m.shot(&mut host, &format!("machines-damaged-{tag}"));
            assert!(host.has_text(l.machine_damaged_detail()));
            m.click(&mut host, l.machine_delete());
            m.shot(&mut host, &format!("machines-delete-{tag}"));
            assert!(host.has_text(l.delete_machine_title()));
            m.click(&mut host, l.cancel());
            assert!(dir.join("machines/broken.toml").exists());

            m.ui.machines.select(set.current_machine.clone().unwrap());
            m.ui.machines
                .edit(|s| s.disk_drives_mut(6)[1].image = Some("/nowhere/missing.dsk".into()));
            m.shot(&mut host, &format!("machines-missing-disk-{tag}"));
            assert!(host.has_text(l.disk_missing()));

            // the end of the right side: the cards that are not installed
            m.ui.machines.select("mill".into());
            m.ui.machines.select(set.current_machine.clone().unwrap());
            m.settle(&mut host);
            let at = egui::pos2(760.0, 400.0);
            host.frame(
                vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, -4000.0),
                        modifiers: Default::default(),
                    },
                ],
                |c| m.draw(c),
            );
            m.shot(&mut host, &format!("machines-cards-{tag}"));
            assert!(host.has_text(l.card_options_elsewhere()));

            // the MS-DOS disk: in the drawing and in the list; Cancel writes nothing
            let ad8088 = match l {
                Lang::En => "ad8088-cp-m-86-and-ms-dos",
                Lang::Pt => "ad8088-cp-m-86-e-ms-dos",
            };
            let disk = dir.join("msdos").join("MS-DOS.hdv");
            let file = dir.join(format!("machines/{ad8088}.toml"));
            let before = std::fs::read(&file).unwrap();
            for view in [View::Board, View::List] {
                let mut host = Host::new([1280.0, 720.0], 1.0, theme);
                let mut m = Main::new(&store, &set);
                m.ui.machines.set_view(view);
                m.ui.machines.select(ad8088.into());
                m.settle(&mut host);
                m.click(&mut host, l.msdos_insert());
                assert!(!host.has_text(l.msdos_insert()), "{tag}");
                assert!(host.has_text(l.msdos_inserted()), "{tag}");
                assert!(!host.has_text(l.disk_missing()), "{tag}");
                m.shot(&mut host, &format!("machines-msdos-{view:?}-{tag}"));
                m.click(&mut host, l.cancel());
                assert!(!m.ui.machines.open && m.events.is_empty());
                assert!(!disk.exists(), "{tag}");
                assert_eq!(std::fs::read(&file).unwrap(), before, "{tag}");
            }
            // a copy that cannot be made is told on screen
            {
                std::fs::write(dir.join("msdos"), b"").unwrap();
                let mut host = Host::new([1280.0, 720.0], 1.0, theme);
                let mut m = Main::new(&store, &set);
                m.ui.machines.select(ad8088.into());
                m.settle(&mut host);
                m.click(&mut host, l.msdos_insert());
                m.click(&mut host, l.save());
                m.shot(&mut host, &format!("machines-msdos-error-{tag}"));
                let prefix = l.msdos_failed(&disk.display(), &"");
                assert!(m.ui.machines.open, "{tag}");
                assert!(
                    host.texts().iter().any(|(t, _)| t.starts_with(&prefix)),
                    "{tag}: {:?}",
                    host.texts()
                );
                assert_eq!(std::fs::read(&file).unwrap(), before, "{tag}");
                std::fs::remove_file(dir.join("msdos")).unwrap();
            }

            let apple2e = match l {
                Lang::En => "standard-apple-e",
                Lang::Pt => "apple-e-padrao",
            };
            m.ui.machines.select(apple2e.into());
            m.click(&mut host, l.use_machine());
            m.shot(&mut host, &format!("machines-switch-{tag}"));
            assert!(m.events.is_empty() && host.has_text(l.switch_title()));
            // a cancelled save state switches nothing
            m.click(&mut host, l.save_state_first());
            m.events.clear();
            m.ui.save_cancelled();
            m.settle(&mut host);
            assert!(host.has_text(l.switch_title()));
            m.click(&mut host, l.save_state_first());
            m.events.clear();
            m.ui.show_notice("State saved".into(), false);
            m.settle(&mut host);
            assert!(
                matches!(m.events.as_slice(), [UiEvent::SwitchMachine { id, .. }] if id == apple2e),
                "{:?}",
                m.events
            );
            assert!(!m.ui.machines.open);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
