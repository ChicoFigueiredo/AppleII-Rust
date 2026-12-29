//! The five pages of the Settings dialog. Labels and order follow `Applewin.rc`.

use super::model::{self, ModelChoice};
use super::{Confirm, Page, SettingsDialog, Sub, AUX};
use crate::icons::{self, Icon};
use crate::theme::widgets::{
    badge, caption, checkbox, field, form_row, hint, icon_button, keycap, notice, radio, section,
    slider, Level,
};
use crate::theme::{font, palette, size, space};
use crate::ui::UiEvent;
use apple2_config::settings::{
    CloneKeyboard, DongleType, Joystick0Kind, Joystick1Kind, ThemeChoice, VideoType,
};
use apple2_config::CardType;
use egui::Ui;
use std::path::PathBuf;

/// "Video" drop-down (AppleWin `g_aVideoChoices`).
pub const VIDEO_TYPES: [(VideoType, &str); 9] = [
    (VideoType::MonoCustom, "Monochrome (Custom)"),
    (VideoType::ColorIdealized, "Color (Composite Idealized)"),
    (VideoType::ColorVideocardRgb, "Color (RGB Card/Monitor)"),
    (VideoType::ColorMonitorNtsc, "Color (Composite Monitor)"),
    (VideoType::ColorTv, "Color TV"),
    (VideoType::MonoTv, "B&W TV"),
    (VideoType::MonoAmber, "Monochrome (Amber)"),
    (VideoType::MonoGreen, "Monochrome (Green)"),
    (VideoType::MonoWhite, "Monochrome (White)"),
];

/// "Theme" drop-down of the interface.
pub const THEMES: [(ThemeChoice, &str); 3] = [
    (ThemeChoice::Dark, "Dark"),
    (ThemeChoice::Light, "Light"),
    (ThemeChoice::System, "Follow system"),
];

/// "Game I/O Connector" drop-down (PageAdvanced.cpp:48).
pub const DONGLES: [(DongleType, &str); 7] = [
    (DongleType::Empty, "Empty"),
    (DongleType::SdsSpeedStar, "SDS DataKey - SpeedStar"),
    (DongleType::Codewriter, "Cortechs Corp - CodeWriter"),
    (DongleType::Robocom500, "Robocom Ltd - Robo 500"),
    (DongleType::Robocom1000, "Robocom Ltd - Robo 1000"),
    (DongleType::Robocom1500, "Robocom Ltd - Robo 1500, CAD-2P"),
    (DongleType::HaydenCompiler, "Hayden - Applesoft Compiler"),
];

pub fn label_of<T: PartialEq + Copy>(items: &[(T, &'static str)], v: T) -> &'static str {
    items.iter().find(|(t, _)| *t == v).map_or("?", |(_, n)| *n)
}

/// Check boxes in two columns, each `(value, label)`.
fn check_columns<const N: usize>(ui: &mut Ui, checks: [(&mut bool, &str); N]) {
    ui.columns(2, |columns| {
        for (i, (value, label)) in checks.into_iter().enumerate() {
            let ui = &mut columns[i % 2];
            ui.spacing_mut().item_spacing.y = 0.0;
            checkbox(ui, value, label);
        }
    });
}

/// The marks of the speed slider under a rail of `width`.
fn speed_scale(ui: &mut Ui, width: f32) {
    let font = egui::FontId::monospace(font::LABEL);
    let color = palette(ui.visuals()).text_muted;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 14.0), egui::Sense::hover());
    let ends = ui.spacing().interact_size.y / 2.5;
    let rail = rect.x_range().shrink(ends);
    let span = (model::SPEED_MAX - model::SPEED_MIN) as f32;
    for (tenths, text) in [
        (model::SPEED_MIN, "0.5"),
        (10, "1.0"),
        (20, "2.0"),
        (30, "3.0"),
        (model::SPEED_MAX, "Fastest"),
    ] {
        let x = rail.min + rail.span() * (tenths - model::SPEED_MIN) as f32 / span;
        ui.painter().text(
            egui::pos2(x, rect.top()),
            egui::Align2::CENTER_TOP,
            text,
            font.clone(),
            color,
        );
    }
}

/// Controls that work only while `on`, and why.
fn only_if<R>(ui: &mut Ui, on: bool, why: &str, add: impl FnOnce(&mut Ui) -> R) {
    ui.add_enabled_ui(on, add)
        .response
        .on_disabled_hover_text(why);
}

/// Drop-down over `items`; true when the user picked something else.
pub fn combo<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: &str,
    items: &[(T, &'static str)],
    value: &mut T,
) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id)
        .selected_text(label_of(items, *value))
        .show_ui(ui, |ui| {
            for (t, name) in items {
                if ui.selectable_label(*value == *t, *name).clicked() && *value != *t {
                    *value = *t;
                    changed = true;
                }
            }
        });
    changed
}

pub fn browse_file(title: &str, filter: Option<(&str, &[&str])>) -> Option<PathBuf> {
    let mut d = rfd::FileDialog::new().set_title(title);
    if let Some((name, exts)) = filter {
        d = d.add_filter(name, exts);
    }
    d.pick_file()
}

pub fn browse_save(title: &str, file_name: &str) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(file_name)
        .save_file()
}

/// Room for the two buttons of a [`path_row`].
const BROWSE_AND_CLEAR: f32 = 226.0;

/// Path display + Browse... + clear. Returns true on change.
pub fn path_row(
    ui: &mut Ui,
    title: &str,
    path: &mut Option<PathBuf>,
    filter: Option<(&str, &[&str])>,
) -> bool {
    let mut changed = false;
    let mut text = path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    if ui
        .add(
            field(egui::TextEdit::singleline(&mut text))
                .desired_width((ui.available_width() - BROWSE_AND_CLEAR).max(120.0))
                .hint_text("(none)"),
        )
        .changed()
    {
        *path = (!text.is_empty()).then(|| PathBuf::from(&text));
        changed = true;
    }
    if icon_button(ui, Icon::Folder, "Browse...").clicked() {
        if let Some(p) = browse_file(title, filter) {
            *path = Some(p);
            changed = true;
        }
    }
    if path.is_some() && ui.button("Clear").clicked() {
        *path = None;
        changed = true;
    }
    changed
}

/// One slot: its name, the card in it, its options and whether that changes the machine.
struct SlotRow<'a> {
    label: &'a str,
    id: &'a str,
    choices: Option<Vec<CardType>>,
    current: CardType,
    changed: bool,
}

impl SlotRow<'_> {
    /// The card picked and whether the options were asked for.
    fn show(self, ui: &mut Ui) -> (Option<CardType>, bool) {
        ui.horizontal(|ui| {
            let height = ui.spacing().interact_size.y;
            ui.allocate_ui_with_layout(
                egui::vec2(72.0, height),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.set_min_width(72.0);
                    let p = palette(ui.visuals());
                    let color = if self.changed { p.warn } else { p.text_muted };
                    ui.label(egui::RichText::new(self.label).monospace().color(color));
                },
            );
            let enabled = self.choices.is_some();
            let items: Vec<(CardType, &'static str)> = self
                .choices
                .unwrap_or_else(|| vec![self.current])
                .into_iter()
                .map(|c| (c, model::card_name(c)))
                .collect();
            let mut card = self.current;
            ui.spacing_mut().combo_width = 240.0;
            let picked = ui
                .add_enabled_ui(enabled, |ui| combo(ui, self.id, &items, &mut card))
                .inner;
            let options = ui
                .add_enabled_ui(enabled && model::has_options(self.current), |ui| {
                    icon_button(ui, Icon::Setup, "Options...")
                })
                .inner
                .on_disabled_hover_text("This card has no options.")
                .clicked();
            if self.changed {
                badge(ui, "Changed");
            }
            (picked.then_some(card), options)
        })
        .inner
    }
}

impl SettingsDialog {
    pub(super) fn draw_page(
        &mut self,
        ui: &mut Ui,
        integer_scale: &mut bool,
        ev: &mut Vec<UiEvent>,
    ) {
        match self.page {
            Page::Configuration => self.page_configuration(ui, integer_scale, ev),
            Page::Input => self.page_input(ui, ev),
            Page::Sound => self.page_sound(ui, ev),
            Page::Slots => self.page_slots(ui),
            Page::Advanced => self.page_advanced(ui, ev),
        }
    }

    fn volume_slider(&mut self, ui: &mut Ui, ev: &mut Vec<UiEvent>) {
        let mut pos = model::volume_to_slider(self.draft.sound.master_volume);
        let volume = egui::Slider::new(&mut pos, 0..=model::VOLUME_MAX).show_value(false);
        ui.spacing_mut().slider_width = ui.available_width();
        if slider(ui, volume).changed() {
            self.draft.sound.master_volume = model::slider_to_volume(pos);
            ev.push(UiEvent::Volume(self.draft.sound.master_volume));
        }
    }

    // ---- Configuration -------------------------------------------------------------------

    fn page_configuration(&mut self, ui: &mut Ui, integer_scale: &mut bool, ev: &mut Vec<UiEvent>) {
        form_row(ui, "Model:", |ui| {
            let mut choice = ModelChoice::of(self.draft.machine.model);
            let items: Vec<(ModelChoice, &'static str)> =
                ModelChoice::ALL.iter().map(|c| (*c, c.label())).collect();
            if combo(ui, "model", &items, &mut choice) {
                let m = model::model_for_choice(choice, self.draft.machine.model);
                model::set_model(&mut self.draft, m);
            }
            checkbox(ui, &mut self.draft.misc.confirm_reboot, "Confirm reboot");
        });
        form_row(ui, "Master volume", |ui| {
            self.volume_slider(ui, ev);
        });

        section(ui, "Video", |ui| {
            form_row(ui, "Mode:", |ui| {
                combo(ui, "videotype", &VIDEO_TYPES, &mut self.draft.video.mode);
            });
            let mono = self.draft.video.mode == VideoType::MonoCustom;
            only_if(ui, mono, "Only for Monochrome (Custom).", |ui| {
                form_row(ui, "Monochrome color...", |ui| {
                    let mut c = model::rgb_to_array(self.draft.video.monochrome_rgb);
                    if ui.color_edit_button_srgb(&mut c).changed() {
                        self.draft.video.monochrome_rgb = model::array_to_rgb(c);
                    }
                });
            });
            use apple2_config::settings::RefreshRate;
            let was = self.draft.machine.refresh_rate == RefreshRate::Hz50;
            let mut hz50 = was;
            let video = &mut self.draft.video;
            check_columns(
                ui,
                [
                    (&mut video.half_scanlines, "50% scan lines"),
                    (&mut video.vertical_blend, "Vertical blend"),
                    (&mut hz50, "50Hz video"),
                    (
                        &mut video.show_disk_leds,
                        "Show Disk II status in the toolbar",
                    ),
                ],
            );
            checkbox(
                ui,
                &mut video.fullscreen_show_subunit_status,
                "Full-screen: show drive/keyboard status",
            );
            if hz50 != was {
                self.draft.machine.refresh_rate = if hz50 {
                    RefreshRate::Hz50
                } else {
                    RefreshRate::Hz60
                };
            }
        });

        section(ui, "Window and full screen", |ui| {
            form_row(ui, "Window scale", |ui| {
                // the number takes the rest of the row
                ui.spacing_mut().slider_width = ui.available_width() - 56.0;
                slider(
                    ui,
                    egui::Slider::new(&mut self.draft.video.window_scale, 1..=4),
                );
            });
            let video = &mut self.draft.video;
            check_columns(
                ui,
                [
                    (integer_scale, "Integer scaling"),
                    (&mut video.fullscreen, "Start in full-screen mode"),
                    (
                        &mut video.fullscreen_best_resolution,
                        "Full-screen: best resolution",
                    ),
                    (&mut video.multi_monitor, "Full-screen across all monitors"),
                    (
                        &mut video.alt_enter_toggles_fullscreen,
                        "Alt+Enter toggles full-screen",
                    ),
                ],
            );
        });

        section(ui, "Emulation Speed Control", |ui| {
            checkbox(
                ui,
                &mut self.draft.storage.enhance_disk_speed,
                "Enhanced floppy disk access speed (all drives)",
            );
            checkbox(
                ui,
                &mut self.draft.keyboard.scroll_lock_toggle,
                "Scroll Lock acts as toggle for full-speed CPU",
            );
            radio(
                ui,
                &mut self.speed.authentic,
                true,
                "Use authentic machine speed",
            );
            radio(
                ui,
                &mut self.speed.authentic,
                false,
                "Select custom speed (in MHz)",
            );
            let width = ui.available_width() - 96.0;
            only_if(ui, !self.speed.authentic, "Only at a custom speed.", |ui| {
                ui.spacing_mut().slider_width = width;
                slider(
                    ui,
                    egui::Slider::new(&mut self.speed.custom, model::SPEED_MIN..=model::SPEED_MAX)
                        .custom_formatter(|v, _| model::speed_label(v as u32))
                        .custom_parser(|s| {
                            s.trim()
                                .trim_end_matches("MHz")
                                .trim()
                                .parse::<f64>()
                                .ok()
                                .map(|v| v * 10.0)
                        }),
                );
            });
            speed_scale(ui, width);
        });

        section(ui, "Interface", |ui| {
            form_row(ui, "Theme:", |ui| {
                combo(ui, "theme", &THEMES, &mut self.draft.ui.theme);
            });
        });

        if ui.button("Reset all to default").clicked() {
            self.confirm = Some(Confirm::ResetAll);
        }
    }

    // ---- Input ---------------------------------------------------------------------------

    fn page_input(&mut self, ui: &mut Ui, ev: &mut Vec<UiEvent>) {
        let mouse_card = model::has_mouse_card(&self.draft);
        section(ui, "Joystick Control", |ui| {
            let j0: Vec<(Joystick0Kind, &'static str)> =
                model::joystick0_choices(self.draft.joystick.joystick1, mouse_card)
                    .into_iter()
                    .map(|k| (k, model::joystick0_label(k)))
                    .collect();
            let j1: Vec<(Joystick1Kind, &'static str)> =
                model::joystick1_choices(self.draft.joystick.joystick0, mouse_card)
                    .into_iter()
                    .map(|k| (k, model::joystick1_label(k)))
                    .collect();
            form_row(ui, "Joystick 1:", |ui| {
                combo(ui, "joy0", &j0, &mut self.draft.joystick.joystick0);
            });
            form_row(ui, "Joystick 2:", |ui| {
                combo(ui, "joy1", &j1, &mut self.draft.joystick.joystick1);
            });
            form_row(ui, "X-trim:", |ui| {
                ui.add(egui::DragValue::new(&mut self.draft.joystick.pdl_x_trim).range(-128..=127));
                ui.label("Y-trim:");
                ui.add(egui::DragValue::new(&mut self.draft.joystick.pdl_y_trim).range(-128..=127));
            });
            let cursors = model::cursor_control_enabled(&self.draft);
            let centering = model::centering_enabled(&self.draft);
            let joystick = &mut self.draft.joystick;
            let mut autofire = model::autofire_all(joystick.autofire);
            ui.horizontal_top(|ui| {
                // the longest label is in the first column
                let width = ui.available_width() * 0.55;
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.vertical(|ui| {
                    ui.set_width(width - ui.spacing().item_spacing.x);
                    let why = "Only when a joystick uses the cursor keys.";
                    only_if(ui, cursors, why, |ui| {
                        checkbox(
                            ui,
                            &mut joystick.cursor_control,
                            "Allow cursor keys to be read from keyboard",
                        )
                    });
                    checkbox(ui, &mut autofire, "Auto-fire (all 3 buttons)");
                    checkbox(ui, &mut joystick.shift_key_mod, "SHIFT key mod");
                });
                ui.vertical(|ui| {
                    checkbox(ui, &mut joystick.swap_buttons, "Swap 0/1");
                    let why = "Only when a joystick uses the keyboard.";
                    only_if(ui, centering, why, |ui| {
                        checkbox(ui, &mut joystick.centering, "Keyboard auto-centering")
                    });
                    checkbox(
                        ui,
                        &mut joystick.hook_alt_keys,
                        "Alt keys are joystick buttons 0 and 1",
                    );
                });
            });
            if autofire != model::autofire_all(self.draft.joystick.autofire) {
                model::set_autofire_all(&mut self.draft, autofire);
            }
        });
        section(ui, "Keyboard", |ui| {
            let keyboard = &mut self.draft.keyboard;
            check_columns(
                ui,
                [
                    (&mut keyboard.caps_lock, "Caps Lock on at start"),
                    (&mut keyboard.altgr_sends_char, "AltGr sends characters"),
                ],
            );
            let clone = self.draft.machine.model.is_clone();
            only_if(ui, clone, "Only for clone models.", |ui| {
                form_row(ui, "Pravets / TK3000 keyboard:", |ui| {
                    let items = [
                        (CloneKeyboard::Auto, "Automatic"),
                        (CloneKeyboard::Latin, "Latin"),
                        (CloneKeyboard::Cyrillic, "Cyrillic"),
                    ];
                    combo(
                        ui,
                        "clonekbd",
                        &items,
                        &mut self.draft.keyboard.clone_layout,
                    );
                });
            });
        });
        section(ui, "Clipboard", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Paste from clipboard").clicked() {
                    ev.push(UiEvent::Paste);
                }
                hint(ui, "(Shift+Insert during emulation)");
            });
        });
    }

    // ---- Sound ---------------------------------------------------------------------------

    fn page_sound(&mut self, ui: &mut Ui, ev: &mut Vec<UiEvent>) {
        section(ui, "Output", |ui| {
            form_row(ui, "Speaker / master volume", |ui| {
                self.volume_slider(ui, ev);
            });
            checkbox(ui, &mut self.draft.sound.disable_sound, "Disable all sound");
            checkbox(
                ui,
                &mut self.draft.sound.disable_mockingboard,
                "Disable Mockingboard, Phasor, MegaAudio and SD Music output",
            );
            checkbox(
                ui,
                &mut self.draft.sound.enable_speech,
                "Enable speech (SSI263 / SC-01) output",
            );
        });
        notice(ui, Level::Info, "Sound cards are chosen on the Slots page (Mockingboard C, Phasor, SAM). Their chips are set with the \"Options...\" button.");
    }

    // ---- Slots ---------------------------------------------------------------------------

    fn page_slots(&mut self, ui: &mut Ui) {
        let m = self.draft.machine.model;
        let changes = model::restart_reasons(&self.original, &self.draft).len();
        ui.horizontal(|ui| {
            caption(ui, "Slots");
            if changes > 0 {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let warn = palette(ui.visuals()).warn;
                    let text = format!("{changes} change(s) restart the machine when applied");
                    ui.label(egui::RichText::new(text).small().color(warn));
                    if let Some(i) = icons::image(ui.ctx(), Icon::DlgWarning, size::SMALL_ICON) {
                        ui.add(i.tint(warn));
                    }
                });
            }
        });
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for slot in 0..8 {
                let types = model::current_types(&self.draft);
                let (picked, options) = SlotRow {
                    label: &format!("SLOT {slot}"),
                    id: &format!("slot{slot}"),
                    choices: model::slot_choices(slot, m, &types),
                    current: types[slot],
                    changed: self.draft.slots.0[slot] != self.original.slots.0[slot],
                }
                .show(ui);
                if let Some(card) = picked {
                    model::set_slot_card(&mut self.draft, slot, card);
                }
                if options {
                    self.open_sub(slot);
                }
            }
            let choices = model::aux_choices(m);
            let current = if choices.is_some() {
                self.draft.aux.card.card_type()
            } else {
                CardType::Empty
            };
            let (picked, options) = SlotRow {
                label: "SLOT AUX",
                id: "slotaux",
                choices,
                current,
                changed: self.draft.aux.card != self.original.aux.card,
            }
            .show(ui);
            if let Some(card) = picked {
                model::set_aux_card(&mut self.draft, card);
            }
            if options {
                self.open_sub(AUX);
            }
        });
        if ui.button("Reset to default").clicked() {
            self.confirm = Some(Confirm::ResetSlots);
        }
        hint(ui, "Changing cards, the model, the CPU or the video refresh rate restarts the emulator when applied.");
    }

    pub(super) fn open_sub(&mut self, slot: usize) {
        let spec = if slot == AUX {
            self.draft.aux.card.clone()
        } else {
            self.draft.slots.0[slot].clone()
        };
        self.hosts();
        self.sub = Some(Sub {
            slot,
            ssc: model::SscForm::from_spec(&spec),
            backup: spec,
        });
    }

    // ---- Advanced ------------------------------------------------------------------------

    fn page_advanced(&mut self, ui: &mut Ui, ev: &mut Vec<UiEvent>) {
        section(ui, "Save State", |ui| {
            ui.label("Filename:");
            ui.horizontal(|ui| {
                path_row(
                    ui,
                    "Save state file",
                    &mut self.draft.storage.savestate_filename,
                    Some(("Save states", &["star", "aws.yaml", "yaml", "json"])),
                );
            });
            checkbox(
                ui,
                &mut self.draft.storage.save_state_on_exit,
                "Save state on exit",
            );
            ui.horizontal(|ui| {
                if icon_button(ui, Icon::SaveState, "Save state").clicked() {
                    self.state_action(crate::actions::Action::SaveState, ev);
                }
                keycap(ui, "F11").on_hover_text("F11 during emulation");
                ui.add_space(space::LG);
                if icon_button(ui, Icon::LoadState, "Load state").clicked() {
                    self.state_action(crate::actions::Action::LoadState, ev);
                }
                keycap(ui, "F12").on_hover_text("F12 during emulation");
            });
        });
        section(ui, "Machine", |ui| self.machine_options(ui));
        section(ui, "Tools", |ui| {
            form_row(ui, "CiderPress path:", |ui| {
                let path = &mut self.draft.storage.ciderpress_path;
                path_row(ui, "CiderPress", path, None);
            });
            self.tool_buttons(ui, ev);
        });
        section(ui, "Files", |ui| self.file_options(ui));
    }

    fn machine_options(&mut self, ui: &mut Ui) {
        let model_now = self.draft.machine.model;
        only_if(ui, model_now.is_clone(), "Only for clone models.", |ui| {
            form_row(ui, "Clone:", |ui| {
                let mut cur = model_now;
                let items: Vec<(apple2_core::Model, &'static str)> = model::CLONES.to_vec();
                if combo(ui, "clone", &items, &mut cur) {
                    model::set_model(&mut self.draft, cur);
                }
            });
        });
        let ii = matches!(
            model_now,
            apple2_core::Model::Apple2 | apple2_core::Model::Apple2Plus
        );
        only_if(ui, ii, "Apple ][ and ][+ only.", |ui| {
            checkbox(
                ui,
                &mut self.draft.machine.freeze_f8_rom,
                "The Freeze's non-autostart F8 rom (Apple ][ or ][+ only)",
            )
        });
        form_row(ui, "Game I/O connector:", |ui| {
            combo(ui, "gameio", &DONGLES, &mut self.draft.joystick.dongle);
        });
        checkbox(ui, &mut self.draft.machine.no_slot_clock, "No-Slot clock");
    }

    fn tool_buttons(&mut self, ui: &mut Ui, ev: &mut Vec<UiEvent>) {
        ui.horizontal(|ui| {
            if ui
                .button("Benchmark emulator")
                .on_hover_text(
                    "Measures video FPS and CPU speed for about 7 seconds on a machine of its own",
                )
                .clicked()
            {
                ev.push(UiEvent::Benchmark);
            }
            if ui
                .button("Import AppleWin settings...")
                .on_hover_text(
                    "Reads an AppleWin .reg export or .ini file into this form; press OK to apply",
                )
                .clicked()
            {
                self.import_settings();
            }
        });
        if !self.import_note.is_empty() {
            notice(ui, Level::Info, &self.import_note);
        }
    }

    fn file_options(&mut self, ui: &mut Ui) {
        ui.collapsing("Custom ROMs", |ui| {
            let rom = Some(("ROM images", &["rom", "bin"][..]));
            form_row(ui, "System ROM (16K or 12K):", |ui| {
                path_row(ui, "System ROM", &mut self.draft.machine.custom_rom, rom);
            });
            // `[roms]` entry of the selected model: used when no `-rom` file is set above.
            let m = self.draft.machine.model;
            if let Some(entry) = self.draft.roms.system_for_mut(m) {
                let size = m.system_rom().map_or(0, |r| r.len() / 1024);
                form_row(ui, &format!("System ROM for this model ({size}K):"), |ui| {
                    path_row(ui, "System ROM for this model", entry, rom);
                });
            }
            form_row(ui, "F8 ROM (2K):", |ui| {
                path_row(ui, "F8 ROM", &mut self.draft.machine.custom_f8_rom, rom);
            });
            form_row(ui, "Video ROM:", |ui| {
                path_row(ui, "Video ROM", &mut self.draft.machine.video_rom, rom);
            });
            form_row(ui, "Boot sector:", |ui| {
                path_row(ui, "Boot sector", &mut self.draft.machine.boot_sector, None);
            });
            form_row(ui, "Memory power-on pattern:", |ui| {
                ui.add(
                    egui::DragValue::new(&mut self.draft.machine.memory_clear_type).range(0..=7),
                );
            });
            hint(
                ui,
                "ROM and pattern changes restart the emulator when applied.",
            );
        });
        ui.collapsing("New disk images", |ui| {
            ui.label("Files copied onto new ProDOS disks:");
            checkbox(
                ui,
                &mut self.draft.storage.new_disk_copy_bitsy_boot,
                "BITSY.BOOT",
            );
            checkbox(
                ui,
                &mut self.draft.storage.new_disk_copy_bitsy_bye,
                "QUIT.SYSTEM (Bitsy Bye)",
            );
            checkbox(
                ui,
                &mut self.draft.storage.new_disk_copy_basic,
                "BASIC.SYSTEM",
            );
            checkbox(ui, &mut self.draft.storage.new_disk_copy_prodos, "PRODOS");
        });
    }

    /// Save/Load State buttons: AppleWin drops pending hardware changes and runs the action, using the
    /// file name typed here. Only the file name is applied.
    /// "Import AppleWin settings...": loads the file into the draft; OK / Apply then decide
    /// between a live apply and the restart prompt like for any other edit.
    fn import_settings(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Import AppleWin settings")
            .add_filter("AppleWin settings", &["reg", "ini"])
            .pick_file()
        else {
            return;
        };
        self.import_note = match model::import_applewin_file(&path, &self.draft) {
            Ok(s) => {
                self.draft = s;
                self.speed = model::SpeedForm::from_settings(&self.draft);
                format!("Imported {} - press OK or Apply to use it", path.display())
            }
            Err(e) => format!("Cannot import: {e}"),
        };
    }

    fn state_action(&mut self, action: crate::actions::Action, ev: &mut Vec<UiEvent>) {
        let mut s = self.original.clone();
        if s.storage.savestate_filename != self.draft.storage.savestate_filename {
            // A file typed here is what the dialog must preselect.
            s.storage.savestate_last = self.draft.storage.savestate_filename.clone();
        }
        s.storage.savestate_filename = self.draft.storage.savestate_filename.clone();
        ev.push(UiEvent::ApplyLive(Box::new(s.clone())));
        self.original = s;
        ev.push(UiEvent::Action(action));
        self.open = false;
    }
}
