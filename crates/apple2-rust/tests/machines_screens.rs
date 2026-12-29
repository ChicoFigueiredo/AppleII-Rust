//! The Machines dialog without a window. `UI_SCREENS_OUT=<dir>` also saves the PNGs. One test:
//! the interface language is global.

#[allow(dead_code)]
mod screens;

use apple2_config::machines::MachineStore;
use apple2_config::settings::Language;
use apple2_config::Settings;
use apple2_rust_shell::lang::{self, Lang};
use apple2_rust_shell::machines::builtin_name;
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
                }
            }

            let tag = format!("{lang_tag}-{t}");
            let mut host = Host::new([1280.0, 720.0], 1.0, theme);
            let mut m = Main::new(&store, &set);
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
