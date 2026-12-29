//! The Machines dialog (first key of the toolbar): the saved machines on the left; model, aux
//! memory, cards and disks of the chosen one on the right. Edits are drafts until Save or "Use
//! this machine"; new, duplicate, rename and delete act on the files at once. The cards show in
//! two ways: seated on the drawing of the motherboard (`board.rs`), when there is room, or as
//! the list of slots.

use crate::boards::Spot;
use crate::icons::Icon;
use crate::lang::{self, Lang};
use crate::machines::{builtin_hint, builtin_name};
use crate::msdos;
use crate::settings::model::{self, ModelChoice, Unfit};
use crate::settings::SaveFirst;
use crate::theme::widgets::{
    button, data_block, form_row, heading, hint, icon_button, list_item, notice, section, state,
    Answer, ButtonKind, Dialog, Level, Tone,
};
use crate::theme::{palette, space};
use crate::ui::UiEvent;
use apple2_config::machines::{
    without_overrides, Entry, Hardware, MachineError, MachineStore, NameError, SavedMachine,
};
use apple2_config::{CardType, Settings, SlotCardSpec};
use apple2_core::Model;
use egui::{Context, Rect, Ui, Vec2};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The dialog at its largest.
const SIZE: Vec2 = Vec2::new(980.0, 680.0);
const LIST_WIDTH: f32 = 260.0;
const FLOPPY_EXTENSIONS: &[&str] = &["dsk", "do", "po", "nib", "woz", "2mg", "gz", "zip", "iie"];
const HARD_DISK_EXTENSIONS: &[&str] = &["hdv", "po", "2mg", "2img", "gz", "zip"];

/// How the cards of the selected machine are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// Seated on the motherboard.
    #[default]
    Board,
    /// The slots, one per line.
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Naming {
    New,
    Duplicate,
    Rename,
}

#[derive(Debug)]
enum Question {
    Name {
        naming: Naming,
        text: String,
        error: Option<String>,
    },
    Delete,
    /// Restart to put a machine in force: `switch` to another one, or the edited current one.
    Restart {
        switch: Option<String>,
        reasons: Vec<String>,
    },
}

#[derive(Default)]
pub struct MachinesDialog {
    pub open: bool,
    store: Option<MachineStore>,
    /// What the emulator runs now.
    running: Settings,
    /// The same as it is saved (without the command line).
    saved: Settings,
    entries: Vec<Entry>,
    /// Edited machines, by id.
    drafts: BTreeMap<String, Settings>,
    /// Machines given the MS-DOS disk here; the copy is made only when one of them is written.
    msdos: BTreeSet<String>,
    selected: String,
    /// The slot the cards are added to.
    slot: usize,
    /// The drawing has the auxiliary slot chosen, not `slot`.
    aux: bool,
    view: View,
    /// The chosen place changed: its panel goes back to the top, for this many frames.
    rewind: u8,
    /// There is room for the drawing: the choice of view is offered.
    board_fits: bool,
    /// Where the drawing put each place in the last frame: what takes the click and its number.
    drawn: Vec<(Spot, Rect, Rect)>,
    question: Option<Question>,
    save_first: SaveFirst,
    errors: Vec<String>,
    /// Frames left to keep the selected machine in view (the layout settles after the first).
    reveal: u8,
}

fn name_error(lang: Lang, e: &MachineError) -> String {
    match e {
        MachineError::Name(NameError::Empty) => lang.name_empty().into(),
        MachineError::Name(NameError::TooLong) => lang.name_too_long().into(),
        MachineError::Name(NameError::BadCharacter) => lang.name_bad().into(),
        MachineError::Name(NameError::Taken) => lang.name_taken().into(),
        MachineError::Current => lang.current_cannot_be_deleted().into(),
        e => lang.machine_error(e),
    }
}

fn model_name(m: Model) -> &'static str {
    model::CLONES
        .iter()
        .find(|(c, _)| *c == m)
        .map_or_else(|| ModelChoice::of(m).label(), |(_, name)| name)
}

fn models() -> impl Iterator<Item = Model> {
    use Model::*;
    [Apple2, Apple2Plus, Apple2JPlus, Apple2e, Apple2eEnhanced]
        .into_iter()
        .chain(model::CLONES.map(|(m, _)| m))
}

fn memory(banks: u16) -> String {
    match u32::from(banks) * 64 {
        kb if kb >= 1024 => format!("{} MB", kb / 1024),
        kb => format!("{kb} KB"),
    }
}

/// What a machine with the AD8088 and no disk as hard disk 1 gets offered: the slot of its hard
/// disk controller to put the MS-DOS disk in, or `Some(None)` when it has no controller.
fn msdos_offer(s: &Settings) -> Option<Option<usize>> {
    s.slots
        .0
        .iter()
        .any(|c| c.card_type() == CardType::Module("ad8088"))
        .then_some(())?;
    // slot 7, the usual one, first
    let controller = (1..8).rev().find_map(|n| match &s.slots.0[n] {
        SlotCardSpec::GenericHdd { images, .. } => Some((n, images[0].is_none())),
        _ => None,
    });
    match controller {
        None => Some(None),
        Some((n, true)) => Some(Some(n)),
        Some((_, false)) => None,
    }
}

/// `path` is one of the hard disks of `s`.
fn has_hard_disk(s: &Settings, path: &Path) -> bool {
    s.slots.0.iter().any(|c| match c {
        SlotCardSpec::GenericHdd { images, .. } => {
            images.iter().any(|i| i.as_deref() == Some(path))
        }
        _ => false,
    })
}

fn first_free_slot(s: &Settings) -> usize {
    (1..8)
        .find(|&i| s.slots.0[i].card_type() == CardType::Empty)
        .unwrap_or(1)
}

/// Where a machine opens: on the card that makes it what it is (own processor, then RamWorks),
/// else on the first free slot.
fn main_spot(s: &Settings) -> Spot {
    let cpu = |c| {
        matches!(
            c,
            CardType::Z80 | CardType::Module("applicard" | "ad8088" | "themill")
        )
    };
    if let Some(n) = (1..8).find(|&i| cpu(s.slots.0[i].card_type())) {
        Spot::Slot(n)
    } else if board::card_at(s, Spot::Aux) == CardType::RamWorksIII {
        Spot::Aux
    } else {
        Spot::Slot(first_free_slot(s))
    }
}

impl MachinesDialog {
    /// `running` is what the emulator has; `saved` what goes to disk of it.
    pub fn open(&mut self, store: MachineStore, running: &Settings, saved: &Settings) {
        *self = MachinesDialog {
            open: true,
            store: Some(store),
            running: running.clone(),
            saved: saved.clone(),
            selected: saved.current_machine.clone().unwrap_or_default(),
            reveal: 3,
            // the way of seeing the cards stays from one opening to the next
            view: self.view,
            ..Default::default()
        };
        self.reload();
        self.select(self.selected.clone());
    }

    /// The outcome of a save state asked from the restart question.
    pub fn save_finished(&mut self, saved: bool) {
        self.save_first.finished(saved);
    }

    fn reload(&mut self) {
        self.entries = self
            .store
            .as_ref()
            .map(MachineStore::list)
            .unwrap_or_default();
        if !self.entries.iter().any(|e| e.id == self.selected) {
            self.selected = self
                .current()
                .map_or_else(
                    || self.entries.first().map(|e| e.id.clone()),
                    |id| Some(id.to_string()),
                )
                .unwrap_or_default();
        }
    }

    pub fn current(&self) -> Option<&str> {
        self.saved.current_machine.as_deref()
    }

    pub fn selected(&self) -> &str {
        &self.selected
    }

    /// Picks the machine shown on the right.
    pub fn select(&mut self, id: String) {
        self.selected = id;
        self.errors.clear();
        self.aux = false;
        if let Some(d) = self.draft() {
            // the list needs a slot even when the drawing opens on the auxiliary one
            self.slot = first_free_slot(&d);
            self.pick(main_spot(&d));
        }
    }

    fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// The hardware of `id` as saved; `None` when its file cannot be read.
    fn stored(&self, id: &str) -> Option<Hardware> {
        let file = self.entry(id)?.machine.as_ref().ok()?;
        Some(if self.current() == Some(id) {
            Hardware::of(&self.saved)
        } else {
            file.hardware.clone()
        })
    }

    /// The selected machine as it is being edited: the common settings with its hardware.
    pub fn draft(&self) -> Option<Settings> {
        if let Some(d) = self.drafts.get(&self.selected) {
            return Some(d.clone());
        }
        let mut s = self.saved.clone();
        self.stored(&self.selected)?.apply(&mut s);
        s.storage.slot7_empty_on_exit = false;
        Some(s)
    }

    /// Changes the draft of the selected machine.
    pub fn edit(&mut self, change: impl FnOnce(&mut Settings)) {
        let Some(mut d) = self.draft() else { return };
        change(&mut d);
        model::normalize(&mut d);
        self.errors.clear();
        self.drafts.insert(self.selected.clone(), d);
    }

    /// Where the user's copy of the MS-DOS disk is, or will be.
    fn msdos_path(&self) -> Option<PathBuf> {
        let machines = self.store.as_ref()?.dir();
        Some(msdos::disk_path(machines.parent()?))
    }

    /// The button: the copy goes in hard disk 1 of the edited machine. Nothing is written yet.
    fn insert_msdos(&mut self, slot: usize) {
        let Some(path) = self.msdos_path() else {
            return;
        };
        self.edit(|s| {
            if let SlotCardSpec::GenericHdd { images, .. } = &mut s.slots.0[slot] {
                images[0].get_or_insert(path);
            }
        });
        self.msdos.insert(self.selected.clone());
    }

    /// The edited machine `id` has the disk the button gave it.
    fn has_msdos(&self, id: &str, path: &Path) -> bool {
        self.msdos.contains(id) && self.drafts.get(id).is_some_and(|d| has_hard_disk(d, path))
    }

    /// Makes the copy, before any machine that got it is written. False when it cannot be made:
    /// the reason is on screen and nothing may point to the file.
    fn make_msdos(&mut self) -> bool {
        let Some(path) = self.msdos_path() else {
            return true;
        };
        if !self.msdos.iter().any(|id| self.has_msdos(id, &path)) {
            return true;
        }
        match msdos::create_copy(&path, msdos::BASE) {
            Ok(()) => true,
            Err(e) => {
                self.errors = vec![lang::current().msdos_failed(&path.display(), &e)];
                false
            }
        }
    }

    fn modified(&self, id: &str) -> bool {
        self.drafts
            .get(id)
            .is_some_and(|d| self.stored(id) != Some(Hardware::of(d)))
    }

    /// The current machine as edited, over what is running.
    fn edited_current(&self) -> Option<Settings> {
        let id = self.current()?;
        if !self.modified(id) {
            return None;
        }
        Some(without_overrides(
            &self.drafts[id],
            &self.running,
            &self.saved,
        ))
    }

    /// Blocks Save and Use while a draft has something the program cannot run.
    fn valid(&mut self) -> bool {
        self.errors = self
            .drafts
            .iter()
            .filter(|(id, _)| self.modified(id))
            .flat_map(|(id, d)| {
                let name = self.entry(id).map_or("", Entry::name).to_string();
                model::validate(d)
                    .into_iter()
                    .map(move |p| format!("{name}: {}", p.message))
            })
            .collect();
        self.errors.is_empty()
    }

    /// Writes the edited machines that are not running.
    fn save_others(&mut self) -> bool {
        let Some(store) = self.store.clone() else {
            return false;
        };
        for (id, d) in &self.drafts {
            if self.current() == Some(id) || !self.modified(id) {
                continue;
            }
            let Some(Ok(m)) = self.entry(id).map(|e| &e.machine) else {
                continue;
            };
            let m = SavedMachine {
                hardware: Hardware::of(d),
                ..m.clone()
            };
            if let Err(e) = store.save(id, &m) {
                self.errors = vec![lang::current().machine_error(&e)];
                return false;
            }
        }
        true
    }

    /// The Save button.
    fn save(&mut self, ev: &mut Vec<UiEvent>) {
        if !self.valid() {
            return;
        }
        if let Some(new) = self.edited_current() {
            let reasons = model::restart_reasons(&self.running, &new);
            if !reasons.is_empty() {
                self.question = Some(Question::Restart {
                    switch: None,
                    reasons,
                });
                return;
            }
        }
        if !self.make_msdos() {
            return;
        }
        if let Some(new) = self.edited_current() {
            ev.push(UiEvent::ApplyLive(Box::new(new)));
        }
        if self.save_others() {
            self.open = false;
        }
    }

    /// The "Use this machine" button.
    fn use_selected(&mut self, ev: &mut Vec<UiEvent>) {
        if self.stored(&self.selected).is_none() {
            self.errors = vec![lang::current().machine_damaged_detail().into()];
        } else if self.current() == Some(&self.selected) {
            self.save(ev);
        } else if self.valid() {
            self.question = Some(Question::Restart {
                switch: Some(self.selected.clone()),
                reasons: Vec::new(),
            });
        }
    }

    /// "Restart" was answered.
    fn restart(&mut self, switch: Option<String>, ev: &mut Vec<UiEvent>) {
        if !self.make_msdos() {
            return;
        }
        let current = self.edited_current().map(Box::new);
        if !self.save_others() {
            return;
        }
        match switch {
            Some(id) => ev.push(UiEvent::SwitchMachine { id, current }),
            None => ev.extend(current.map(UiEvent::Apply)),
        }
        self.open = false;
    }

    fn naming(&mut self, naming: Naming) {
        let lang = lang::current();
        let name = self
            .entry(&self.selected)
            .map_or("", Entry::name)
            .to_string();
        let text = match (naming, &self.store) {
            (Naming::Rename, _) => name,
            (Naming::Duplicate, Some(store)) => store.free_name(&lang.copy_of(&name)),
            _ => String::new(),
        };
        self.question = Some(Question::Name {
            naming,
            text,
            error: None,
        });
    }

    /// New (a standard //e), duplicate or rename.
    fn name_given(&mut self, naming: Naming, name: &str) -> Result<(), MachineError> {
        let Some(store) = self.store.clone() else {
            return Ok(());
        };
        let id = match naming {
            Naming::New => {
                let hardware = Hardware::of(&Settings::default());
                store.create(SavedMachine::new(name, hardware))?
            }
            Naming::Duplicate => {
                let Some(Ok(m)) = self.entry(&self.selected).map(|e| &e.machine) else {
                    return Ok(());
                };
                let mut m = m.clone();
                // the duplicate is written at once: the disk it points to has to exist
                if !self.make_msdos() {
                    return Ok(());
                }
                // what is on screen, edits included
                if let Some(d) = self.draft() {
                    m.hardware = Hardware::of(&d);
                }
                store.duplicate(&m, name)?
            }
            Naming::Rename => {
                store.rename(&self.selected, name)?;
                self.reload();
                self.reveal = 3;
                return Ok(()); // same machine: the picked slot stays
            }
        };
        self.reload();
        self.select(id);
        self.reveal = 3;
        Ok(())
    }

    fn delete(&mut self) {
        let Some(store) = self.store.clone() else {
            return;
        };
        match store.delete(&self.selected, self.current()) {
            Ok(()) => {
                self.drafts.remove(&self.selected);
                self.reload();
                self.select(self.selected.clone());
            }
            Err(e) => self.errors = vec![name_error(lang::current(), &e)],
        }
    }

    fn restore(&mut self) {
        let Some(store) = self.store.clone() else {
            return;
        };
        let lang = lang::current();
        if let Err(e) = store.restore_builtins(|b| builtin_name(lang, b).to_string()) {
            self.errors = vec![name_error(lang, &e)];
        }
        self.reload();
    }

    pub fn show(&mut self, ctx: &Context, ev: &mut Vec<UiEvent>) {
        if !self.open {
            return;
        }
        let lang = lang::current();
        let buttons = [
            (ButtonKind::Primary, lang.use_machine()),
            (ButtonKind::Secondary, lang.save()),
            (ButtonKind::Secondary, lang.cancel()),
        ];
        let errors = self.errors.clone();
        let answer = Dialog::new(lang.machines_title(), &buttons)
            .id("machines")
            .fixed(SIZE)
            .errors(&errors)
            .show(ctx, |ui| {
                let width = LIST_WIDTH.min(ui.available_width() * 0.36);
                egui::SidePanel::left("machines-list")
                    .exact_width(width)
                    .resizable(false)
                    .frame(egui::Frame::new().fill(palette(ui.visuals()).rail))
                    .show_inside(ui, |ui| self.list(ui, lang));
                egui::CentralPanel::default()
                    .frame(egui::Frame::new())
                    .show_inside(ui, |ui| {
                        let room = ui.available_size();
                        self.board_fits = room.x >= board::MIN_ROOM.x
                            && room.y >= board::MIN_ROOM.y
                            && self.draft().is_some();
                        if self.board_fits && self.view == View::Board {
                            egui::Frame::new()
                                .inner_margin(space::LG)
                                .show(ui, |ui| self.board_page(ui, lang));
                            return;
                        }
                        self.drawn.clear();
                        egui::ScrollArea::vertical()
                            .id_salt(("machine", &self.selected))
                            .auto_shrink(false)
                            .show(ui, |ui| {
                                let margin = if ui.available_width() < 500.0 {
                                    space::MD
                                } else {
                                    space::LG
                                };
                                egui::Frame::new()
                                    .inner_margin(margin)
                                    .show(ui, |ui| self.details(ui, lang));
                            });
                    });
            });
        if self.question.is_none() {
            match answer {
                Answer::Open => {}
                Answer::Button(0) => self.use_selected(ev),
                Answer::Button(1) => self.save(ev),
                Answer::Button(_) | Answer::Dismissed => self.open = false,
            }
        }
        self.ask(ctx, ev);
    }

    fn list(&mut self, ui: &mut Ui, lang: Lang) {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::TopBottomPanel::bottom("machines-actions")
            .show_separator_line(true)
            .frame(egui::Frame::new().inner_margin(space::SM))
            .show_inside(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(space::SM, space::XS);
                let current = self.current() == Some(&self.selected);
                let readable = self.stored(&self.selected).is_some();
                ui.columns(2, |c| {
                    let wide = |ui: &mut Ui, on: bool, label: &str| {
                        ui.add_enabled_ui(on, |ui| {
                            ui.vertical_centered_justified(|ui| {
                                button(ui, ButtonKind::Secondary, label)
                            })
                            .inner
                        })
                        .inner
                    };
                    if wide(&mut c[0], true, lang.machine_new()).clicked() {
                        self.naming(Naming::New);
                    }
                    if wide(&mut c[1], readable, lang.machine_duplicate()).clicked() {
                        self.naming(Naming::Duplicate);
                    }
                    if wide(&mut c[0], readable, lang.machine_rename()).clicked() {
                        self.naming(Naming::Rename);
                    }
                    if wide(&mut c[1], !current, lang.machine_delete())
                        .on_disabled_hover_text(lang.current_cannot_be_deleted())
                        .clicked()
                    {
                        self.question = Some(Question::Delete);
                    }
                });
                ui.vertical_centered_justified(|ui| {
                    if button(ui, ButtonKind::Secondary, lang.machines_restore()).clicked() {
                        self.restore();
                    }
                });
            });
        let mut picked = None;
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.add_space(space::XS);
                for e in &self.entries {
                    let current = self.current() == Some(&e.id);
                    let mut detail = Vec::new();
                    if current {
                        detail.push(lang.machine_in_use());
                    }
                    if e.machine.is_err() {
                        detail.push(lang.machine_damaged());
                    } else if self.modified(&e.id) {
                        detail.push(lang.machine_changed());
                    }
                    let lamp = if current { Icon::LedRead } else { Icon::LedOff };
                    let selected = self.selected == e.id;
                    let r = list_item(ui, selected, Some(lamp), e.name(), &detail.join(" · "))
                        .on_hover_text(e.name());
                    if selected && self.reveal > 0 {
                        r.scroll_to_me(Some(egui::Align::Center));
                    }
                    if r.clicked() {
                        picked = Some(e.id.clone());
                    }
                }
                self.reveal = self.reveal.saturating_sub(1);
            });
        if let Some(id) = picked {
            self.select(id);
        }
    }

    fn details(&mut self, ui: &mut Ui, lang: Lang) {
        let Some(entry) = self.entry(&self.selected) else {
            return;
        };
        let name = entry.name().to_string();
        let tip = entry
            .machine
            .as_ref()
            .ok()
            .and_then(|m| builtin_hint(lang, m.hint?));
        let error = entry.machine.as_ref().err().cloned();
        self.title_row(ui, lang, &name);
        if let Some(error) = error {
            notice(ui, Level::Error, lang.machine_damaged_detail());
            data_block(ui, &error);
            return;
        }
        let Some(draft) = self.draft() else { return };
        if let Some(tip) = tip {
            notice(ui, Level::Info, tip);
        }
        self.msdos_rows(ui, lang, &draft);
        self.memory_rows(ui, lang, &draft);
        section(ui, lang.slots_section(), |ui| {
            self.slot_rows(ui, lang, &draft)
        });
        self.card_rows(ui, lang, &draft);
        hint(ui, lang.card_options_elsewhere());
    }

    /// The name of the machine and, with room for the drawing, the choice of view.
    fn title_row(&mut self, ui: &mut Ui, lang: Lang, name: &str) {
        let title = |me: &Self, ui: &mut Ui| {
            heading(ui, name);
            if me.current() == Some(&me.selected) {
                state(ui, lang.machine_in_use());
            }
        };
        if self.board_fits {
            ui.horizontal(|ui| {
                title(self, ui);
                self.view_tabs(ui, lang);
            });
        } else {
            ui.horizontal_wrapped(|ui| title(self, ui));
        }
    }

    /// Beside the tip: the button that puts the MS-DOS disk in, and what it did.
    fn msdos_rows(&mut self, ui: &mut Ui, lang: Lang, draft: &Settings) {
        match msdos_offer(draft) {
            Some(Some(slot)) => {
                if button(ui, ButtonKind::Secondary, lang.msdos_insert()).clicked() {
                    self.insert_msdos(slot);
                }
            }
            Some(None) => {
                ui.add_enabled_ui(false, |ui| {
                    button(ui, ButtonKind::Secondary, lang.msdos_insert())
                });
                hint(ui, lang.msdos_needs_controller());
            }
            None => {
                if self.msdos_path().is_some_and(|p| {
                    self.has_msdos(&self.selected, &p) && self.modified(&self.selected)
                }) {
                    notice(ui, Level::Info, lang.msdos_inserted());
                }
            }
        }
    }

    fn memory_rows(&mut self, ui: &mut Ui, lang: Lang, draft: &Settings) {
        let model = draft.machine.model;
        form_row(ui, lang.machine_model_label(), |ui| {
            let mut picked = model;
            egui::ComboBox::from_id_salt("machine-model")
                .selected_text(model_name(model))
                .width(ui.available_width().min(220.0))
                .show_ui(ui, |ui| {
                    for m in models() {
                        ui.selectable_value(&mut picked, m, model_name(m));
                    }
                });
            if picked != model {
                self.edit(|s| model::set_model(s, picked));
            }
        });
        form_row(ui, lang.aux_label(), |ui| {
            let Some(choices) = model::aux_choices(model) else {
                hint(ui, lang.no_aux_slot());
                return;
            };
            let have = draft.aux.card.card_type();
            let mut picked = have;
            egui::ComboBox::from_id_salt("machine-aux")
                .selected_text(model::card_name(have))
                .width(ui.available_width().min(220.0))
                .show_ui(ui, |ui| {
                    for c in choices {
                        ui.selectable_value(&mut picked, c, model::card_name(c));
                    }
                });
            if picked != have {
                self.edit(|s| model::set_aux_card(s, picked));
            }
        });
        if let SlotCardSpec::RamWorksIII { banks } = draft.aux.card {
            form_row(ui, "RamWorks III:", |ui| {
                let mut picked = banks;
                egui::ComboBox::from_id_salt("machine-ramworks")
                    .selected_text(memory(banks))
                    .show_ui(ui, |ui| {
                        for b in model::RW3_BANK_STEPS {
                            ui.selectable_value(&mut picked, b, memory(b));
                        }
                    });
                if picked != banks {
                    self.edit(|s| s.aux.card = SlotCardSpec::RamWorksIII { banks: picked });
                }
            });
        }
    }

    fn slot_rows(&mut self, ui: &mut Ui, lang: Lang, draft: &Settings) {
        let model = draft.machine.model;
        let types = model::current_types(draft);
        ui.spacing_mut().item_spacing.y = space::XS;
        for slot in 0..8 {
            let ty = types[slot];
            let fixed = model::slot_choices(slot, model, &types).is_none();
            ui.horizontal(|ui| {
                let label = egui::RichText::new(format!("SLOT {slot}")).monospace();
                let pick =
                    ui.add_enabled(!fixed, egui::SelectableLabel::new(self.slot == slot, label));
                let card = if ty == CardType::Empty {
                    egui::RichText::new(lang.empty()).color(palette(ui.visuals()).text_muted)
                } else {
                    egui::RichText::new(model::card_name(ty))
                };
                if pick.clicked() {
                    self.pick(Spot::Slot(slot));
                }
                ui.add(egui::Label::new(card).truncate());
                if fixed {
                    hint(ui, format!("({})", lang.built_in()));
                } else if ty != CardType::Empty {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(lang.remove_card()).clicked() {
                            self.put(Spot::Slot(slot), CardType::Empty);
                        }
                    });
                }
            });
            self.disk_rows(ui, lang, slot, &draft.slots.0[slot]);
        }
    }

    /// The disks of the card in `slot`: both floppy drives, or the hard disks.
    fn disk_rows(&mut self, ui: &mut Ui, lang: Lang, slot: usize, card: &SlotCardSpec) {
        let disks: Vec<(usize, String, Option<PathBuf>)> = match card {
            SlotCardSpec::Disk2 { drives, .. } => (0..2)
                .map(|i| (i, lang.drive_label(i + 1), drives[i].image.clone()))
                .collect(),
            SlotCardSpec::GenericHdd { images, .. } => (0..images.len())
                .filter(|&i| i < 2 || images[i].is_some())
                .map(|i| (i, lang.hard_disk_label(i + 1), images[i].clone()))
                .collect(),
            _ => return,
        };
        let hard = matches!(card, SlotCardSpec::GenericHdd { .. });
        for (unit, label, image) in disks {
            let mut picked: Option<Option<PathBuf>> = None;
            ui.push_id((slot, unit), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(space::XL);
                    hint(ui, label);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled_ui(image.is_some(), |ui| icon_button(ui, Icon::Eject, ""))
                            .inner
                            .on_hover_text(lang.eject_disk())
                            .clicked()
                        {
                            picked = Some(None);
                        }
                        if icon_button(ui, Icon::Folder, lang.choose_disk()).clicked() {
                            let exts = if hard {
                                HARD_DISK_EXTENSIONS
                            } else {
                                FLOPPY_EXTENSIONS
                            };
                            if let Some(p) =
                                choose(lang, self.saved.storage.disk_dir.as_deref(), exts)
                            {
                                picked = Some(Some(p));
                            }
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            match &image {
                                None => hint(ui, lang.empty_paren()),
                                Some(p) => {
                                    let file = p.file_name().unwrap_or(p.as_os_str());
                                    let text = file.to_string_lossy().into_owned();
                                    ui.add(egui::Label::new(text).truncate())
                                        .on_hover_text(p.display().to_string())
                                }
                            };
                        });
                    });
                });
            });
            // the MS-DOS copy that is still to be made is not missing
            let coming = image.as_deref().is_some_and(|p| {
                self.msdos_path().as_deref() == Some(p) && self.has_msdos(&self.selected, p)
            });
            if !coming && image.as_deref().is_some_and(|p| !p.exists()) {
                notice(ui, Level::Warning, lang.disk_missing());
            }
            if let Some(new) = picked {
                self.edit(|s| match &mut s.slots.0[slot] {
                    SlotCardSpec::Disk2 { drives, .. } => drives[unit].image = new,
                    SlotCardSpec::GenericHdd { images, .. } => images[unit] = new,
                    _ => {}
                });
            }
        }
    }

    /// The cards to add to the chosen slot: the ones not installed, then the ones already in.
    fn card_rows(&mut self, ui: &mut Ui, lang: Lang, draft: &Settings) {
        let slot = self.slot;
        let (again, out): (Vec<_>, Vec<_>) = board::offers(draft, Spot::Slot(slot))
            .into_iter()
            .partition(|o| o.installed);
        let mut picked = None;
        for (title, cards) in [
            (lang.cards_out(slot), out),
            (lang.cards_again().to_string(), again),
        ] {
            if cards.is_empty() {
                continue;
            }
            section(ui, &title, |ui| {
                ui.spacing_mut().item_spacing.y = space::XS;
                for offer in cards {
                    let why = offer.why.map(|u| reason(lang, u));
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(why.is_none(), egui::Button::new(lang.add_card()))
                            .clicked()
                        {
                            picked = Some(offer.card);
                        }
                        let p = palette(ui.visuals());
                        let color = if why.is_none() {
                            p.text
                        } else {
                            p.text_disabled
                        };
                        ui.label(egui::RichText::new(model::card_name(offer.card)).color(color));
                        if let Some(why) = &why {
                            let text = egui::RichText::new(why).small().color(p.text_muted);
                            ui.add(egui::Label::new(text).wrap());
                        }
                    });
                }
            });
        }
        if let Some(card) = picked {
            self.put(Spot::Slot(slot), card);
        }
    }

    fn ask(&mut self, ctx: &Context, ev: &mut Vec<UiEvent>) {
        let lang = lang::current();
        let Some(question) = self.question.take() else {
            return;
        };
        let name = self
            .entry(&self.selected)
            .map_or("", Entry::name)
            .to_string();
        match question {
            Question::Name {
                naming,
                mut text,
                mut error,
            } => {
                let title = match naming {
                    Naming::New => lang.new_machine_title(),
                    Naming::Duplicate => lang.duplicate_machine_title(),
                    Naming::Rename => lang.rename_machine_title(),
                };
                let buttons = [
                    (ButtonKind::Secondary, lang.cancel()),
                    (ButtonKind::Primary, lang.ok()),
                ];
                let mut entered = false;
                let dialog = Dialog::question(title, None, &buttons).id("machine-name");
                let answer = dialog.show(ctx, |ui| {
                    ui.label(lang.machine_name_label());
                    let r = ui.add(
                        crate::theme::widgets::field(egui::TextEdit::singleline(&mut text))
                            .desired_width(f32::INFINITY),
                    );
                    if r.lost_focus() {
                        entered = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    } else if ui.memory(|m| m.focused().is_none()) {
                        r.request_focus();
                    }
                    if let Some(e) = &error {
                        notice(ui, Level::Error, e);
                    }
                });
                match answer {
                    Answer::Button(1) => {}
                    Answer::Open if entered => {}
                    Answer::Open => {
                        self.question = Some(Question::Name {
                            naming,
                            text,
                            error,
                        });
                        return;
                    }
                    Answer::Button(_) | Answer::Dismissed => return,
                }
                if let Err(e) = self.name_given(naming, &text) {
                    error = Some(name_error(lang, &e));
                    self.question = Some(Question::Name {
                        naming,
                        text,
                        error,
                    });
                }
            }
            Question::Delete => {
                let buttons = [
                    (ButtonKind::Secondary, lang.cancel()),
                    (ButtonKind::DestructivePrimary, lang.machine_delete()),
                ];
                let icon = Some((Icon::DlgQuestion, Tone::Danger));
                let dialog = Dialog::question(lang.delete_machine_title(), icon, &buttons)
                    .id("machine-delete");
                let answer = dialog.show(ctx, |ui| {
                    ui.label(lang.delete_machine_question(&name));
                });
                match answer {
                    Answer::Open => self.question = Some(Question::Delete),
                    Answer::Button(1) => self.delete(),
                    Answer::Button(_) | Answer::Dismissed => {}
                }
            }
            Question::Restart { switch, reasons } => {
                let buttons = [
                    (ButtonKind::Secondary, lang.save_state_first()),
                    (ButtonKind::Secondary, lang.cancel()),
                    (ButtonKind::Primary, lang.restart()),
                ];
                let icon = Some((Icon::DlgWarning, Tone::Warning));
                let answer = Dialog::question(lang.switch_title(), icon, &buttons)
                    .id("machine-switch")
                    .left(1)
                    .show(ctx, |ui| match &switch {
                        Some(_) => {
                            ui.label(lang.switch_question(&name));
                        }
                        None => {
                            ui.label(lang.save_machine_question());
                            data_block(ui, &reasons.join("\n"));
                        }
                    });
                match self.save_first.settle(answer, 2, ev) {
                    Answer::Open => self.question = Some(Question::Restart { switch, reasons }),
                    Answer::Button(2) => self.restart(switch, ev),
                    Answer::Button(_) | Answer::Dismissed => {}
                }
            }
        }
    }
}

fn reason(lang: Lang, u: Unfit) -> String {
    match u {
        Unfit::AuxOnly => lang.unfit_aux_only().into(),
        Unfit::NoAuxSlot => lang.unfit_no_aux().into(),
        Unfit::SlotZeroOnly => lang.unfit_slot0_only().into(),
        Unfit::NotInSlotZero => lang.unfit_not_slot0().into(),
        Unfit::BuiltIn => lang.unfit_built_in().into(),
        Unfit::AlreadyIn(n) => lang.unfit_already(n),
        Unfit::Conflicts(c, n) => lang.unfit_conflict(model::card_name(c), n),
    }
}

fn choose(lang: Lang, dir: Option<&Path>, extensions: &[&str]) -> Option<PathBuf> {
    let mut d = rfd::FileDialog::new()
        .set_title(lang.select_disk_title())
        .add_filter("Disk images", extensions);
    if let Some(dir) = dir {
        d = d.set_directory(dir);
    }
    d.pick_file()
}

pub mod board;
#[cfg(test)]
mod tests;
