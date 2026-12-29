//! AppleWin's Settings property sheet (F8) in egui.
//!
//! Pages follow `Applewin.rc`: Configuration, Input, Slots and Advanced, plus a Sound page for
//! the sound switches that AppleWin only has on its command line. Card "..." buttons open the
//! per-card option dialogs (`options`). The dialog edits a draft [`Settings`]; OK/Apply decide
//! between a live apply and a restart (with AppleWin's "The emulator needs to restart" prompt)
//! using [`model::restart_reasons`]. Logic lives in [`model`] and is tested without egui.

pub mod model;
mod options;
mod pages;

use crate::actions::Action;
use crate::icons::Icon;
use crate::lang;
use crate::theme::widgets::{data_block, list_item, Answer, ButtonKind, Dialog, Tone};
use crate::theme::{palette, size, space};
use crate::ui::UiEvent;
use apple2_config::Settings;
use egui::Context;
use model::{Problem, SpeedForm};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Configuration,
    Input,
    Sound,
    Slots,
    Advanced,
}

impl Page {
    pub const ALL: [Page; 5] = [
        Page::Configuration,
        Page::Input,
        Page::Sound,
        Page::Slots,
        Page::Advanced,
    ];

    /// The title shown, in the language in use.
    pub fn title(self) -> &'static str {
        let t = lang::current();
        match self {
            Page::Configuration => t.page_configuration(),
            Page::Input => t.page_input(),
            Page::Sound => t.page_sound(),
            Page::Slots => t.page_slots(),
            Page::Advanced => t.page_advanced(),
        }
    }

    /// The English name: identifies the page (command line, egui ids), never translated.
    pub fn name(self) -> &'static str {
        match self {
            Page::Configuration => "Configuration",
            Page::Input => "Input",
            Page::Sound => "Sound",
            Page::Slots => "Slots",
            Page::Advanced => "Advanced",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Configuration => Icon::PageConfiguration,
            Page::Input => Icon::PageInput,
            Page::Sound => Icon::PageSound,
            Page::Slots => Icon::PageSlots,
            Page::Advanced => Icon::PageAdvanced,
        }
    }
}

/// What pressing OK/Apply leads to.
#[derive(Debug, PartialEq)]
pub enum ApplyPlan {
    /// Blocking errors; nothing is applied.
    Invalid(Vec<Problem>),
    /// Nothing that needs a restart changed.
    Live(Box<Settings>),
    /// Hardware changed: ask first (AppleWin's `HardwareConfigChanged` + `IsOkToRestart`).
    Restart {
        reasons: Vec<String>,
        settings: Box<Settings>,
    },
}

/// Modal questions the dialog asks.
#[derive(Debug)]
enum Confirm {
    Restart {
        reasons: Vec<String>,
        settings: Box<Settings>,
        close: bool,
    },
    ResetAll,
    ResetSlots,
}

/// A card options sub-dialog; edits the draft in place and restores `backup` on Cancel.
struct Sub {
    /// 0-7, or `AUX`.
    slot: usize,
    backup: apple2_config::SlotCardSpec,
    ssc: Option<model::SscForm>,
}

pub const AUX: usize = 8;

/// Host lists for the SSC serial port and Uthernet interface drop-downs.
#[derive(Clone, Debug, Default)]
pub struct HostLists {
    pub serial_ports: Vec<String>,
    /// (name, description)
    pub interfaces: Vec<(String, String)>,
}

impl HostLists {
    pub fn scan() -> Self {
        HostLists {
            serial_ports: scan_serial_ports(),
            interfaces: scan_interfaces(),
        }
    }
}

/// Serial ports for the SSC drop-down: the `serialport` crate's list (when built in) plus the
/// per-OS heuristic scan, see `apple2_hostio::serial::list_serial_ports` (AUD-P-031).
fn scan_serial_ports() -> Vec<String> {
    apple2_hostio::serial::list_serial_ports()
}

/// Interfaces for the Uthernet drop-down with their description: libpcap/Npcap's with the `pcap`
/// feature, else the OS's own list, see `apple2_hostio::interfaces::list_interfaces` (AUD-P-032).
fn scan_interfaces() -> Vec<(String, String)> {
    apple2_hostio::interfaces::list_interfaces()
}

/// "Save state first..." of the restart question.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SaveFirst {
    #[default]
    No,
    Asked,
    /// The state is in the file: restart.
    Saved,
}

impl SaveFirst {
    /// The outcome of a save.
    pub(crate) fn finished(&mut self, saved: bool) {
        if *self == SaveFirst::Asked {
            *self = if saved {
                SaveFirst::Saved
            } else {
                SaveFirst::No
            };
        }
    }

    /// The answer of a restart question whose button 0 is "Save state first..." and whose last is
    /// `restart`: it stays open while the state is being saved, and goes on once it is.
    pub(crate) fn settle(
        &mut self,
        answer: Answer,
        restart: usize,
        ev: &mut Vec<UiEvent>,
    ) -> Answer {
        let answer = match std::mem::take(self) {
            SaveFirst::Saved => Answer::Button(restart),
            SaveFirst::Asked if answer == Answer::Open => {
                *self = SaveFirst::Asked;
                answer
            }
            _ => answer,
        };
        if answer == Answer::Button(0) {
            *self = SaveFirst::Asked;
            ev.push(UiEvent::Action(Action::SaveState));
            return Answer::Open;
        }
        answer
    }
}

pub struct SettingsDialog {
    pub open: bool,
    /// What is applied now; the baseline for restart detection.
    original: Settings,
    pub draft: Settings,
    page: Page,
    speed: SpeedForm,
    sub: Option<Sub>,
    confirm: Option<Confirm>,
    save_first: SaveFirst,
    errors: Vec<String>,
    hosts: Option<HostLists>,
    /// Result of the last "Import AppleWin settings...".
    import_note: String,
}

impl SettingsDialog {
    pub fn new(settings: &Settings) -> Self {
        SettingsDialog {
            open: false,
            original: settings.clone(),
            draft: settings.clone(),
            page: Page::Configuration,
            speed: SpeedForm::from_settings(settings),
            sub: None,
            confirm: None,
            save_first: SaveFirst::No,
            errors: Vec::new(),
            hosts: None,
            import_note: String::new(),
        }
    }

    /// F8: opens with the applied settings, or closes (Cancel).
    pub fn toggle(&mut self, settings: &Settings) {
        if self.open {
            self.open = false;
        } else {
            self.open_with(settings);
        }
    }

    pub fn open_with(&mut self, settings: &Settings) {
        self.original = settings.clone();
        self.draft = settings.clone();
        self.speed = SpeedForm::from_settings(settings);
        self.sub = None;
        self.confirm = None;
        self.save_first = SaveFirst::No;
        self.errors.clear();
        self.import_note.clear();
        self.open = true;
    }

    /// Opens straight on a page / card dialog: `"slots"`, `"slots:2"` (options of slot 2, `aux` for the
    /// aux slot). Used by `APPLE2_RUST_OPEN_DIALOG` to take screenshots of every dialog.
    pub fn open_at(&mut self, settings: &Settings, spec: &str) {
        self.open_with(settings);
        let (page, slot) = spec.split_once(':').unwrap_or((spec, ""));
        if let Some(p) = Page::ALL
            .iter()
            .find(|p| p.name().eq_ignore_ascii_case(page))
        {
            self.page = *p;
        }
        match slot {
            "" => {}
            "aux" => self.open_sub(AUX),
            n => {
                if let Some(n) = n.parse::<usize>().ok().filter(|n| *n < 8) {
                    self.open_sub(n);
                }
            }
        }
    }

    fn turn_page(&mut self, by: usize) {
        let at = Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0);
        self.page = Page::ALL[(at + by) % Page::ALL.len()];
    }

    pub fn set_page(&mut self, page: Page) {
        self.page = page;
    }

    /// The settings the form currently describes, repaired (`normalize`) and with the speed form applied.
    pub fn current(&self) -> Settings {
        let mut s = self.draft.clone();
        self.speed.apply(&mut s);
        model::normalize(&mut s);
        s
    }

    /// Decides what OK/Apply does with the current form.
    pub fn plan(&self) -> ApplyPlan {
        let s = self.current();
        let problems = model::validate(&s);
        if !problems.is_empty() {
            return ApplyPlan::Invalid(problems);
        }
        let reasons = model::restart_reasons(&self.original, &s);
        if reasons.is_empty() {
            ApplyPlan::Live(Box::new(s))
        } else {
            ApplyPlan::Restart {
                reasons,
                settings: Box::new(s),
            }
        }
    }

    /// The applied settings are now `s` (so the next Apply compares against it).
    pub fn committed(&mut self, s: &Settings) {
        self.original = s.clone();
        self.draft = s.clone();
        self.speed = SpeedForm::from_settings(s);
    }

    /// Runs OK/Apply: emits the events, or opens the restart prompt / error list.
    fn do_apply(&mut self, close: bool, ev: &mut Vec<UiEvent>) {
        match self.plan() {
            ApplyPlan::Invalid(p) => self.errors = p.into_iter().map(|p| p.message).collect(),
            ApplyPlan::Live(s) => {
                self.errors.clear();
                ev.push(UiEvent::ApplyLive(s.clone()));
                self.committed(&s);
                self.open &= !close;
            }
            ApplyPlan::Restart { reasons, settings } => {
                self.errors.clear();
                self.confirm = Some(Confirm::Restart {
                    reasons,
                    settings,
                    close,
                });
            }
        }
    }

    /// Draws the dialog (and its sub-dialogs); pushes the resulting events.
    pub fn show(&mut self, ctx: &Context, integer_scale: &mut bool, ev: &mut Vec<UiEvent>) {
        if !self.open {
            return;
        }
        let t = lang::current();
        let buttons = [
            (ButtonKind::Secondary, t.apply()),
            (ButtonKind::Secondary, t.cancel()),
            (ButtonKind::Primary, t.ok_button()),
        ];
        let errors = self.errors.clone();
        let answer = Dialog::new(t.settings_title(), &buttons)
            .id("settings")
            .fixed(size::SETTINGS)
            .left(1)
            .errors(&errors)
            .show(ctx, |ui| {
                egui::SidePanel::left("settings-pages")
                    .exact_width(size::NAV_WIDTH)
                    .resizable(false)
                    .frame(egui::Frame::new().fill(palette(ui.visuals()).rail))
                    .show_inside(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.add_space(space::SM);
                        for p in Page::ALL {
                            let on = self.page == p;
                            if list_item(ui, on, Some(p.icon()), p.title(), "").clicked() {
                                self.page = p;
                            }
                        }
                    });
                egui::CentralPanel::default()
                    .frame(egui::Frame::new())
                    .show_inside(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt(self.page.name())
                            .auto_shrink(false)
                            .show(ui, |ui| {
                                egui::Frame::new().inner_margin(space::LG).show(ui, |ui| {
                                    self.draw_page(ui, integer_scale, ev);
                                });
                            });
                    });
            });
        if self.sub.is_none() && self.confirm.is_none() {
            use egui::{Key, Modifiers};
            let turn = |m, k| ctx.input_mut(|i| i.consume_key(m, k));
            if turn(Modifiers::CTRL | Modifiers::SHIFT, Key::Tab) {
                self.turn_page(Page::ALL.len() - 1);
            } else if turn(Modifiers::CTRL, Key::Tab) {
                self.turn_page(1);
            }
        }
        match answer {
            Answer::Open => {}
            Answer::Button(0) => self.do_apply(false, ev),
            Answer::Button(2) => self.do_apply(true, ev),
            Answer::Button(_) | Answer::Dismissed => self.open = false,
        }
        self.draw_sub(ctx);
        self.draw_confirm(ctx, ev);
    }

    /// A state was saved or loaded while the dialog was open: applying it must not put the
    /// previous state file back.
    pub fn state_used(&mut self, now: &Settings) {
        let current = &now.storage.savestate_filename;
        let changed = self.original.storage.savestate_filename != *current;
        let pending = match &mut self.confirm {
            Some(Confirm::Restart { settings, .. }) => Some(&mut **settings),
            _ => None,
        };
        for s in [Some(&mut self.original), Some(&mut self.draft), pending]
            .into_iter()
            .flatten()
        {
            s.storage.savestate_last = now.storage.savestate_last.clone();
            if changed {
                s.storage.savestate_filename = current.clone();
            }
        }
    }

    /// The outcome of a save. The restart that waits for it goes on only if the file was written.
    pub fn save_finished(&mut self, saved: bool) {
        self.save_first.finished(saved);
    }

    fn draw_confirm(&mut self, ctx: &Context, ev: &mut Vec<UiEvent>) {
        let Some(c) = &self.confirm else { return };
        let t = lang::current();
        let (id, title, action, text) = match c {
            Confirm::Restart { .. } => (
                "confirm-restart",
                t.switch_title(),
                t.restart(),
                t.restart_intro(),
            ),
            Confirm::ResetAll => (
                "confirm-reset-all",
                t.reset_all_title(),
                t.reset_button(),
                t.reset_all_text(),
            ),
            Confirm::ResetSlots => (
                "confirm-reset-slots",
                t.reset_slots_title(),
                t.reset_button(),
                t.reset_slots_text(),
            ),
        };
        let buttons = [
            (ButtonKind::Secondary, t.save_state_first()),
            (ButtonKind::Secondary, t.cancel()),
            (ButtonKind::Primary, action),
        ];
        // Only a restart loses the running machine.
        let restart = matches!(c, Confirm::Restart { .. });
        let first = usize::from(!restart);
        let icon = Some((Icon::DlgWarning, Tone::Warning));
        let answer = Dialog::question(title, icon, &buttons[first..])
            .id(id)
            .left(1 - first)
            .show(ctx, |ui| {
                ui.label(text);
                if let Confirm::Restart { reasons, .. } = c {
                    data_block(ui, &reasons.join("\n"));
                    ui.label(t.restart_outro());
                }
                if !matches!(c, Confirm::ResetSlots) {
                    ui.label(t.sure_question());
                }
            });
        let answer = match answer {
            Answer::Button(i) => Answer::Button(i + first),
            other => other,
        };
        let answer = if restart {
            self.save_first.settle(answer, 2, ev)
        } else {
            answer
        };
        match answer {
            // The question stays until the state is saved.
            Answer::Open => {}
            Answer::Button(1) | Answer::Dismissed => self.confirm = None,
            Answer::Button(_) => match self.confirm.take() {
                Some(Confirm::Restart {
                    settings, close, ..
                }) => {
                    ev.push(UiEvent::Apply(settings.clone()));
                    self.committed(&settings);
                    self.open &= !close;
                }
                Some(Confirm::ResetAll) => {
                    let keep_pos = self.draft.video.window_pos;
                    self.draft = Settings::default();
                    self.draft.video.window_pos = keep_pos;
                    self.speed = SpeedForm::from_settings(&self.draft);
                }
                Some(Confirm::ResetSlots) => model::reset_slots_to_default(&mut self.draft),
                None => {}
            },
        }
    }

    fn hosts(&mut self) -> &HostLists {
        self.hosts.get_or_insert_with(HostLists::scan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apple2_config::{CardType, SlotCardSpec};
    use apple2_core::Model;

    fn dlg() -> SettingsDialog {
        let mut d = SettingsDialog::new(&Settings::default());
        d.open_with(&Settings::default());
        d
    }

    #[test]
    fn untouched_form_is_a_live_apply_of_the_same_settings() {
        let d = dlg();
        match d.plan() {
            ApplyPlan::Live(s) => assert_eq!(*s, Settings::default()),
            p => panic!("{p:?}"),
        }
    }

    #[test]
    fn a_state_saved_from_the_restart_question_is_not_forgotten() {
        let mut d = dlg();
        d.draft.machine.no_slot_clock ^= true;
        d.do_apply(true, &mut Vec::new());
        let mut now = Settings::default();
        now.storage.savestate_last = Some("a.star".into());
        d.state_used(&now);
        let Some(Confirm::Restart { settings, .. }) = &d.confirm else {
            panic!("no question");
        };
        assert_eq!(settings.storage.savestate_last, now.storage.savestate_last);
        assert_eq!(d.draft.storage, now.storage);
    }

    #[test]
    fn video_and_input_edits_apply_live() {
        let mut d = dlg();
        d.draft.video.vertical_blend = true;
        d.draft.joystick.pdl_x_trim = -5;
        d.draft.sound.master_volume = 12;
        d.speed = SpeedForm {
            authentic: false,
            custom: 25,
        };
        match d.plan() {
            ApplyPlan::Live(s) => {
                assert!(s.video.vertical_blend);
                assert_eq!(s.joystick.pdl_x_trim, -5);
                assert_eq!(s.machine.speed, 25);
            }
            p => panic!("{p:?}"),
        }
    }

    #[test]
    fn card_change_asks_for_restart_with_reason() {
        let mut d = dlg();
        d.draft.slots.0[5] = SlotCardSpec::new(CardType::Phasor);
        match d.plan() {
            ApplyPlan::Restart { reasons, settings } => {
                assert!(reasons
                    .iter()
                    .any(|r| r.contains("Slot 5") && r.contains("Phasor")));
                assert_eq!(settings.slot(5).card_type(), CardType::Phasor);
            }
            p => panic!("{p:?}"),
        }
    }

    #[test]
    fn invalid_form_is_blocked() {
        let mut d = dlg();
        d.draft.slots.0[3] = SlotCardSpec::new(CardType::Ssc); // second SSC
        assert!(matches!(d.plan(), ApplyPlan::Invalid(_)));
    }

    #[test]
    fn model_change_via_form_resets_slot0_and_needs_restart() {
        let mut d = dlg();
        model::set_model(&mut d.draft, Model::Apple2Plus);
        match d.plan() {
            ApplyPlan::Restart { reasons, settings } => {
                assert!(reasons[0].contains("computer"));
                assert_eq!(settings.slot(0).card_type(), CardType::LanguageCard);
            }
            p => panic!("{p:?}"),
        }
    }

    #[test]
    fn committed_becomes_the_new_baseline() {
        let mut d = dlg();
        d.draft.slots.0[5] = SlotCardSpec::new(CardType::Phasor);
        let ApplyPlan::Restart { settings, .. } = d.plan() else {
            panic!()
        };
        d.committed(&settings);
        assert!(matches!(d.plan(), ApplyPlan::Live(_)));
    }

    #[test]
    fn ok_with_live_changes_closes_and_emits() {
        let mut d = dlg();
        d.draft.video.half_scanlines = false;
        let mut ev = Vec::new();
        d.do_apply(true, &mut ev);
        assert!(!d.open);
        assert!(matches!(ev.as_slice(), [UiEvent::ApplyLive(s)] if !s.video.half_scanlines));
    }

    #[test]
    fn apply_with_restart_waits_for_confirmation() {
        let mut d = dlg();
        d.draft.machine.no_slot_clock = false;
        let mut ev = Vec::new();
        d.do_apply(true, &mut ev);
        assert!(d.open && ev.is_empty() && d.confirm.is_some());
    }

    #[test]
    fn toggle_reopens_from_the_applied_settings() {
        let mut d = dlg();
        d.draft.video.vertical_blend = true;
        d.toggle(&Settings::default());
        assert!(!d.open);
        d.toggle(&Settings::default());
        assert!(d.open && !d.draft.video.vertical_blend);
    }
}
