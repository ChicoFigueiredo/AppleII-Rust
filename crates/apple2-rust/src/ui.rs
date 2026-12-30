//! egui layer: the AppleWin-like toolbar, the Apple screen, the status bar and the settings
//! dialog skeleton. Pure drawing: it reports what happened as [`UiEvent`]s.

use crate::actions::Action;
use crate::backend::DriveStatus;
use crate::disk_ui::DiskUi;
use crate::emu::EmuStatus;
use crate::icons::{self, Icon};
use crate::lang;
use crate::machines_dialog::MachinesDialog;
use crate::settings::SettingsDialog;
use crate::theme::widgets::{
    badge, caption, hint, notice, ring, Answer, ButtonKind, Dialog, Level, Tone, ToolKey,
};
use crate::theme::{fixed, font, palette, size, space};
use crate::toolbar::{self, Button};
use crate::video::Frame;
use apple2_config::settings::Language;
use apple2_config::Settings;
use egui::{Color32, Context, Rect, TextureHandle, TextureOptions};
use std::time::{Duration, Instant};

/// How long the confirmation of a saved or loaded state stays up.
const NOTICE_TIME: Duration = Duration::from_secs(4);

/// The buttons of the toolbar, by group.
const KEY_GROUPS: [&[Button]; 7] = [
    &[Button::Machines],
    &[Button::Help],
    &[Button::Run],
    &[Button::Drive1, Button::Drive2, Button::Swap],
    &[Button::Fullscreen, Button::Debug, Button::Settings],
    &[Button::SaveState, Button::LoadState],
    &[Button::Printer],
];

#[derive(Debug)]
pub enum UiEvent {
    Action(Action),
    /// Rebuild the machine (restart) with these settings.
    Apply(Box<Settings>),
    /// Settings that need no restart: video, input, speed, file names...
    ApplyLive(Box<Settings>),
    Volume(u32),
    EjectDisk(usize),
    InsertDisk {
        drive: usize,
        path: std::path::PathBuf,
    },
    /// "Insert disk image (read only)...": pick a file and mount it write-protected.
    PickDiskReadOnly(usize),
    SetWriteProtect {
        drive: usize,
        on: bool,
    },
    /// "Benchmark Emulator" button of the Advanced page.
    Benchmark,
    /// "Paste From Clipboard" button of the Input page.
    Paste,
    /// "Yes" on the reboot confirmation (`Win32Frame::ConfirmReboot`).
    RebootConfirmed,
    /// Put another saved machine in force (restart). `current`: the running machine was edited
    /// in the same dialog and takes these settings first.
    SwitchMachine {
        id: String,
        current: Option<Box<Settings>>,
    },
}

pub struct UiState {
    texture: Option<TextureHandle>,
    pub settings: SettingsDialog,
    pub machines: MachinesDialog,
    pub disk: DiskUi,
    /// The settings in force (for the disk menu's hard disk section).
    applied: Settings,
    /// The preference last put in force by [`UiState::follow_language`].
    language: Language,
    pub show_toolbar: bool,
    pub integer_scale: bool,
    /// Where the Apple screen was drawn last frame (for mouse-as-joystick mapping).
    pub screen_rect: Option<Rect>,
    /// Where the Drive 1 / Drive 2 buttons were drawn (drag-and-drop targets).
    pub drive_rects: [Option<Rect>; 2],
    pub message: String,
    /// Save / load state confirmation drawn over the screen: text, is an error, when shown.
    notice: Option<(String, bool, Instant)>,
    pub drive_menu: Option<usize>,
    /// The manual is on screen (set by the shell): its key is lit.
    pub help_open: bool,
    /// The "Are you sure you want to reboot?" box is open (GH#183).
    pub confirm_reboot: bool,
    /// "Benchmark Emulator": the report once it is done (shown in a window).
    pub benchmark_report: Option<String>,
    pub benchmark_running: bool,
    /// Mouse capture state for the overlay hint (set by the shell).
    pub mouse: crate::overlay::MouseState,
    /// A Generic Printer is configured: the toolbar shows the Printer button.
    pub printer_available: bool,
    /// Lit for a short while after bytes reach the printer (never repaints per byte).
    pub printer_activity: crate::printer_window::ActivityIndicator,
}

impl UiState {
    pub fn new(settings: &Settings) -> Self {
        let mut ui = Self::blank(settings);
        // developer hook for screenshots: APPLE2_RUST_OPEN_DIALOG=slots:2 or drive:0
        if let Ok(spec) = std::env::var("APPLE2_RUST_OPEN_DIALOG") {
            match spec
                .strip_prefix("drive:")
                .and_then(|d| d.parse::<usize>().ok())
            {
                Some(d) => ui.drive_menu = Some(d.min(1)),
                None => ui.settings.open_at(settings, &spec),
            }
        }
        ui
    }

    fn blank(settings: &Settings) -> Self {
        UiState {
            texture: None,
            settings: SettingsDialog::new(settings),
            machines: MachinesDialog::default(),
            disk: DiskUi::default(),
            applied: settings.clone(),
            language: settings.misc.language,
            show_toolbar: true,
            integer_scale: false,
            screen_rect: None,
            drive_rects: [None; 2],
            message: String::new(),
            notice: None,
            drive_menu: None,
            help_open: false,
            confirm_reboot: false,
            benchmark_report: None,
            benchmark_running: false,
            mouse: Default::default(),
            printer_available: false,
            printer_activity: Default::default(),
        }
    }

    pub fn upload(&mut self, ctx: &Context, frame: &Frame) {
        if frame.width == 0 {
            return;
        }
        let img = egui::ColorImage::from_rgba_unmultiplied(
            [frame.width as usize, frame.height as usize],
            &frame.rgba,
        );
        match &mut self.texture {
            Some(t) => t.set(img, TextureOptions::NEAREST),
            None => {
                self.texture = Some(ctx.load_texture("apple-screen", img, TextureOptions::NEAREST))
            }
        }
    }

    pub fn draw(&mut self, ctx: &Context, status: &EmuStatus, fullscreen: bool) -> Vec<UiEvent> {
        self.follow_language();
        let mut ev = Vec::new();
        if fullscreen || !self.show_toolbar {
            self.drive_rects = [None; 2];
        }
        if !fullscreen && self.show_toolbar {
            self.status_bar(ctx, status);
            self.toolbar(ctx, status, &mut ev);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(fixed::SCREEN_SURROUND))
            .show(ctx, |ui| {
                let avail = ui.available_rect_before_wrap();
                if let Some(tex) = &self.texture {
                    let size = tex.size_vec2();
                    let scale = fit_scale(avail.size(), size, self.integer_scale);
                    let rect = Rect::from_center_size(avail.center(), size * scale);
                    ui.painter().image(
                        tex.id(),
                        rect,
                        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    self.screen_rect = Some(rect);
                    let options = crate::mouse_capture::options(&self.applied);
                    if let (true, true, Some(mouse)) =
                        (options.crosshair, self.mouse.captured, &status.mouse)
                    {
                        for mark in crate::mouse_capture::crosshair(rect, avail, mouse) {
                            ui.painter().rect(
                                mark,
                                0.0,
                                Color32::WHITE,
                                egui::Stroke::new(1.0_f32, Color32::BLACK),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                }
            });
        if let Some(rect) = self.screen_rect {
            let toolbar_visible = !fullscreen && self.show_toolbar;
            crate::overlay::paint(
                ctx,
                rect,
                &crate::overlay::Overlay::new(status, toolbar_visible, self.mouse)
                    .with_subunit_status(
                        !fullscreen || self.applied.video.fullscreen_show_subunit_status,
                    ),
            );
        }
        let key = self.drive_menu.and_then(|d| self.drive_rects[d]);
        self.disk.drive_menu(
            ctx,
            &mut self.drive_menu,
            key,
            &status.drives,
            &self.applied,
            &mut ev,
        );
        self.settings.show(ctx, &mut self.integer_scale, &mut ev);
        self.machines.show(ctx, &mut ev);
        self.notice_area(ctx);
        self.reboot_window(ctx, &mut ev);
        self.benchmark_window(ctx);
        for e in &ev {
            if let UiEvent::Apply(s) | UiEvent::ApplyLive(s) = e {
                self.applied = (**s).clone();
            }
        }
        ev
    }

    /// Puts in force the language of the settings, or the one being tried in the open
    /// Configuration. Only a change of preference does it: who set the language otherwise
    /// (start-up, tests) keeps it.
    fn follow_language(&mut self) {
        let pref = match self.settings.open {
            true => self.settings.draft.misc.language,
            false => self.applied.misc.language,
        };
        if pref != self.language {
            self.language = pref;
            lang::apply(pref);
        }
    }

    /// The column of keys. In a short window they shrink to the icon, and then scroll.
    fn toolbar(&mut self, ctx: &Context, status: &EmuStatus, ev: &mut Vec<UiEvent>) {
        let groups = KEY_GROUPS.map(|g| {
            let shown = |b: &&Button| **b != Button::Printer || self.printer_available;
            g.iter().filter(shown).copied().collect::<Vec<_>>()
        });
        let groups: Vec<_> = groups.into_iter().filter(|g| !g.is_empty()).collect();
        let count = groups.iter().map(Vec::len).sum::<usize>() as f32;
        let height = |key: f32, margin: f32, [gap, group_gap]: [f32; 2]| {
            count * (key + gap) + (groups.len() - 1) as f32 * (group_gap - gap) + 2.0 * margin
        };
        let room = ctx.available_rect().height();
        // first the groups move closer, then the keys lose their names
        let full = [size::KEY_GROUP_GAP, size::KEY_GROUP_GAP_TIGHT]
            .map(|g| [size::KEY_GAP, g])
            .into_iter()
            .find(|&gaps| height(size::KEY.y, space::SM, gaps) <= room);
        let compact = full.is_none();
        let (key, margin, [gap, group_gap]) = match full {
            Some(gaps) => (size::KEY, space::SM, gaps),
            None => {
                let gaps = size::KEY_GAP_COMPACT;
                if height(size::KEY_COMPACT.y, space::XS, gaps) <= room {
                    (size::KEY_COMPACT, space::XS, gaps)
                } else {
                    (size::KEY_COMPACT, space::XS / 2.0, size::KEY_GAP_TIGHT)
                }
            }
        };
        egui::SidePanel::left("toolbar")
            .exact_width(size::RAIL_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(palette(&ctx.style().visuals).rail))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.spacing_mut().interact_size.y = key.y;
                        ui.add_space(margin);
                        for group in &groups {
                            for b in group {
                                ui.horizontal(|ui| {
                                    ui.add_space((size::RAIL_WIDTH - key.x) / 2.0);
                                    self.key(ui, *b, compact, status, ev);
                                });
                                ui.add_space(gap);
                            }
                            ui.add_space(group_gap - gap);
                        }
                    });
                ui.painter().vline(
                    ui.max_rect().right(),
                    ui.max_rect().y_range(),
                    (1.0, palette(ui.visuals()).border),
                );
            });
    }

    fn status_bar(&self, ctx: &Context, status: &EmuStatus) {
        let p = palette(&ctx.style().visuals);
        egui::TopBottomPanel::bottom("status")
            .exact_height(size::STATUS_HEIGHT)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(p.rail))
            .show(ctx, |ui| {
                ui.painter().hline(
                    ui.max_rect().x_range(),
                    ui.max_rect().top(),
                    (1.0, p.border),
                );
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.style_mut().override_text_style = Some(egui::TextStyle::Small);
                    self.status_segments(ui, status);
                });
            });
    }

    fn status_segments(&self, ui: &mut egui::Ui, status: &EmuStatus) {
        let p = palette(ui.visuals());
        if let Some(icon) = Icon::caps_for_model(&status.model, status.caps_lock) {
            let color = if status.caps_lock {
                p.accent
            } else {
                p.text_disabled
            };
            segment(ui, |ui| {
                if let Some(i) = icons::image(ui.ctx(), icon, size::SMALL_ICON) {
                    ui.add(i.tint(color))
                        .on_hover_text(lang::current().caps_lock());
                }
                caption(ui, "Caps");
            });
        }
        segment(ui, |ui| {
            ui.label(small_data(format!("{:.2} MHz", status.mhz)))
        });
        if !status.video.is_empty() {
            segment(ui, |ui| ui.label(&status.video));
        }
        if let Some(mode) = toolbar::mode_label(status) {
            segment(ui, |ui| badge(ui, mode));
        }
        for (i, d) in status.drives.iter().enumerate() {
            let text = toolbar::drive_text(i, d, status.sectors[i]);
            segment(ui, |ui| {
                ui.horizontal(|ui| drive_status(ui, i, d, status.sectors[i]))
                    .response
            })
            .on_hover_text(text);
        }
        if status.underruns > 0 {
            let text = lang::current().audio_underruns(status.underruns);
            segment(ui, |ui| ui.colored_label(p.warn, text));
        }
        if !self.message.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(space::MD);
                let text = egui::RichText::new(&self.message).color(p.text_muted);
                ui.add(egui::Label::new(text).truncate())
                    .on_hover_text(&self.message);
            });
        }
    }

    fn key(
        &mut self,
        ui: &mut egui::Ui,
        b: Button,
        compact: bool,
        status: &EmuStatus,
        ev: &mut Vec<UiEvent>,
    ) {
        let drive = match b {
            Button::Drive1 => Some(0),
            Button::Drive2 => Some(1),
            _ => None,
        };
        let label = match b {
            Button::Run if status.paused => lang::current().run_paused(),
            _ => b.tip(),
        };
        let printing = self.printer_activity.is_active(Instant::now());
        let lamp = match (b, drive) {
            (_, Some(d)) => Some(toolbar::led_icon(&status.drives[d])),
            (Button::Printer, _) if printing => Some(Icon::LedRead),
            (Button::Printer, _) => Some(Icon::LedOff),
            _ => None,
        };
        if b == Button::Printer && printing {
            ui.ctx().request_repaint_after(self.printer_activity.hold());
        }
        let lit = match b {
            Button::Run if status.paused => Some(fixed::LAMP_AMBER),
            Button::Debug if status.debugger_active || status.stepping => Some(fixed::LAMP_GREEN),
            Button::Settings if self.settings.open => Some(fixed::LAMP_GREEN),
            Button::Machines if self.machines.open => Some(fixed::LAMP_GREEN),
            Button::Help if self.help_open => Some(fixed::LAMP_GREEN),
            _ => None,
        };
        let fkey = b.fkey().map(|k| format!("F{k}")).unwrap_or_default();
        let resp = ToolKey {
            icon: b.icon(&status.model),
            shortcut: &fkey,
            lamp,
            lit,
            name: b.label(),
            compact,
        }
        .show(ui)
        .on_hover_text(if fkey.is_empty() {
            label.to_string()
        } else {
            format!("{label} ({fkey})")
        });
        if resp.clicked() {
            ev.push(UiEvent::Action(b.action()));
        }
        if let Some(d) = drive {
            self.drive_rects[d] = Some(resp.rect);
            if ui.input(|i| !i.raw.hovered_files.is_empty()) {
                ring(ui, resp.rect.expand(1.0));
            }
            if resp.secondary_clicked() {
                self.drive_menu = Some(d);
            }
        }
    }

    pub fn show_notice(&mut self, text: String, error: bool) {
        self.settings.save_finished(!error);
        self.machines.save_finished(!error);
        self.notice = Some((text, error, Instant::now()));
    }

    fn notice_area(&mut self, ctx: &Context) {
        let Some((text, error, at)) = &self.notice else {
            return;
        };
        if *error {
            let icon = Some((Icon::DlgError, Tone::Danger));
            let t = lang::current();
            let ok = [(ButtonKind::Primary, t.ok_button())];
            let answer = Dialog::question(t.state_file_title(), icon, &ok)
                .id("state-file")
                .show(ctx, |ui| {
                    ui.label(text);
                });
            if answer != Answer::Open {
                self.notice = None;
            }
            return;
        }
        let Some(left) = NOTICE_TIME.checked_sub(at.elapsed()) else {
            self.notice = None;
            return;
        };
        egui::Area::new(egui::Id::new("state-notice"))
            .anchor(egui::Align2::CENTER_TOP, [0.0, space::SM])
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                let width = ui.fonts(|f| {
                    let font = egui::TextStyle::Body.resolve(ui.style());
                    f.layout_no_wrap(text.clone(), font, Color32::WHITE)
                        .size()
                        .x
                });
                ui.set_width((width + 56.0).min(ctx.screen_rect().width() * 0.8));
                notice(ui, Level::Ok, text);
            });
        ctx.request_repaint_after(left);
    }

    /// F2 / the Run button (WinFrame.cpp:1440, 1997-2010): unless "Confirm reboot" is off, ask
    /// first. `true` = reboot at once; `false` = the question is now on screen (GH#183).
    pub fn request_reboot(&mut self, confirm_reboot: bool) -> bool {
        self.confirm_reboot = confirm_reboot;
        !confirm_reboot
    }

    fn reboot_window(&mut self, ctx: &Context, ev: &mut Vec<UiEvent>) {
        if !self.confirm_reboot {
            return;
        }
        let t = lang::current();
        let buttons = [
            (ButtonKind::Secondary, t.cancel()),
            (ButtonKind::DestructivePrimary, t.reboot_title()),
        ];
        let icon = Some((Icon::DlgQuestion, Tone::Danger));
        let question = Dialog::question(t.reboot_window_title(), icon, &buttons).id("reboot");
        match question.show(ctx, |ui| {
            ui.label(t.reboot_question());
            hint(ui, t.reboot_hint());
        }) {
            Answer::Open => {}
            Answer::Button(1) => {
                self.confirm_reboot = false;
                ev.push(UiEvent::RebootConfirmed);
            }
            Answer::Button(_) | Answer::Dismissed => self.confirm_reboot = false,
        }
    }

    fn benchmark_window(&mut self, ctx: &Context) {
        let t = lang::current();
        if self.benchmark_running {
            Dialog::new(t.benchmarks_title(), &[])
                .id("benchmark-running")
                .modal()
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(t.benchmark_running());
                    });
                });
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Some(text) = &self.benchmark_report {
            let ok = [(ButtonKind::Primary, t.ok_button())];
            let answer = Dialog::new(t.benchmarks_title(), &ok)
                .id("benchmark-report")
                .modal()
                .show(ctx, |ui| {
                    ui.monospace(text);
                });
            if answer != Answer::Open {
                self.benchmark_report = None;
            }
        }
    }

    /// The printer card received bytes: lights the toolbar indicator.
    pub fn set_printer_activity(&mut self, on: bool) {
        self.printer_activity
            .set_activity(on, std::time::Instant::now());
    }

    /// The user gave up the save state a restart question asked for.
    pub fn save_cancelled(&mut self) {
        self.settings.save_finished(false);
        self.machines.save_finished(false);
    }

    /// The settings in force changed outside a dialog.
    pub fn set_applied(&mut self, settings: &Settings) {
        self.applied = settings.clone();
    }

    /// F8: opens the Settings dialog on the applied settings, or closes it.
    pub fn toggle_settings(&mut self, settings: &Settings) {
        self.machines.open = false;
        self.applied = settings.clone();
        self.settings.toggle(settings);
    }
}

/// A stretch of the status bar, closed by a line.
fn segment<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.add_space(space::MD - 6.0);
    let r = add(ui);
    ui.add_space(space::MD - 6.0);
    let x = ui.cursor().left();
    let border = palette(ui.visuals()).border;
    ui.painter()
        .vline(x, ui.max_rect().y_range(), (1.0, border));
    ui.add_space(1.0);
    r
}

fn small_data(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text).font(egui::FontId::monospace(font::SMALL))
}

fn drive_status(ui: &mut egui::Ui, n: usize, d: &DriveStatus, sector: Option<u8>) {
    let muted = palette(ui.visuals()).text_muted;
    caption(ui, &format!("D{}", n + 1));
    if !d.present {
        ui.label(small_data("-").color(muted));
        return;
    }
    if let Some(i) = icons::image(ui.ctx(), toolbar::led_icon(d), 12.0) {
        ui.add(i);
    }
    let Some(image) = &d.image else {
        ui.label(small_data(lang::current().drive_no_image()).color(muted));
        return;
    };
    let sector = sector.map_or("??".to_string(), |s| format!("{s:02}"));
    ui.label(small_data(format!("T{:02} S{sector}", d.track)));
    let room = if ui.ctx().screen_rect().width() < 900.0 {
        13
    } else {
        32
    };
    ui.label(shorten(image, room));
    if d.write_protected {
        if let Some(i) = icons::image(ui.ctx(), Icon::Lock, 14.0) {
            ui.add(i.tint(muted));
        }
    }
}

/// `text` in at most `max` characters, without its middle.
fn shorten(text: &str, max: usize) -> String {
    let n = text.chars().count();
    if n <= max {
        return text.to_string();
    }
    let half = (max - 1) / 2;
    let head: String = text.chars().take(half).collect();
    let tail: String = text.chars().skip(n - half).collect();
    format!("{head}…{tail}")
}

/// Scale factor that fits the `image` in `avail` keeping its aspect ratio (the Apple screen is
/// never stretched: wide windows and full screen get black side bars, GH#117, GH#136, GH#1121);
/// `integer` rounds a factor of 1 or more down to a whole number.
pub fn fit_scale(avail: egui::Vec2, image: egui::Vec2, integer: bool) -> f32 {
    let scale = (avail.x / image.x).min(avail.y / image.y);
    if integer && scale >= 1.0 {
        scale.floor()
    } else {
        scale
    }
}

#[cfg(test)]
mod fit_tests {
    use super::fit_scale;
    use egui::vec2;

    #[test]
    fn widescreen_keeps_the_4_3_ratio_and_centres_with_side_bars() {
        let img = vec2(560.0, 384.0);
        // 1920x1080 full screen: height limits, the width used is 1575 < 1920 (black side bars)
        let s = fit_scale(vec2(1920.0, 1080.0), img, false);
        assert!((s - 1080.0 / 384.0).abs() < 1e-6);
        assert!(img.x * s < 1920.0);
        assert!((img.x / img.y - (img.x * s) / (img.y * s)).abs() < 1e-6);
        // 1366x768 (GH#464): the whole height fits, nothing is cut off
        assert!(img.y * fit_scale(vec2(1366.0, 768.0), img, false) <= 768.0 + 1e-3);
    }

    #[test]
    fn window_can_be_scaled_from_1x_to_4x_and_integer_mode_floors() {
        let img = vec2(560.0, 384.0);
        for k in 1..=4 {
            let a = vec2(560.0 * k as f32, 384.0 * k as f32);
            assert_eq!(fit_scale(a, img, true), k as f32);
        }
        assert_eq!(fit_scale(vec2(1920.0, 1080.0), img, true), 2.0);
        // below 1x the image is still shrunk to fit
        assert!(fit_scale(vec2(280.0, 192.0), img, true) < 1.0);
    }
}
