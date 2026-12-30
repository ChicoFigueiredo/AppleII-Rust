//! Disk dialogs: the Ctrl+F3 / Ctrl+F4 drive menu (insert, eject, write-protect, recent images,
//! create a new disk, swap) and the hard disk section of the same menu.
//!
//! Like the rest of `ui`, pure drawing: it reports [`UiEvent`]s. The new-disk contents come from
//! `apple2_storage::new_disk` (AppleWin's `New_DOSProDOS_Disk` / `New_Blank_Disk`).

use crate::actions::Action;
use crate::backend::DriveStatus;
use crate::icons::{self, Icon};
use crate::lang;
use crate::theme::widgets::{
    button, caption, checkbox, data, hint, line, menu_item, notice, radio, Answer, ButtonKind,
    Dialog, Level,
};
use crate::theme::{palette, size, space};
use crate::ui::UiEvent;
use apple2_config::{Settings, SlotCardSpec};
use apple2_storage::new_disk::{new_blank_disk, new_dos33_disk, new_prodos_disk, ProDosFiles};
use egui::Context;
use std::path::{Path, PathBuf};

pub const MAX_RECENT: usize = 10;
const FLOPPY_SIZE: usize = 143_360;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewDiskKind {
    /// Zeroed data disk with AppleWin's "THIS IS AN EMPTY DATA DISK" boot sector.
    Blank,
    Dos33,
    ProDos,
}

impl NewDiskKind {
    pub const ALL: [NewDiskKind; 3] = [NewDiskKind::Blank, NewDiskKind::Dos33, NewDiskKind::ProDos];

    pub fn label(self) -> &'static str {
        match self {
            NewDiskKind::Blank => lang::current().new_disk_blank(),
            NewDiskKind::Dos33 => lang::current().new_disk_dos33(),
            NewDiskKind::ProDos => lang::current().new_disk_prodos(),
        }
    }

    /// File extension: DOS 3.3 is in DOS order, ProDOS in ProDOS order.
    pub fn extension(self) -> &'static str {
        match self {
            NewDiskKind::Blank | NewDiskKind::Dos33 => "dsk",
            NewDiskKind::ProDos => "po",
        }
    }

    /// Sizes offered (bytes, label). DOS 3.3 is a 140K floppy only.
    pub fn sizes(self) -> Vec<(usize, &'static str)> {
        let t = lang::current();
        let mut sizes = vec![(FLOPPY_SIZE, t.size_floppy())];
        if self != NewDiskKind::Dos33 {
            sizes.extend([
                (819_200, t.size_800k()),
                (5 * 1024 * 1024, t.size_hd5()),
                (32 * 1024 * 1024, t.size_hd32()),
            ]);
        }
        sizes
    }
}

/// The bytes of a new disk image.
pub fn new_disk_bytes(kind: NewDiskKind, size: usize, files: ProDosFiles) -> Vec<u8> {
    match kind {
        NewDiskKind::Blank => new_blank_disk(size, size > 1024 * 1024),
        NewDiskKind::Dos33 => new_dos33_disk(size),
        NewDiskKind::ProDos => new_prodos_disk(size, files),
    }
}

/// Which files the Advanced page asks to copy onto new ProDOS disks.
pub fn prodos_files(s: &Settings) -> ProDosFiles {
    ProDosFiles {
        bitsy_boot: s.storage.new_disk_copy_bitsy_boot,
        bitsy_bye: s.storage.new_disk_copy_bitsy_bye,
        basic: s.storage.new_disk_copy_basic,
        prodos: s.storage.new_disk_copy_prodos,
    }
}

/// Creates the image file. Refuses to overwrite nothing silently: the save dialog already asked.
pub fn write_new_disk(
    path: &Path,
    kind: NewDiskKind,
    size: usize,
    files: ProDosFiles,
) -> std::io::Result<()> {
    std::fs::write(path, new_disk_bytes(kind, size, files))
}

/// Moves `path` to the front of the recent list (no duplicates, at most [`MAX_RECENT`]).
pub fn recent_push(list: &mut Vec<PathBuf>, path: &Path) {
    list.retain(|p| p != path);
    list.insert(0, path.to_path_buf());
    list.truncate(MAX_RECENT);
}

fn recent_file() -> Option<PathBuf> {
    apple2_config::store::config_dir().map(|d| d.join("recent_disks.txt"))
}

pub fn parse_recent(text: &str) -> Vec<PathBuf> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(MAX_RECENT)
        .map(PathBuf::from)
        .collect()
}

pub fn format_recent(list: &[PathBuf]) -> String {
    list.iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Where a new image goes: a 5.25" drive only takes the 140K floppy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destination {
    Floppy(usize),
    HardDisk { slot: usize, unit: usize },
}

/// Why a hard disk image has nowhere to go (then no file is created).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoDestination {
    NoController,
    UnitsFull,
}

/// The drive of the menu for a floppy; else the first free unit of the first hard disk
/// controller of `settings`.
pub fn destination(
    settings: &Settings,
    size: usize,
    drive: usize,
) -> Result<Destination, NoDestination> {
    if size <= FLOPPY_SIZE {
        return Ok(Destination::Floppy(drive));
    }
    let (slot, images) = hdd_controller(settings).ok_or(NoDestination::NoController)?;
    let unit = images
        .iter()
        .position(Option::is_none)
        .ok_or(NoDestination::UnitsFull)?;
    Ok(Destination::HardDisk { slot, unit })
}

/// The name the save dialog suggests.
fn suggested_name(kind: NewDiskKind, to: Destination) -> String {
    let ext = match (to, kind) {
        (Destination::HardDisk { .. }, NewDiskKind::Blank) => "hdv",
        _ => kind.extension(),
    };
    format!("NewDisk.{}", ext)
}

/// The first hard disk controller: its slot and units.
fn hdd_controller(settings: &Settings) -> Option<(usize, &[Option<PathBuf>])> {
    settings
        .slots
        .0
        .iter()
        .enumerate()
        .find_map(|(i, c)| match c {
            SlotCardSpec::GenericHdd { images, .. } => Some((i, &images[..])),
            _ => None,
        })
}

struct CreateState {
    kind: NewDiskKind,
    size: usize,
}

pub struct DiskUi {
    pub recent: Vec<PathBuf>,
    create: Option<CreateState>,
    /// Result of the last create attempt, shown in the menu.
    note: String,
}

impl Default for DiskUi {
    fn default() -> Self {
        let recent = recent_file()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| parse_recent(&t))
            .unwrap_or_default();
        DiskUi {
            recent,
            create: None,
            note: String::new(),
        }
    }
}

impl DiskUi {
    /// Remembers an inserted image (also called by the F3/F4 picker).
    pub fn note_inserted(&mut self, path: &Path) {
        recent_push(&mut self.recent, path);
        if let Some(f) = recent_file() {
            if let Some(dir) = f.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(f, format_recent(&self.recent));
        }
    }

    /// Draws the menu of drive `*menu` beside its `key`; closes it by setting `*menu = None`.
    pub fn drive_menu(
        &mut self,
        ctx: &Context,
        menu: &mut Option<usize>,
        key: Option<egui::Rect>,
        drives: &[DriveStatus; 2],
        settings: &Settings,
        ev: &mut Vec<UiEvent>,
    ) {
        let Some(d) = *menu else { return };
        let mut close = false;
        let st = &drives[d];
        let t = lang::current();
        let title = t.drive_title(d + 1);
        let answer = Dialog::new(&title, &[])
            .id(if d == 0 { "drive1-menu" } else { "drive2-menu" })
            .width(MENU_WIDTH)
            .menu(key.map(|r| r.right_top() + egui::vec2(space::LG, 0.0)))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                loaded_disk(ui, st);
                line(ui);
                ui.add_space(space::XS);
                close |= drive_items(ui, d, st, ev);
                divider(ui);
                inset(ui, |ui| caption(ui, t.insert_recent()));
                if self.recent.is_empty() {
                    inset(ui, |ui| hint(ui, t.none()));
                }
                for p in &self.recent {
                    let name = file_name(p);
                    if menu_item(ui, None, &name, "")
                        .on_hover_text(p.display().to_string())
                        .clicked()
                    {
                        ev.push(UiEvent::InsertDisk {
                            drive: d,
                            path: p.clone(),
                        });
                        close = true;
                    }
                }
                divider(ui);
                if self.create.is_some() {
                    inset(ui, |ui| self.create_ui(ui, d, settings, ev, &mut close));
                } else if menu_item(ui, Some(Icon::Drive1), t.create_disk_button(), "").clicked() {
                    self.create = Some(CreateState {
                        kind: NewDiskKind::Blank,
                        size: FLOPPY_SIZE,
                    });
                }
                if !self.note.is_empty() {
                    inset(ui, |ui| notice(ui, Level::Error, &self.note));
                }
                hdd_section(ui, settings, ev);
                ui.add_space(space::SM);
            });
        if answer != Answer::Open || close {
            *menu = None;
            self.create = None;
        }
    }

    fn create_ui(
        &mut self,
        ui: &mut egui::Ui,
        d: usize,
        settings: &Settings,
        ev: &mut Vec<UiEvent>,
        close: &mut bool,
    ) {
        let Some(c) = self.create.as_mut() else {
            return;
        };
        let t = lang::current();
        caption(ui, t.create_disk_title());
        for k in NewDiskKind::ALL {
            if radio(ui, &mut c.kind, k, k.label()).clicked()
                && !k.sizes().iter().any(|(s, _)| *s == c.size)
            {
                c.size = FLOPPY_SIZE;
            }
        }
        let sizes = c.kind.sizes();
        egui::ComboBox::from_id_salt("newdisksize")
            .selected_text(
                sizes
                    .iter()
                    .find(|(s, _)| *s == c.size)
                    .map_or(t.size_floppy(), |(_, n)| *n),
            )
            .show_ui(ui, |ui| {
                for (s, n) in &sizes {
                    ui.selectable_value(&mut c.size, *s, *n);
                }
            });
        let (kind, size) = (c.kind, c.size);
        let dest = destination(settings, size, d);
        if let Err(e) = dest {
            hint(
                ui,
                match e {
                    NoDestination::NoController => t.new_disk_needs_controller(),
                    NoDestination::UnitsFull => t.new_disk_units_full(),
                },
            );
        }
        ui.horizontal(|ui| {
            let label = match dest {
                Ok(Destination::Floppy(_)) => t.create_and_insert().to_string(),
                Ok(Destination::HardDisk { unit, .. }) => t.create_on_hard_disk(unit + 1),
                Err(_) => t.create().to_string(),
            };
            let create = ui
                .add_enabled_ui(dest.is_ok(), |ui| {
                    button(ui, ButtonKind::Primary, &label).clicked()
                })
                .inner;
            if let (true, Ok(to)) = (create, dest) {
                let mut dlg = rfd::FileDialog::new()
                    .set_title(t.new_disk_image())
                    .set_file_name(suggested_name(kind, to));
                if let Some(dir) = &settings.storage.disk_dir {
                    dlg = dlg.set_directory(dir);
                }
                if let Some(path) = dlg.save_file() {
                    match write_new_disk(&path, kind, size, prodos_files(settings)) {
                        Ok(()) => {
                            ev.push(match to {
                                Destination::Floppy(drive) => UiEvent::InsertDisk { drive, path },
                                Destination::HardDisk { slot, unit } => UiEvent::ApplyLive(
                                    Box::new(with_hdd(settings, slot, unit, Some(path))),
                                ),
                            });
                            self.note.clear();
                            *close = true;
                        }
                        Err(e) => self.note = t.cannot_create(&path.display(), &e),
                    }
                }
            }
            if ui.button(t.cancel()).clicked() {
                self.create = None;
            }
        });
    }
}

const MENU_WIDTH: f32 = 340.0;

fn file_name(p: &Path) -> String {
    p.file_name().map_or_else(
        || p.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// What does not run from edge to edge of the menu.
fn inset<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(space::MD as i8, space::XS as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = space::SM;
            add(ui)
        })
        .inner
}

fn divider(ui: &mut egui::Ui) {
    ui.add_space(space::XS);
    line(ui);
    ui.add_space(space::XS);
}

fn loaded_disk(ui: &mut egui::Ui, st: &DriveStatus) {
    inset(ui, |ui| {
        ui.horizontal(|ui| {
            match &st.image {
                Some(name) => data(ui, name),
                None => hint(ui, lang::current().empty_paren()),
            };
            if st.image.is_some() && st.write_protected {
                if let Some(lock) = icons::image(ui.ctx(), Icon::Lock, size::SMALL_ICON) {
                    let tint = palette(ui.visuals()).text_muted;
                    ui.add(lock.tint(tint))
                        .on_hover_text(lang::current().write_protected());
                }
            }
        });
    });
}

/// Insert, eject, protect and swap. True when the menu is done with.
fn drive_items(ui: &mut egui::Ui, d: usize, st: &DriveStatus, ev: &mut Vec<UiEvent>) -> bool {
    let t = lang::current();
    let mut done = false;
    let key = if d == 0 { "F3" } else { "F4" };
    if menu_item(ui, Some(Icon::Folder), t.insert_disk(), key).clicked() {
        ev.push(UiEvent::Action(Action::DriveSelect(d as u8)));
        done = true;
    }
    if menu_item(ui, Some(Icon::Lock), t.insert_disk_ro(), "")
        .on_hover_text(t.insert_disk_ro_hint())
        .clicked()
    {
        ev.push(UiEvent::PickDiskReadOnly(d));
        done = true;
    }
    ui.add_enabled_ui(st.image.is_some(), |ui| {
        if menu_item(ui, Some(Icon::Eject), t.eject(), "").clicked() {
            ev.push(UiEvent::EjectDisk(d));
            done = true;
        }
        ui.horizontal(|ui| {
            ui.add_space(space::MD);
            let mut wp = st.write_protected;
            if checkbox(ui, &mut wp, t.write_protected()).changed() {
                ev.push(UiEvent::SetWriteProtect { drive: d, on: wp });
            }
        });
    });
    if menu_item(ui, Some(Icon::DriveSwap), t.swap_drives(), "F5").clicked() {
        ev.push(UiEvent::Action(Action::SwapDrives));
        done = true;
    }
    done
}

/// Hard disk controller units of the applied settings. Changing an image is hot (AppleWin
/// `HarddiskInterfaceCard::Insert`): it goes through `UiEvent::ApplyLive` and the machine keeps
/// running (see [`crate::hotswap`]).
fn hdd_section(ui: &mut egui::Ui, settings: &Settings, ev: &mut Vec<UiEvent>) {
    let Some((slot, images)) = hdd_controller(settings) else {
        return;
    };
    divider(ui);
    inset(ui, |ui| {
        let t = lang::current();
        caption(ui, &t.hard_disks(slot));
        // The units in use and the next free one; the others on request.
        let used = images
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        let all = ui.id().with("all-units");
        let shown = match ui.data(|d| d.get_temp(all)).unwrap_or(false) {
            true => images.len(),
            false => (used + 1).min(images.len()),
        };
        for (u, img) in images.iter().enumerate().take(shown) {
            let name = img
                .as_ref()
                .and_then(|p| p.file_name())
                .map_or(t.empty_paren().to_string(), |n| {
                    n.to_string_lossy().into_owned()
                });
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    hdd_buttons(ui, settings, (slot, u), img.is_some(), ev);
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(t.hdd_named(u + 1, &name)).truncate());
                    });
                });
            });
        }
        if shown < images.len() && ui.link(t.show_all()).clicked() {
            ui.data_mut(|d| d.insert_temp(all, true));
        }
    });
}

/// "Select..." and "Unplug" of one unit, drawn from right to left.
fn hdd_buttons(
    ui: &mut egui::Ui,
    settings: &Settings,
    (slot, unit): (usize, usize),
    plugged: bool,
    ev: &mut Vec<UiEvent>,
) {
    let t = lang::current();
    let mut set = |image| {
        let s = with_hdd(settings, slot, unit, image);
        ev.push(UiEvent::ApplyLive(Box::new(s)));
    };
    if plugged && ui.button(t.unplug()).clicked() {
        set(None);
    }
    if ui.button(t.select()).clicked() {
        let picked = rfd::FileDialog::new()
            .set_title(t.hard_disk_image())
            .add_filter(
                t.hard_disk_images(),
                &["hdv", "po", "2mg", "2img", "gz", "zip", "dsk"],
            )
            .pick_file();
        if picked.is_some() {
            set(picked);
        }
    }
}

/// `settings` with HDD `unit` of the controller in `slot` set to `image`.
pub fn with_hdd(settings: &Settings, slot: usize, unit: usize, image: Option<PathBuf>) -> Settings {
    let mut s = settings.clone();
    if let SlotCardSpec::GenericHdd { images, .. } = &mut s.slots.0[slot] {
        images[unit] = image;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use apple2_config::{CardType, SlotCardSpec};

    #[test]
    fn recent_list_is_mru_unique_and_capped() {
        let mut l = Vec::new();
        for i in 0..15 {
            recent_push(&mut l, Path::new(&format!("d{i}.dsk")));
        }
        assert_eq!(l.len(), MAX_RECENT);
        assert_eq!(l[0], Path::new("d14.dsk"));
        recent_push(&mut l, Path::new("d10.dsk"));
        assert_eq!(l[0], Path::new("d10.dsk"));
        assert_eq!(l.iter().filter(|p| *p == Path::new("d10.dsk")).count(), 1);
        assert_eq!(l.len(), MAX_RECENT);
    }

    #[test]
    fn recent_text_round_trips() {
        let l = vec![PathBuf::from("/a/b.dsk"), PathBuf::from("c d.po")];
        assert_eq!(parse_recent(&format_recent(&l)), l);
        assert!(parse_recent("\n \n").is_empty());
    }

    #[test]
    fn new_disks_have_the_expected_size_and_content() {
        let none = ProDosFiles::default();
        let blank = new_disk_bytes(NewDiskKind::Blank, FLOPPY_SIZE, none);
        assert_eq!(blank.len(), FLOPPY_SIZE);
        assert!(blank[..256].iter().any(|b| *b != 0), "boot sector present");
        let dos = new_disk_bytes(NewDiskKind::Dos33, FLOPPY_SIZE, none);
        assert_eq!(dos.len(), FLOPPY_SIZE);
        assert_eq!(dos[0x11 * 4096 + 3], 3, "VTOC says DOS 3.3");
        let po = new_disk_bytes(NewDiskKind::ProDos, FLOPPY_SIZE, none);
        assert_eq!(po.len(), FLOPPY_SIZE);
        assert_eq!(&po[2 * 512 + 5..2 * 512 + 10], b"BLANK");
        let big = new_disk_bytes(NewDiskKind::ProDos, 5 * 1024 * 1024, none);
        assert_eq!(big.len(), 5 * 1024 * 1024);
    }

    #[test]
    fn dos33_only_offers_floppy_size() {
        assert_eq!(NewDiskKind::Dos33.sizes().len(), 1);
        assert!(NewDiskKind::ProDos.sizes().len() > 1);
        assert_eq!(NewDiskKind::ProDos.extension(), "po");
        assert_eq!(NewDiskKind::Dos33.extension(), "dsk");
    }

    #[test]
    fn written_image_loads_back() {
        let dir = std::env::temp_dir().join(format!("apple2-rust-disk-ui-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("n.po");
        write_new_disk(&p, NewDiskKind::ProDos, FLOPPY_SIZE, ProDosFiles::default()).unwrap();
        assert_eq!(std::fs::metadata(&p).unwrap().len() as usize, FLOPPY_SIZE);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prodos_file_choices_follow_settings() {
        let mut s = Settings::default();
        s.storage.new_disk_copy_prodos = true;
        s.storage.new_disk_copy_basic = true;
        let f = prodos_files(&s);
        assert!(f.prodos && f.basic && !f.bitsy_boot && !f.bitsy_bye);
        let with = new_disk_bytes(NewDiskKind::ProDos, FLOPPY_SIZE, f);
        let without = new_disk_bytes(NewDiskKind::ProDos, FLOPPY_SIZE, ProDosFiles::default());
        assert_ne!(with, without);
    }

    #[test]
    fn hdd_helper_edits_only_that_unit() {
        let mut s = Settings::default();
        s.slots.0[7] = SlotCardSpec::new(CardType::GenericHdd);
        let t = with_hdd(&s, 7, 2, Some("x.hdv".into()));
        match &t.slots.0[7] {
            SlotCardSpec::GenericHdd { images, .. } => {
                assert_eq!(images[2].as_deref(), Some(Path::new("x.hdv")));
                assert!(images[0].is_none());
            }
            _ => unreachable!(),
        }
        assert_eq!(with_hdd(&t, 7, 2, None), s);
    }

    #[test]
    fn large_new_disks_go_to_the_first_free_hard_disk_unit() {
        let mut s = Settings::default();
        s.slots.0[7] = SlotCardSpec::Empty;
        let big = 819_200;
        assert_eq!(destination(&s, FLOPPY_SIZE, 1), Ok(Destination::Floppy(1)));
        assert_eq!(destination(&s, big, 0), Err(NoDestination::NoController));
        s.slots.0[5] = SlotCardSpec::new(CardType::GenericHdd);
        s.slots.0[7] = SlotCardSpec::new(CardType::GenericHdd);
        let s = with_hdd(&s, 5, 0, Some("a.hdv".into()));
        let to = destination(&s, big, 0).unwrap();
        assert_eq!(to, Destination::HardDisk { slot: 5, unit: 1 });
        assert_eq!(suggested_name(NewDiskKind::Blank, to), "NewDisk.hdv");
        assert_eq!(suggested_name(NewDiskKind::ProDos, to), "NewDisk.po");
        let full = (1..8).fold(s, |s, u| with_hdd(&s, 5, u, Some("b.hdv".into())));
        assert_eq!(destination(&full, big, 0), Err(NoDestination::UnitsFull));
    }
}
