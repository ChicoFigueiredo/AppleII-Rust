//! The Central de Impressoras' controls (HU-IMP-031): status, setup, action buttons, job list,
//! Arquivo de impressões tab and the confirmation / PDF dialogs. Pure egui over a
//! [`PrinterViewModel`]; every click becomes a [`CenterEvent`] for the integration layer.

use crate::lang;
use crate::printer_model::{
    CenterEvent, JobEntry, JobState, PageRange, PdfRequest, PrintSetup, PrinterViewModel, Status,
};
use apple2_printer::font::CharTable;
use apple2_printer::paper::{InkColor, Paper, PaperKind, PrinterModel, RenderOptions, Ribbon};
use egui::Ui;

use crate::icons::{self, Icon};
use crate::theme::widgets::{
    caption, checkbox, empty_state, field, form_row, heading, hint, icon_button, list_item, notice,
    radio, ring, Answer, ButtonKind, Dialog, Level, Tone,
};
use crate::theme::{palette, size, space};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Preview,
    Archive,
}

/// The "Salvar PDF" form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfForm {
    pub job: String,
    pub version: u32,
    pub pages: usize,
    pub all: bool,
    pub first: usize,
    pub last: usize,
    pub cover: bool,
    pub title: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Confirm {
    Cancel,
    Delete { job: String, title: String },
}

/// Title / note being edited for one archived job.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Edit {
    job: String,
    title: String,
    note: String,
}

/// State of the Central that is not part of the view model (survives closing the window).
#[derive(Clone, Debug, Default)]
pub struct CenterUi {
    pub tab: Tab,
    pub pdf: Option<PdfForm>,
    pub confirm: Option<Confirm>,
    edit: Option<Edit>,
    /// Options offered by "Reimprimir".
    reprint: Option<RenderOptions>,
}

pub fn paper_label(k: PaperKind) -> &'static str {
    let t = lang::current();
    match k {
        PaperKind::GreenBar => t.paper_greenbar(),
        PaperKind::BlueBar => t.paper_bluebar(),
        PaperKind::PlainContinuous => t.paper_plain(),
        PaperKind::A4 => t.paper_a4(),
        PaperKind::Letter => t.paper_letter(),
    }
}

pub fn model_label(m: PrinterModel) -> &'static str {
    match m {
        PrinterModel::Lx310 => "Epson LX-310",
        PrinterModel::Jx80 => lang::current().model_jx80_cfg(),
    }
}

pub fn ribbon_label(r: Ribbon) -> &'static str {
    match r {
        Ribbon::New => lang::current().ribbon_new(),
        Ribbon::Worn => lang::current().ribbon_worn(),
    }
}

pub fn ink_label(i: InkColor) -> &'static str {
    match i {
        InkColor::Black => lang::current().ink_black(),
        InkColor::Blue => lang::current().ink_blue(),
        InkColor::Purple => lang::current().ink_purple(),
    }
}

pub const ALL_TABLES: [CharTable; 6] = [
    CharTable::Pc437,
    CharTable::Pc850,
    CharTable::Pc860,
    CharTable::Brascii,
    CharTable::Abicomp,
    CharTable::Italic,
];

pub fn table_label(t: CharTable) -> &'static str {
    match t {
        CharTable::Pc437 => "PC437",
        CharTable::Pc850 => "PC850",
        CharTable::Pc860 => "PC860",
        CharTable::Brascii => "BRASCII",
        CharTable::Abicomp => "ABICOMP",
        CharTable::Italic => lang::current().table_italic(),
    }
}

/// The international sets of `ESC R`, in the order of their numbers.
pub fn countries() -> [&'static str; 13] {
    let t = lang::current();
    [
        t.country_usa(),
        t.country_france(),
        t.country_germany(),
        t.country_uk(),
        t.country_denmark1(),
        t.country_sweden(),
        t.country_italy(),
        t.country_spain1(),
        t.country_japan(),
        t.country_norway(),
        t.country_denmark2(),
        t.country_spain2(),
        t.country_latin_america(),
    ]
}

fn country_label(n: u8) -> &'static str {
    countries()[usize::from(n.min(12))]
}

pub const ALL_PAPERS: [PaperKind; 5] = [
    PaperKind::GreenBar,
    PaperKind::BlueBar,
    PaperKind::PlainContinuous,
    PaperKind::A4,
    PaperKind::Letter,
];
const ALL_INKS: [InkColor; 3] = [InkColor::Black, InkColor::Blue, InkColor::Purple];
const ALL_RIBBONS: [Ribbon; 2] = [Ribbon::New, Ribbon::Worn];
const ALL_MODELS: [PrinterModel; 2] = [PrinterModel::Lx310, PrinterModel::Jx80];

/// Ribbon colour selector; disabled on a colour profile.
fn ink_combo(ui: &mut Ui, id: &str, o: &mut RenderOptions) {
    ui.add_enabled_ui(!o.model.is_colour(), |ui| {
        egui::ComboBox::from_id_salt(id)
            .selected_text(ink_label(o.ink))
            .show_ui(ui, |ui| {
                for i in ALL_INKS {
                    ui.selectable_value(&mut o.ink, i, ink_label(i));
                }
            });
    })
    .response
    .on_disabled_hover_text(lang::current().ink_ignored());
}

fn status_lamp(s: Status) -> Icon {
    match s {
        Status::Offline => Icon::LedOff,
        Status::Online | Status::Finished => Icon::LedRead,
        Status::Receiving | Status::Waiting => Icon::LedProtected,
        Status::Error => Icon::LedWrite,
    }
}

fn job_lamp(j: &JobEntry) -> Icon {
    match j.state {
        _ if j.damaged.is_some() => Icon::LedWrite,
        JobState::Failed => Icon::LedWrite,
        JobState::Receiving => Icon::LedProtected,
        JobState::Finished => Icon::LedRead,
        JobState::Cancelled => Icon::LedOff,
    }
}

fn lamp(ui: &mut Ui, icon: Icon, side: f32) {
    if let Some(i) = icons::image(ui.ctx(), icon, side) {
        ui.add(i);
    }
}

/// Status line: state, Apple II, slot and profile.
pub fn status_bar(ui: &mut Ui, vm: &PrinterViewModel) {
    let muted = palette(ui.visuals()).text_muted;
    let t = lang::current();
    ui.horizontal_wrapped(|ui| {
        lamp(ui, status_lamp(vm.status), 12.0);
        heading(ui, &t.printer_status(vm.status.label()));
        if !vm.detail.is_empty() {
            ui.colored_label(muted, format!("— {}", vm.detail));
        }
        ui.separator();
        match vm.slot {
            Some(slot) => {
                caption(ui, "Apple II");
                ui.label(t.status_slot(&vm.machine, slot));
            }
            None => {
                ui.label(t.no_printer_card());
            }
        }
        ui.separator();
        caption(ui, t.profile_caption());
        ui.label(vm.profile_or_default());
        if let Some(j) = vm.selected().filter(|j| !j.transport.is_empty()) {
            ui.separator();
            caption(ui, t.job_transport_caption());
            ui.label(&j.transport);
        }
    });
}

impl PrinterViewModel {
    fn profile_or_default(&self) -> &str {
        if self.profile.is_empty() {
            PrinterModel::default().name()
        } else {
            &self.profile
        }
    }
}

/// Fills the rows of a grid with as many cells as fit.
struct Cells {
    per_row: usize,
    n: usize,
}

impl Cells {
    fn new(ui: &Ui, width: f32, most: usize) -> Self {
        let per_row = ((ui.available_width() / width) as usize).clamp(1, most);
        Cells { per_row, n: 0 }
    }

    /// Goes on to the next cell.
    fn next(&mut self, ui: &mut Ui) {
        self.n += 1;
        if self.n.is_multiple_of(self.per_row) {
            ui.end_row();
        }
    }
}

/// Printer, paper, ribbon, colour and table for the next job. Returns the new setup when it changed.
pub fn setup_bar(ui: &mut Ui, vm: &PrinterViewModel) -> Option<PrintSetup> {
    let t = lang::current();
    let mut s = vm.setup;
    let enabled = vm.slot.is_some();
    ui.add_enabled_ui(enabled, |ui| {
        ui.spacing_mut().combo_width = 200.0;
        let mut cells = Cells::new(ui, 300.0, 3);
        egui::Grid::new("printer-setup").show(ui, |ui| {
            let muted = palette(ui.visuals()).text_muted;
            ui.colored_label(muted, t.printer_colon());
            egui::ComboBox::from_id_salt("printer-model")
                .selected_text(model_label(s.options.model))
                .show_ui(ui, |ui| {
                    for m in ALL_MODELS {
                        ui.selectable_value(&mut s.options.model, m, model_label(m));
                    }
                });
            cells.next(ui);
            ui.colored_label(muted, t.paper_colon());
            egui::ComboBox::from_id_salt("printer-paper")
                .selected_text(paper_label(s.options.paper.kind))
                .show_ui(ui, |ui| {
                    for k in ALL_PAPERS {
                        if ui
                            .selectable_label(s.options.paper.kind == k, paper_label(k))
                            .clicked()
                        {
                            s.options.paper = Paper::preset(k);
                        }
                    }
                });
            cells.next(ui);
            ui.colored_label(muted, t.ribbon_colon());
            egui::ComboBox::from_id_salt("printer-ribbon")
                .selected_text(ribbon_label(s.options.ribbon))
                .show_ui(ui, |ui| {
                    for r in ALL_RIBBONS {
                        ui.selectable_value(&mut s.options.ribbon, r, ribbon_label(r));
                    }
                });
            cells.next(ui);
            ui.colored_label(muted, t.colour_colon());
            ink_combo(ui, "printer-ink", &mut s.options);
            cells.next(ui);
            ui.colored_label(muted, t.table_colon());
            egui::ComboBox::from_id_salt("printer-table")
                .selected_text(table_label(s.options.table))
                .show_ui(ui, |ui| {
                    for t in ALL_TABLES {
                        ui.selectable_value(&mut s.options.table, t, table_label(t));
                    }
                });
            cells.next(ui);
            ui.colored_label(muted, t.country_colon());
            egui::ComboBox::from_id_salt("printer-country")
                .selected_text(country_label(s.options.country))
                .show_ui(ui, |ui| {
                    for (i, name) in countries().iter().enumerate() {
                        ui.selectable_value(&mut s.options.country, i as u8, *name);
                    }
                });
        });
    })
    .response
    .on_disabled_hover_text(t.insert_printer_card());
    hint(ui, t.setup_note());
    (s != vm.setup).then_some(s)
}

fn button(ui: &mut Ui, label: &str, enabled: bool, why_not: &str) -> bool {
    ui.add_enabled(enabled, egui::Button::new(label))
        .on_disabled_hover_text(why_not)
        .clicked()
}

fn action(ui: &mut Ui, icon: Icon, label: &str, enabled: bool, why_not: &str) -> bool {
    ui.add_enabled_ui(enabled, |ui| icon_button(ui, icon, label))
        .inner
        .on_disabled_hover_text(why_not)
        .clicked()
}

/// [`action`] that loses something.
fn danger(ui: &mut Ui, icon: Icon, label: &str, enabled: bool, why_not: &str) -> bool {
    ui.scope(|ui| {
        let p = palette(ui.visuals());
        if enabled {
            ui.visuals_mut().widgets.inactive.bg_stroke.color = p.error;
            ui.visuals_mut().widgets.hovered.bg_stroke.color = p.error;
        }
        action(ui, icon, label, enabled, why_not)
    })
    .inner
}

/// Save PDF / RAW, finish and cancel. Opens forms and confirmations in `ui_state`.
pub fn action_bar(
    ui: &mut Ui,
    vm: &PrinterViewModel,
    ui_state: &mut CenterUi,
    events: &mut Vec<CenterEvent>,
) {
    let shown = vm.shown.job.is_some();
    let pages = vm.document().pages.len();
    let active = vm.active_job.and_then(|i| vm.jobs.get(i));
    let t = lang::current();
    ui.horizontal_wrapped(|ui| {
        let why_pdf = if !shown {
            t.no_job_to_save()
        } else if vm.shown.loading {
            t.wait_reading()
        } else {
            t.job_has_no_pages()
        };
        if action(
            ui,
            Icon::PrintSavePdf,
            t.save_pdf(),
            shown && pages > 0 && !vm.shown.loading,
            why_pdf,
        ) {
            if let (Some(job), Some(entry)) = (vm.shown.job.clone(), vm.selected()) {
                ui_state.pdf = Some(PdfForm {
                    job,
                    version: vm.shown.version,
                    pages,
                    all: true,
                    first: 1,
                    last: pages,
                    cover: false,
                    title: entry.title.clone(),
                    note: entry.note.clone(),
                });
            }
        }
        if action(
            ui,
            Icon::PrintSaveRaw,
            t.save_raw(),
            shown,
            t.no_job_to_save(),
        ) {
            if let Some(job) = vm.shown.job.clone() {
                events.push(CenterEvent::SaveRaw { job });
            }
        }
        ui.separator();
        let why = t.no_active_job();
        if action(ui, Icon::PrintFinish, t.finish_job(), active.is_some(), why) {
            events.push(CenterEvent::FinishJob);
        }
        if danger(ui, Icon::PrintCancel, t.cancel_job(), active.is_some(), why) {
            ui_state.confirm = Some(Confirm::Cancel);
        }
    });
}

/// Job list of the preview tab.
pub fn job_list(ui: &mut Ui, vm: &PrinterViewModel, events: &mut Vec<CenterEvent>) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(space::MD as i8, space::SM as i8))
        .show(ui, |ui| caption(ui, lang::current().jobs_heading()));
    if vm.jobs.is_empty() {
        empty_state(ui, lang::current().no_jobs(), "");
    }
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, j) in vm.jobs.iter().enumerate() {
            let sel = vm.selected_job == Some(i);
            if list_item(ui, sel, Some(job_lamp(j)), &j.title, j.state.label())
                .on_hover_text(lang::current().archive_id(&j.id))
                .clicked()
                && !sel
            {
                events.push(CenterEvent::SelectJob(j.id.clone()));
            }
        }
    });
}

fn options_text(o: &RenderOptions) -> String {
    let t = lang::current();
    let ink = if o.model.is_colour() {
        t.ink_colour().to_string()
    } else {
        ink_label(o.ink).to_lowercase()
    };
    t.job_options(
        o.model.name(),
        paper_label(o.paper.kind),
        &ribbon_label(o.ribbon).to_lowercase(),
        &ink,
        table_label(o.table),
        country_label(o.country),
    )
}

/// The "Arquivo de impressões" tab. Returns true when the user asked to look at a job (switch back
/// to the preview).
pub fn archive_tab(
    ui: &mut Ui,
    vm: &PrinterViewModel,
    ui_state: &mut CenterUi,
    events: &mut Vec<CenterEvent>,
) -> bool {
    let mut show_preview = false;
    let t = lang::current();
    ui.horizontal(|ui| {
        heading(ui, t.archive_heading());
        hint(ui, t.archive_count(vm.jobs.len()));
    });
    ui.separator();
    egui::TopBottomPanel::bottom("archive-detail")
        .resizable(true)
        .default_height((ui.available_height() * 0.6).min(260.0))
        .max_height((ui.available_height() - 80.0).max(80.0))
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("archive-detail")
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.add_space(space::SM);
                    show_preview = archive_detail(ui, vm, ui_state, events);
                });
        });
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("archive-grid")
                .num_columns(7)
                .spacing([space::LG, space::SM])
                .min_row_height(18.0)
                .show(ui, |ui| {
                    ui.spacing_mut().interact_size.y = 18.0;
                    let head = archive_row(ui, |ui| {
                        for (n, h) in [
                            t.col_title(),
                            t.col_date(),
                            t.col_machine(),
                            t.col_transport(),
                            t.col_pages(),
                            t.col_state(),
                            t.col_versions(),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            ui.horizontal(|ui| {
                                ui.add_space(if n == 0 { space::SM } else { 0.0 });
                                caption(ui, h);
                            });
                        }
                    });
                    let border = palette(ui.visuals()).border;
                    ui.painter()
                        .hline(head.0.x_range(), head.0.bottom(), (1.0_f32, border));
                    for (i, j) in vm.jobs.iter().enumerate() {
                        let sel = vm.selected_job == Some(i);
                        let (rect, back) = archive_row(ui, |ui| archive_cells(ui, j));
                        let row = ui
                            .interact(rect, ui.id().with(&j.id), egui::Sense::click())
                            .on_hover_text(t.archive_id(&j.id));
                        row.widget_info(|| {
                            let kind = egui::WidgetType::SelectableLabel;
                            egui::WidgetInfo::selected(kind, true, sel, &j.title)
                        });
                        let p = palette(ui.visuals());
                        let fill = match i % 2 {
                            _ if sel => p.accent_soft,
                            _ if row.hovered() => p.hover,
                            0 => egui::Color32::TRANSPARENT,
                            _ => p.field,
                        };
                        ui.painter()
                            .set(back, egui::Shape::rect_filled(rect, 0.0, fill));
                        if row.has_focus() {
                            ring(ui, rect.shrink(2.0));
                        }
                        if row.clicked() && !sel {
                            events.push(CenterEvent::SelectJob(j.id.clone()));
                        }
                    }
                });
        });
    show_preview
}

/// A row of the grid. Returns it from edge to edge of the list, and where to paint behind it.
fn archive_row(ui: &mut Ui, cells: impl FnOnce(&mut Ui)) -> (egui::Rect, egui::layers::ShapeIdx) {
    let back = ui.painter().add(egui::Shape::Noop);
    let top = ui.cursor().top();
    cells(ui);
    ui.end_row();
    let gap = ui.spacing().item_spacing.y;
    let y = egui::Rangef::new(top - gap / 2.0, ui.cursor().top() - gap / 2.0);
    (
        egui::Rect::from_x_y_ranges(ui.clip_rect().x_range(), y),
        back,
    )
}

fn archive_cells(ui: &mut Ui, j: &JobEntry) {
    ui.horizontal(|ui| {
        ui.add_space(space::SM);
        ui.label(&j.title);
    });
    ui.monospace(&j.started);
    ui.label(if j.slot > 0 || !j.machine.is_empty() {
        lang::current().machine_slot(&j.machine, j.slot)
    } else {
        "—".into()
    });
    ui.label(&j.transport);
    ui.monospace(j.pages.to_string());
    ui.horizontal(|ui| {
        lamp(ui, job_lamp(j), size::LAMP);
        ui.label(match &j.damaged {
            Some(_) => lang::current().damaged(),
            None => j.state.label(),
        });
    });
    ui.monospace(j.versions.len().to_string());
}

fn archive_detail(
    ui: &mut Ui,
    vm: &PrinterViewModel,
    ui_state: &mut CenterUi,
    events: &mut Vec<CenterEvent>,
) -> bool {
    let mut show_preview = false;
    let t = lang::current();
    let Some(job) = vm.selected() else {
        empty_state(ui, t.select_job(), "");
        return false;
    };
    if let Some(why) = &job.damaged {
        notice(ui, Level::Error, &t.damaged_job(why));
        delete_button(ui, job, ui_state);
        return false;
    }
    // Edit buffers follow the selected job.
    if ui_state.edit.as_ref().is_none_or(|e| e.job != job.id) {
        ui_state.reprint = None;
        ui_state.edit = Some(Edit {
            job: job.id.clone(),
            title: job.title.clone(),
            note: job.note.clone(),
        });
    }
    let edit = ui_state.edit.as_mut().expect("edit buffer just created");
    ui.horizontal(|ui| {
        ui.label(t.title_label());
        ui.add(field(egui::TextEdit::singleline(&mut edit.title)).desired_width(320.0))
            .on_hover_text(t.title_hint());
        let changed = edit.title.trim() != job.title && !edit.title.trim().is_empty();
        if button(ui, t.save_title(), changed, t.title_unchanged()) {
            events.push(CenterEvent::SetTitle {
                job: job.id.clone(),
                title: edit.title.trim().to_string(),
            });
        }
        hint(ui, t.archive_id(&job.id));
    });
    ui.horizontal(|ui| {
        ui.label(t.note_label());
        ui.add(
            field(egui::TextEdit::multiline(&mut edit.note))
                .desired_rows(2)
                .desired_width(320.0),
        );
        if button(ui, t.save_note(), edit.note != job.note, t.note_unchanged()) {
            events.push(CenterEvent::SetNote {
                job: job.id.clone(),
                note: edit.note.clone(),
            });
        }
    });
    ui.separator();
    caption(ui, t.versions_heading());
    if job.versions.is_empty() {
        hint(ui, t.no_versions());
    }
    for v in &job.versions {
        ui.horizontal_wrapped(|ui| {
            let cur = vm.shown.job.as_deref() == Some(job.id.as_str()) && vm.shown.version == v.id;
            let mut line = t.version_line(v.id, &options_text(&v.options), v.pages, &v.created);
            if cur {
                line = format!("{line} {}", t.in_preview());
            }
            ui.label(line);
            if ui.button(t.view()).clicked() {
                events.push(CenterEvent::SelectVersion {
                    job: job.id.clone(),
                    version: v.id,
                });
                show_preview = true;
            }
            if action(
                ui,
                Icon::PrintSavePdf,
                t.export_pdf(),
                !job.active && v.pages > 0,
                if job.active {
                    t.job_not_closed()
                } else {
                    t.version_has_no_pages()
                },
            ) {
                ui_state.pdf = Some(PdfForm {
                    job: job.id.clone(),
                    version: v.id,
                    pages: v.pages as usize,
                    all: true,
                    first: 1,
                    last: (v.pages as usize).max(1),
                    cover: false,
                    title: job.title.clone(),
                    note: job.note.clone(),
                });
            }
        });
    }
    for (v, path) in &job.exports {
        if *v == 0 {
            hint(ui, t.raw_saved_entry(path));
        } else {
            hint(ui, t.pdf_saved_entry(*v, path));
        }
    }
    ui.separator();
    heading(ui, t.reprint_heading());
    let base = vm.shown.options.paper.kind;
    let opts = ui_state.reprint.get_or_insert_with(|| {
        let mut o = vm.shown.options;
        o.paper = Paper::preset(base);
        o
    });
    let mut cells = Cells::new(ui, 210.0, 6);
    egui::Grid::new("reprint-options").show(ui, |ui| {
        egui::ComboBox::from_id_salt("reprint-model")
            .selected_text(model_label(opts.model))
            .show_ui(ui, |ui| {
                for m in ALL_MODELS {
                    ui.selectable_value(&mut opts.model, m, model_label(m));
                }
            });
        cells.next(ui);
        egui::ComboBox::from_id_salt("reprint-paper")
            .selected_text(paper_label(opts.paper.kind))
            .show_ui(ui, |ui| {
                for k in ALL_PAPERS {
                    if ui
                        .selectable_label(opts.paper.kind == k, paper_label(k))
                        .clicked()
                    {
                        opts.paper = Paper::preset(k);
                    }
                }
            });
        cells.next(ui);
        egui::ComboBox::from_id_salt("reprint-ribbon")
            .selected_text(t.ribbon_named(&ribbon_label(opts.ribbon).to_lowercase()))
            .show_ui(ui, |ui| {
                for r in ALL_RIBBONS {
                    ui.selectable_value(&mut opts.ribbon, r, ribbon_label(r));
                }
            });
        cells.next(ui);
        ink_combo(ui, "reprint-ink", opts);
        cells.next(ui);
        egui::ComboBox::from_id_salt("reprint-table")
            .selected_text(t.table_named(table_label(opts.table)))
            .show_ui(ui, |ui| {
                for t in ALL_TABLES {
                    ui.selectable_value(&mut opts.table, t, table_label(t));
                }
            });
        cells.next(ui);
        egui::ComboBox::from_id_salt("reprint-country")
            .selected_text(t.country_named(country_label(opts.country)))
            .show_ui(ui, |ui| {
                for (i, name) in countries().iter().enumerate() {
                    ui.selectable_value(&mut opts.country, i as u8, *name);
                }
            });
    });
    let ok = !job.active && job.state == JobState::Finished;
    if action(ui, Icon::PrintReprint, t.reprint(), ok, t.reprint_blocked()) {
        events.push(CenterEvent::Reprint {
            job: job.id.clone(),
            options: *opts,
        });
        show_preview = true;
    }
    hint(ui, t.reprint_note());
    ui.separator();
    delete_button(ui, job, ui_state);
    show_preview
}

fn delete_button(ui: &mut Ui, job: &JobEntry, ui_state: &mut CenterUi) {
    if danger(
        ui,
        Icon::PrintDelete,
        lang::current().delete_job(),
        !job.active,
        lang::current().delete_blocked(),
    ) {
        ui_state.confirm = Some(Confirm::Delete {
            job: job.id.clone(),
            title: job.title.clone(),
        });
    }
}

/// Modal-like windows: confirmations and the PDF form. Events carry the confirmed actions.
pub fn dialogs(ctx: &egui::Context, ui_state: &mut CenterUi, events: &mut Vec<CenterEvent>) {
    let t = lang::current();
    if let Some(c) = ui_state.confirm.clone() {
        let (id, title, text, yes) = match &c {
            Confirm::Cancel => (
                "cancel-job",
                t.cancel_job_title(),
                t.cancel_job_question().to_string(),
                t.cancel_job(),
            ),
            Confirm::Delete { title, .. } => (
                "delete-job",
                t.delete_job_ask_title(),
                t.delete_job_question(title),
                t.delete(),
            ),
        };
        let buttons = [
            (ButtonKind::Secondary, t.back()),
            (ButtonKind::DestructivePrimary, yes),
        ];
        let answer = Dialog::question(title, Some((Icon::DlgWarning, Tone::Danger)), &buttons)
            .id(id)
            .show(ctx, |ui| {
                ui.label(text);
            });
        if answer == Answer::Button(1) {
            events.push(match c {
                Confirm::Cancel => CenterEvent::CancelJob,
                Confirm::Delete { job, .. } => CenterEvent::DeleteJob(job),
            });
        }
        if answer != Answer::Open {
            ui_state.confirm = None;
        }
    }
    if let Some(mut f) = ui_state.pdf.clone() {
        let buttons = [
            (ButtonKind::Secondary, t.cancel()),
            (ButtonKind::Primary, t.choose_file()),
        ];
        let answer = Dialog::new(t.save_pdf_window(), &buttons)
            .id("save-pdf")
            .modal()
            .width(size::DIALOG_MD)
            .show(ctx, |ui| {
                form_row(ui, t.title_label(), |ui| {
                    ui.add(field(egui::TextEdit::singleline(&mut f.title)).desired_width(280.0));
                });
                form_row(ui, t.note_label(), |ui| {
                    ui.add(
                        field(egui::TextEdit::multiline(&mut f.note))
                            .desired_rows(2)
                            .desired_width(280.0),
                    );
                });
                form_row(ui, t.pages_colon(), |ui| {
                    radio(ui, &mut f.all, true, &t.all_pages(f.pages));
                    radio(ui, &mut f.all, false, t.page_range());
                });
                if !f.all {
                    let max = f.pages.max(1);
                    form_row(ui, "", |ui| {
                        ui.label(t.range_from());
                        ui.add(egui::DragValue::new(&mut f.first).range(1..=max));
                        ui.label(t.range_to());
                        ui.add(egui::DragValue::new(&mut f.last).range(1..=max));
                    });
                    if f.last < f.first {
                        f.last = f.first;
                    }
                }
                checkbox(ui, &mut f.cover, t.include_cover());
                hint(ui, t.title_note_kept());
            });
        if answer == Answer::Button(1) {
            events.push(CenterEvent::ExportPdf(PdfRequest {
                job: f.job.clone(),
                version: f.version,
                range: if f.all {
                    PageRange::All
                } else {
                    PageRange::Pages(f.first, f.last)
                },
                cover: f.cover,
                title: f.title.trim().to_string(),
                note: f.note.clone(),
            }));
            ui_state.pdf = None;
        } else if answer != Answer::Open {
            ui_state.pdf = None;
        } else {
            ui_state.pdf = Some(f);
        }
    }
}

/// Last messages (saved files, errors) at the bottom of the window.
pub fn message_bar(ui: &mut Ui, vm: &PrinterViewModel) {
    if vm.messages.is_empty() {
        return;
    }
    for m in vm.messages.iter().rev().take(3) {
        if m.error {
            notice(ui, Level::Error, &m.text);
        } else {
            notice(ui, Level::Ok, &m.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::printer_window::demo_view_model;

    /// Every text egui painted in one frame of `add`.
    fn texts(add: impl FnMut(&mut Ui)) -> Vec<String> {
        fn walk(s: &egui::Shape, out: &mut Vec<String>) {
            match s {
                egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let ctx = egui::Context::default();
        let mut add = add;
        let mut out = Vec::new();
        // Two frames: the first one only measures some widgets.
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1600.0, 900.0),
                )),
                ..Default::default()
            };
            let full = ctx.run(input, |c| {
                egui::CentralPanel::default().show(c, |ui| add(ui));
            });
            out.clear();
            for c in &full.shapes {
                walk(&c.shape, &mut out);
            }
        }
        out
    }

    #[test]
    fn the_setup_bar_and_status_bar_name_the_chosen_printer() {
        lang::isolate_thread(lang::Lang::Pt);
        for model in ALL_MODELS {
            let mut vm = demo_view_model(1);
            vm.setup.options.model = model;
            vm.profile = model.name().into();
            let t = texts(|ui| {
                status_bar(ui, &vm);
                assert_eq!(setup_bar(ui, &vm), None);
            });
            assert!(t.iter().any(|s| s == "Impressora:"), "{t:?}");
            assert!(t.iter().any(|s| s == model_label(model)), "{t:?}");
            assert!(t.iter().any(|s| s == model.name()), "{t:?}");
        }
    }

    #[test]
    fn a_version_is_described_with_its_printer() {
        lang::isolate_thread(lang::Lang::Pt);
        let mut o = RenderOptions {
            ink: InkColor::Blue,
            ..RenderOptions::default()
        };
        assert!(options_text(&o).starts_with("Epson LX-310, "));
        assert!(options_text(&o).contains(", azul, "));
        o.model = PrinterModel::Jx80;
        assert!(options_text(&o).starts_with("Epson JX-80, "));
        assert!(options_text(&o).contains(", colorida, "));
    }
}
