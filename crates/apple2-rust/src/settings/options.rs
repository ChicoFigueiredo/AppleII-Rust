//! Per-card option dialogs behind the "..." buttons of the Slots page (`IDD_SSC`, `IDD_PRINTER`,
//! `IDD_FLOPPY_DISK_DRIVES`, `IDD_HARD_DISK_DRIVES`, `IDD_MOUSECARD`, `IDD_SATURN`,
//! `IDD_RAMWORKS3`, `IDD_MOCKINGBOARD`, `IDD_TFE_SETTINGS_DIALOG`).

use super::model::{self, SscForm};
use super::pages::{browse_save, combo, path_row};
use super::{HostLists, SettingsDialog, AUX};
use crate::icons::Icon;
use crate::lang;
use crate::theme::widgets::{
    badge, checkbox, field, form_row, hint, icon_button, notice, radio, section, slider, state,
    Answer, ButtonKind, Dialog, Level, LABEL_WIDTH,
};
use crate::theme::{palette, size};
use apple2_cardkit::{OptionKind, OptionValue, Options, RomDesc};
use apple2_config::card::{
    AyChip, HdcFirmware, PrinterDestination, PrinterInk, PrinterPaper, PrinterProfile,
    PrinterRibbon, PrinterTable, PrinterTransport, SlotCardSpec, SoundSockets, Ssi263Chip,
};
use egui::{Context, Ui};
use std::path::PathBuf;

fn ay_chips() -> [(AyChip, &'static str); 5] {
    [
        (AyChip::Empty, lang::current().dongle_empty()),
        (AyChip::Ay8910, "AY8910"),
        (AyChip::Ay8912, "AY8912"),
        (AyChip::Ay8913, "AY8913"),
        (AyChip::Ym2149, "YM2149"),
    ]
}
fn ssi_chips() -> [(Ssi263Chip, &'static str); 3] {
    [
        (Ssi263Chip::Empty, lang::current().dongle_empty()),
        (Ssi263Chip::Ssi263P, "SSI263P"),
        (Ssi263Chip::Ssi263AP, "SSI263AP"),
    ]
}
fn hdc_fw() -> [(HdcFirmware, &'static str); 4] {
    [
        HdcFirmware::Default,
        HdcFirmware::SmartPort,
        HdcFirmware::BlockMode2Devices,
        HdcFirmware::BlockMode4Devices,
    ]
    .map(|f| (f, model::hdc_firmware_label(f)))
}

fn paper_label(k: PrinterPaper) -> &'static str {
    match k {
        PrinterPaper::GreenBar => lang::current().cfg_paper_greenbar(),
        PrinterPaper::BlueBar => lang::current().cfg_paper_bluebar(),
        PrinterPaper::PlainContinuous => lang::current().cfg_paper_plain(),
        PrinterPaper::A4 => lang::current().cfg_paper_a4(),
        PrinterPaper::Letter => lang::current().cfg_paper_letter(),
    }
}

fn table_label(t: PrinterTable) -> &'static str {
    match t {
        PrinterTable::Pc437 => "PC437",
        PrinterTable::Pc850 => "PC850",
        PrinterTable::Pc860 => "PC860",
        PrinterTable::Brascii => "BRASCII",
        PrinterTable::Abicomp => "ABICOMP",
        PrinterTable::Italic => lang::current().table_italic(),
    }
}

fn destination_label(d: PrinterDestination) -> &'static str {
    match d {
        PrinterDestination::VirtualAndFile => lang::current().dest_virtual_file(),
        PrinterDestination::FileOnly => lang::current().dest_file(),
        PrinterDestination::VirtualOnly => lang::current().dest_virtual(),
    }
}

const WIDE: f32 = 620.0;

fn title(spec: &SlotCardSpec) -> &'static str {
    match spec {
        SlotCardSpec::Disk2 { .. } => lang::current().card_disk2(),
        SlotCardSpec::GenericHdd { .. } => lang::current().card_hdc(),
        SlotCardSpec::Ssc { .. } => "Super Serial Card",
        SlotCardSpec::GenericPrinter(_) => lang::current().card_printer(),
        SlotCardSpec::MouseInterface { .. } => lang::current().card_mouse(),
        SlotCardSpec::Saturn128K { .. } => "Saturn",
        SlotCardSpec::RamWorksIII { .. } => "RamWorks III",
        SlotCardSpec::MockingboardC(_) => "Mockingboard",
        SlotCardSpec::Phasor(_) => "Phasor",
        SlotCardSpec::Uthernet { .. } | SlotCardSpec::Uthernet2 { .. } => {
            lang::current().ethernet_settings()
        }
        SlotCardSpec::Module { .. } => super::model::card_name(spec.card_type()),
        _ => lang::current().card_options(),
    }
}

/// The dialogs with file names need more room.
fn width(spec: &SlotCardSpec) -> f32 {
    match spec {
        SlotCardSpec::Disk2 { .. }
        | SlotCardSpec::GenericHdd { .. }
        | SlotCardSpec::GenericPrinter(_)
        | SlotCardSpec::Module { .. } => WIDE,
        _ => size::DIALOG_MD,
    }
}

impl SettingsDialog {
    /// Draws the open card options dialog, if any.
    pub(super) fn draw_sub(&mut self, ctx: &Context) {
        let Some(mut sub) = self.sub.take() else {
            return;
        };
        let hosts = self.hosts().clone();
        let mut spec = if sub.slot == AUX {
            self.draft.aux.card.clone()
        } else {
            self.draft.slots.0[sub.slot].clone()
        };
        let t = lang::current();
        let buttons = [
            (ButtonKind::Secondary, t.cancel()),
            (ButtonKind::Primary, t.ok_button()),
        ];
        let slot = if sub.slot == AUX {
            t.slot_aux().to_string()
        } else {
            t.slot_n(sub.slot)
        };
        let mut changed = self.original.clone();
        if sub.slot == AUX {
            changed.aux.card = spec.clone();
        } else {
            changed.slots.0[sub.slot] = spec.clone();
        }
        let restarts = model::needs_restart(&self.original, &changed);
        let answer = Dialog::new(title(&spec), &buttons)
            .id("card-options")
            .detail(&slot)
            .modal()
            .width(width(&spec))
            .show(ctx, |ui| {
                card_ui(ui, &mut spec, &mut sub.ssc, &hosts);
                if restarts {
                    notice(ui, Level::Warning, t.change_restarts());
                }
            });
        if matches!(answer, Answer::Button(0) | Answer::Dismissed) {
            spec = sub.backup.clone();
        }
        if sub.slot == AUX {
            self.draft.aux.card = spec;
        } else {
            self.draft.slots.0[sub.slot] = spec;
        }
        if answer == Answer::Open {
            self.sub = Some(sub);
        }
    }
}

fn card_ui(ui: &mut Ui, spec: &mut SlotCardSpec, ssc: &mut Option<SscForm>, hosts: &HostLists) {
    let t = lang::current();
    match spec {
        SlotCardSpec::Disk2 {
            firmware_13_sector,
            drives,
        } => {
            section(ui, t.floppy_drives(), |ui| {
                if ui.button(t.swap()).clicked() {
                    let a = drives[0].image.take();
                    drives[0].image = drives[1].image.take();
                    drives[1].image = a;
                }
                for (i, d) in drives.iter_mut().enumerate() {
                    form_row(ui, &t.floppy_n(i + 1), |ui| {
                        path_row(
                            ui,
                            t.disk_image(),
                            &mut d.image,
                            Some((
                                t.disk_images(),
                                &[
                                    "dsk", "do", "po", "nib", "woz", "2mg", "2img", "gz", "zip",
                                    "iie",
                                ],
                            )),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(LABEL_WIDTH + ui.spacing().item_spacing.x);
                        checkbox(ui, &mut d.write_protect, t.write_protect());
                        checkbox(ui, &mut d.connected, t.drive_connected());
                    });
                }
                // "Show status for slots 5 & 6" is global: it lives in the Configuration page,
                // not in this card dialog (GH#1490).
                checkbox(ui, firmware_13_sector, t.sector13());
            });
        }
        SlotCardSpec::GenericHdd { firmware, images } => {
            section(ui, t.hard_disk_drives(), |ui| {
                if ui.button(t.swap_1_2()).clicked() {
                    images.swap(0, 1);
                }
                for (i, img) in images.iter_mut().enumerate() {
                    form_row(ui, &t.hdd_n(i + 1), |ui| {
                        path_row(
                            ui,
                            t.hard_disk_image(),
                            img,
                            Some((
                                t.hard_disk_images(),
                                &["hdv", "po", "2mg", "2img", "gz", "zip", "dsk"],
                            )),
                        );
                    });
                }
                form_row(ui, t.firmware_type(), |ui| {
                    combo(ui, "hdcfw", &hdc_fw(), firmware);
                });
            });
        }
        SlotCardSpec::Ssc { .. } => {
            let Some(form) = ssc else { return };
            section(ui, "SSC", |ui| {
                ui.horizontal(|ui| {
                    radio(ui, &mut form.tcp, false, t.serial_port_radio());
                    radio(ui, &mut form.tcp, true, t.tcp_server());
                });
                if form.tcp {
                    form_row(ui, t.tcp_port(), |ui| {
                        let mut p = u32::from(form.tcp_port);
                        if ui
                            .add(egui::DragValue::new(&mut p).range(1..=65535))
                            .changed()
                        {
                            form.tcp_port = p as u16;
                        }
                    });
                    notice(ui, Level::Warning, model::ssc_tcp_warning());
                } else {
                    form_row(ui, t.serial_port_label(), |ui| {
                        let shown = if form.serial_port.is_empty() {
                            t.none().to_string()
                        } else {
                            form.serial_port.clone()
                        };
                        egui::ComboBox::from_id_salt("serialport")
                            .selected_text(shown)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut form.serial_port, String::new(), t.none());
                                for p in &hosts.serial_ports {
                                    ui.selectable_value(&mut form.serial_port, p.clone(), p);
                                }
                            });
                    });
                    form_row(ui, t.or_type_name(), |ui| {
                        ui.add(
                            field(egui::TextEdit::singleline(&mut form.serial_port))
                                .desired_width(180.0),
                        );
                    });
                }
                checkbox(ui, &mut form.support_dcd, t.support_dcd());
            });
            *spec = form.to_spec();
        }
        SlotCardSpec::GenericPrinter(p) => {
            form_row(ui, t.dump_filename(), |ui| {
                let mut text = p
                    .filename
                    .as_ref()
                    .map(|f| f.display().to_string())
                    .unwrap_or_default();
                if ui
                    .add(
                        field(egui::TextEdit::singleline(&mut text))
                            .desired_width((ui.available_width() - 136.0).max(120.0)),
                    )
                    .changed()
                {
                    p.filename = (!text.is_empty()).then(|| text.clone().into());
                }
                if icon_button(ui, Icon::Folder, t.browse()).clicked() {
                    if let Some(f) = browse_save(t.dump_file_title(), "Printer.txt") {
                        p.filename = Some(f);
                    }
                }
            });
            section(ui, t.virtual_printer_group(), |ui| {
                form_row(ui, t.send_output(), |ui| {
                    for d in PrinterDestination::ALL {
                        radio(ui, &mut p.destination, d, destination_label(d));
                    }
                });
                form_row(ui, t.transport_label(), |ui| {
                    radio(ui, &mut p.transport, PrinterTransport::Auto, t.automatic())
                        .on_hover_text(t.transport_auto_hint());
                    radio(
                        ui,
                        &mut p.transport,
                        PrinterTransport::EightBit,
                        t.eight_bits(),
                    );
                    radio(
                        ui,
                        &mut p.transport,
                        PrinterTransport::SevenBitAppleWin,
                        t.seven_bits(),
                    );
                });
                checkbox(ui, &mut p.auto_open_window, t.auto_open_printer());
                hint(ui, t.file_always_7bit());
            });
            section(ui, t.printer_group(), |ui| {
                form_row(ui, t.printer_profile(), |ui| {
                    radio(ui, &mut p.model, PrinterProfile::Lx310, "Epson LX-310");
                    radio(ui, &mut p.model, PrinterProfile::Jx80, t.model_jx80_cfg());
                });
                hint(ui, t.next_job_note());
                form_row(ui, t.paper(), |ui| {
                    egui::ComboBox::from_id_salt("paper")
                        .selected_text(paper_label(p.paper))
                        .show_ui(ui, |ui| {
                            for k in PrinterPaper::ALL {
                                ui.selectable_value(&mut p.paper, k, paper_label(k));
                            }
                        });
                });
                form_row(ui, t.ribbon_colon(), |ui| {
                    radio(ui, &mut p.ribbon, PrinterRibbon::New, t.ribbon_new_cfg());
                    radio(ui, &mut p.ribbon, PrinterRibbon::Worn, t.ribbon_worn_cfg());
                });
                ui.add_enabled_ui(p.model != PrinterProfile::Jx80, |ui| {
                    form_row(ui, t.ribbon_colour(), |ui| {
                        radio(ui, &mut p.ink, PrinterInk::Black, t.ink_black());
                        radio(ui, &mut p.ink, PrinterInk::Blue, t.ink_blue());
                        radio(ui, &mut p.ink, PrinterInk::Purple, t.ink_purple());
                    });
                })
                .response
                .on_disabled_hover_text(t.jx80_ink_note_cfg());
                form_row(ui, t.character_table(), |ui| {
                    egui::ComboBox::from_id_salt("table")
                        .selected_text(table_label(p.table))
                        .show_ui(ui, |ui| {
                            for t in PrinterTable::ALL {
                                ui.selectable_value(&mut p.table, t, table_label(t));
                            }
                        });
                });
                form_row(ui, t.international_set(), |ui| {
                    let mut c = u32::from(p.country);
                    if ui.add(egui::DragValue::new(&mut c).range(0..=12)).changed() {
                        p.country = c as u8;
                    }
                });
                hint(ui, t.table_note());
            });
            section(ui, t.advanced_group(), |ui| {
                checkbox(ui, &mut p.dump_to_printer, t.dump_to_printer());
                checkbox(ui, &mut p.convert_encoding, t.encoding_conversion());
                checkbox(ui, &mut p.filter_unprintable, t.filter_unprintable());
                checkbox(ui, &mut p.append, t.append_file());
                form_row(ui, t.txt_idle(), |ui| {
                    ui.add(egui::DragValue::new(&mut p.idle_limit).range(1..=3600));
                });
                form_row(ui, t.virtual_idle(), |ui| {
                    ui.add(egui::DragValue::new(&mut p.virtual_idle_limit).range(1..=3600));
                });
            });
        }
        SlotCardSpec::MouseInterface {
            show_crosshair,
            restrict_to_window,
        } => {
            section(ui, t.mouse_ui_group(), |ui| {
                checkbox(ui, show_crosshair, t.show_crosshair());
                checkbox(ui, restrict_to_window, t.restrict_mouse());
            });
        }
        SlotCardSpec::Saturn128K { banks } => {
            section(ui, t.ram_size_kb(), |ui| {
                let mut idx = model::SATURN_BANK_STEPS
                    .iter()
                    .position(|b| b == banks)
                    .unwrap_or(3);
                let steps = model::SATURN_BANK_STEPS;
                if slider(
                    ui,
                    egui::Slider::new(&mut idx, 0..=steps.len() - 1)
                        .custom_formatter(move |v, _| {
                            format!("{}KB", u32::from(steps[v as usize]) * 16)
                        })
                        .show_value(true),
                )
                .changed()
                {
                    *banks = steps[idx];
                }
            });
        }
        SlotCardSpec::RamWorksIII { banks } => {
            section(ui, t.ram_size(), |ui| {
                let steps = model::RW3_BANK_STEPS;
                let mut idx = steps.iter().position(|b| b == banks).unwrap_or(4);
                if slider(
                    ui,
                    egui::Slider::new(&mut idx, 0..=steps.len() - 1).custom_formatter(
                        move |v, _| {
                            let kb = u32::from(steps[v as usize]) * 64;
                            if kb >= 1024 {
                                format!("{}MB", kb / 1024)
                            } else {
                                format!("{kb}KB")
                            }
                        },
                    ),
                )
                .changed()
                {
                    *banks = steps[idx];
                }
            });
        }
        SlotCardSpec::MockingboardC(s) => sockets_ui(ui, s, 2),
        SlotCardSpec::Phasor(s) => sockets_ui(ui, s, 4),
        SlotCardSpec::Uthernet { interface } => ethernet_ui(ui, interface, None, hosts),
        SlotCardSpec::Uthernet2 {
            interface,
            virtual_dns,
        } => ethernet_ui(ui, interface, Some(virtual_dns), hosts),
        SlotCardSpec::Module { id, options } => module_ui(ui, id, options),
        _ => {
            ui.label(t.no_options());
        }
    }
}

/// The options and ROMs a card module declares.
fn module_ui(ui: &mut Ui, id: &str, options: &mut Options) {
    let t = lang::current();
    let Some(module) = apple2_cardkit::find(id) else {
        ui.label(t.unknown_card_module(id));
        return;
    };
    for d in module.options {
        let label = module_text(id, d.label);
        let mut value = options
            .get(d.key)
            .and_then(|v| d.accept(v))
            .unwrap_or_else(|| d.default_value());
        let changed = match (d.kind, &mut value) {
            (OptionKind::Bool { .. }, OptionValue::Bool(b)) => checkbox(ui, b, label).changed(),
            (OptionKind::Int { min, max, .. }, OptionValue::Int(n)) => form_row(ui, label, |ui| {
                ui.add(egui::DragValue::new(n).range(min..=max)).changed()
            }),
            (OptionKind::Choice { choices, .. }, OptionValue::Text(t)) => {
                form_row(ui, label, |ui| {
                    let mut current = choices.iter().find(|(v, _)| v == t).map_or("", |(v, _)| *v);
                    let named: Vec<_> = choices
                        .iter()
                        .map(|(v, n)| (*v, module_text(id, n)))
                        .collect();
                    let changed = combo(ui, d.key, &named, &mut current);
                    if changed {
                        *t = current.to_string();
                    }
                    changed
                })
            }
            (OptionKind::Path { extensions }, OptionValue::Text(t)) => {
                form_row(ui, label, |ui| path_text(ui, label, t, extensions))
            }
            _ => false,
        };
        if changed {
            options.insert(d.key.to_string(), value);
        }
    }
    if module.roms.is_empty() {
        return;
    }
    section(ui, t.roms_group(), |ui| {
        for rom in module.roms {
            rom_row(ui, id, rom, options);
        }
    });
}

/// The text a card module declares in English, in the language in use. A module's names (cards,
/// ROM files, chips) stay as they are; a new option without a translation shows in English.
fn module_text(id: &str, text: &'static str) -> &'static str {
    let t = lang::current();
    match (id, text) {
        ("themill", "Memory map") => t.mill_memory_map(),
        ("themill", "Original") => t.mill_original(),
        ("themill", "OS-9 board") => t.mill_os9(),
        ("themill", "empty socket") => t.empty_socket(),
        ("ad8088", "Memory") => t.ad8088_memory(),
        ("ad8088", "2K on board") => t.ad8088_2k(),
        ("ad8088", "8K on board") => t.ad8088_8k(),
        _ => text,
    }
}

/// One ROM socket: what is in it, the replacement file and what it takes.
fn rom_row(ui: &mut Ui, id: &str, rom: &RomDesc, options: &mut Options) {
    let t = lang::current();
    let name = module_text(id, rom.name);
    let key = rom.option_key();
    let mut path = match options.get(&key) {
        Some(OptionValue::Text(p)) => p.clone(),
        _ => String::new(),
    };
    let found = if path.is_empty() {
        Ok(rom.bytes.len() as u64)
    } else {
        match std::fs::metadata(&path) {
            Ok(m) if rom.sizes.iter().any(|n| *n as u64 == m.len()) => Ok(m.len()),
            Ok(m) => Err(t.rom_wrong_size(m.len())),
            Err(e) => Err(e.to_string()),
        }
    };
    ui.horizontal(|ui| {
        ui.label(name);
        if path.is_empty() {
            state(
                ui,
                if rom.bytes.is_empty() {
                    t.dongle_empty()
                } else {
                    t.rom_embedded_state()
                },
            );
        } else {
            badge(ui, t.rom_custom_badge());
        }
        if let Some(size) = found.as_ref().ok().filter(|n| **n > 0) {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let original = path.is_empty() && rom.original;
                let origin = if original {
                    t.rom_original_word()
                } else {
                    t.rom_not_original_word()
                };
                hint(ui, t.rom_size_line(*size, origin));
            });
        }
    });
    if ui
        .horizontal(|ui| path_text(ui, name, &mut path, &["rom", "bin"]))
        .inner
    {
        if path.is_empty() {
            options.remove(&key);
        } else {
            options.insert(key, OptionValue::Text(path));
        }
    }
    match found {
        Ok(_) => {
            let sizes: Vec<String> = rom.sizes.iter().map(|n| n.to_string()).collect();
            let sizes = sizes.join(&format!(" {} ", t.rom_or()));
            let without = match rom.bytes.is_empty() {
                true => t.rom_no_rom(),
                false => t.rom_embedded_word(),
            };
            hint(ui, t.rom_takes(&sizes, without));
        }
        Err(e) => error_text(ui, &e),
    }
}

fn error_text(ui: &mut Ui, text: &str) {
    let color = palette(ui.visuals()).error;
    ui.label(egui::RichText::new(text).small().color(color));
}

/// [`path_row`] for a path kept as text.
fn path_text(ui: &mut Ui, title: &str, text: &mut String, extensions: &[&str]) -> bool {
    let mut path = (!text.is_empty()).then(|| PathBuf::from(text.as_str()));
    let filter = (!extensions.is_empty()).then_some((lang::current().files_filter(), extensions));
    let changed = path_row(ui, title, &mut path, filter);
    if changed {
        *text = path.map_or_else(String::new, |p| p.to_string_lossy().into_owned());
    }
    changed
}

fn sockets_ui(ui: &mut Ui, s: &mut SoundSockets, ay_count: usize) {
    let t = lang::current();
    section(ui, t.speech_group(), |ui| {
        form_row(ui, t.ssi_main(), |ui| {
            combo(ui, "ssi1", &ssi_chips(), &mut s.ssi263[1]);
        });
        form_row(ui, t.ssi_unused(), |ui| {
            combo(ui, "ssi0", &ssi_chips(), &mut s.ssi263[0]);
        });
        checkbox(ui, &mut s.sc01, "SC-01");
    });
    section(ui, t.sound_chips(), |ui| {
        for i in 0..ay_count {
            form_row(ui, &t.ay_socket(i + 1), |ui| {
                combo(ui, &format!("ay{i}"), &ay_chips(), &mut s.ay[i]);
            });
        }
    });
}

fn ethernet_ui(
    ui: &mut Ui,
    interface: &mut String,
    virtual_dns: Option<&mut bool>,
    hosts: &HostLists,
) {
    let t = lang::current();
    form_row(ui, t.interface(), |ui| {
        let shown = if interface.is_empty() {
            t.none().to_string()
        } else {
            interface.clone()
        };
        egui::ComboBox::from_id_salt("tfeif")
            .width(260.0)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(interface, String::new(), t.none());
                for (name, desc) in &hosts.interfaces {
                    let label = if desc.is_empty() {
                        name.clone()
                    } else {
                        format!("{name} - {desc}")
                    };
                    ui.selectable_value(interface, name.clone(), label);
                }
            });
    });
    form_row(ui, t.or_type_name(), |ui| {
        ui.add(field(egui::TextEdit::singleline(interface)).desired_width(200.0));
    });
    if let Some(dns) = virtual_dns {
        checkbox(ui, dns, t.virtual_dns());
    }
    section(ui, "Npcap / libpcap", |ui| {
        ui.label(t.pcap_note());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_card_has_a_title() {
        use apple2_config::CardType;
        for ty in [
            CardType::Disk2,
            CardType::GenericHdd,
            CardType::Ssc,
            CardType::GenericPrinter,
            CardType::MockingboardC,
            CardType::MouseInterface,
            CardType::Phasor,
            CardType::Saturn128K,
            CardType::Uthernet,
            CardType::Uthernet2,
            CardType::RamWorksIII,
        ] {
            let other = lang::current().card_options();
            assert_ne!(title(&SlotCardSpec::new(ty)), other, "{ty:?}");
        }
    }
}
