//! Per-card option dialogs behind the "..." buttons of the Slots page (`IDD_SSC`, `IDD_PRINTER`,
//! `IDD_FLOPPY_DISK_DRIVES`, `IDD_HARD_DISK_DRIVES`, `IDD_MOUSECARD`, `IDD_SATURN`,
//! `IDD_RAMWORKS3`, `IDD_MOCKINGBOARD`, `IDD_TFE_SETTINGS_DIALOG`).

use super::model::{self, SscForm};
use super::pages::{browse_save, combo, path_row};
use super::{HostLists, SettingsDialog, AUX};
use crate::icons::Icon;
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

const AY_CHIPS: [(AyChip, &str); 5] = [
    (AyChip::Empty, "Empty"),
    (AyChip::Ay8910, "AY8910"),
    (AyChip::Ay8912, "AY8912"),
    (AyChip::Ay8913, "AY8913"),
    (AyChip::Ym2149, "YM2149"),
];
const SSI_CHIPS: [(Ssi263Chip, &str); 3] = [
    (Ssi263Chip::Empty, "Empty"),
    (Ssi263Chip::Ssi263P, "SSI263P"),
    (Ssi263Chip::Ssi263AP, "SSI263AP"),
];
const HDC_FW: [(HdcFirmware, &str); 4] = [
    (HdcFirmware::Default, "Default"),
    (HdcFirmware::SmartPort, "SmartPort"),
    (HdcFirmware::BlockMode2Devices, "Block mode (2 devices)"),
    (HdcFirmware::BlockMode4Devices, "Block mode (4 devices)"),
];

fn paper_label(k: PrinterPaper) -> &'static str {
    match k {
        PrinterPaper::GreenBar => "Green-bar continuous form 9.5\" x 11\"",
        PrinterPaper::BlueBar => "Blue-bar continuous form 9.5\" x 11\"",
        PrinterPaper::PlainContinuous => "Plain continuous 9.5\" x 11\"",
        PrinterPaper::A4 => "A4 sheet",
        PrinterPaper::Letter => "Letter sheet",
    }
}

fn table_label(t: PrinterTable) -> &'static str {
    match t {
        PrinterTable::Pc437 => "PC437",
        PrinterTable::Pc850 => "PC850",
        PrinterTable::Pc860 => "PC860",
        PrinterTable::Brascii => "BRASCII",
        PrinterTable::Abicomp => "ABICOMP",
        PrinterTable::Italic => "Italic",
    }
}

fn destination_label(d: PrinterDestination) -> &'static str {
    match d {
        PrinterDestination::VirtualAndFile => "Virtual printer + file",
        PrinterDestination::FileOnly => "File only",
        PrinterDestination::VirtualOnly => "Virtual printer only",
    }
}

const WIDE: f32 = 620.0;

fn title(spec: &SlotCardSpec) -> &'static str {
    match spec {
        SlotCardSpec::Disk2 { .. } => "Disk II interface",
        SlotCardSpec::GenericHdd { .. } => "Hard Disk Controller",
        SlotCardSpec::Ssc { .. } => "Super Serial Card",
        SlotCardSpec::GenericPrinter(_) => "Printer Card",
        SlotCardSpec::MouseInterface { .. } => "Mouse Card",
        SlotCardSpec::Saturn128K { .. } => "Saturn",
        SlotCardSpec::RamWorksIII { .. } => "RamWorks III",
        SlotCardSpec::MockingboardC(_) => "Mockingboard",
        SlotCardSpec::Phasor(_) => "Phasor",
        SlotCardSpec::Uthernet { .. } | SlotCardSpec::Uthernet2 { .. } => "Ethernet Settings",
        SlotCardSpec::Module { .. } => super::model::card_name(spec.card_type()),
        _ => "Card options",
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
        let buttons = [
            (ButtonKind::Secondary, "Cancel"),
            (ButtonKind::Primary, "OK"),
        ];
        let slot = if sub.slot == AUX {
            "SLOT AUX".to_string()
        } else {
            format!("SLOT {}", sub.slot)
        };
        let mut changed = self.original.clone();
        if sub.slot == AUX {
            changed.aux.card = spec.clone();
        } else {
            changed.slots.0[sub.slot] = spec.clone();
        }
        let restarts = model::needs_restart(&self.original, &changed);
        let answer = Dialog::new(title(&spec), &buttons)
            .detail(&slot)
            .modal()
            .width(width(&spec))
            .show(ctx, |ui| {
                card_ui(ui, &mut spec, &mut sub.ssc, &hosts);
                if restarts {
                    notice(
                        ui,
                        Level::Warning,
                        "Changing this card restarts the machine when the configuration is applied.",
                    );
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
    match spec {
        SlotCardSpec::Disk2 {
            firmware_13_sector,
            drives,
        } => {
            section(ui, "Floppy Disk Drives", |ui| {
                if ui.button("Swap").clicked() {
                    let a = drives[0].image.take();
                    drives[0].image = drives[1].image.take();
                    drives[1].image = a;
                }
                for (i, d) in drives.iter_mut().enumerate() {
                    form_row(ui, &format!("Floppy {}:", i + 1), |ui| {
                        path_row(
                            ui,
                            "Disk image",
                            &mut d.image,
                            Some((
                                "Disk images",
                                &[
                                    "dsk", "do", "po", "nib", "woz", "2mg", "2img", "gz", "zip",
                                    "iie",
                                ],
                            )),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(LABEL_WIDTH + ui.spacing().item_spacing.x);
                        checkbox(ui, &mut d.write_protect, "Write protect");
                        checkbox(ui, &mut d.connected, "Drive connected");
                    });
                }
                // "Show status for slots 5 & 6" is global: it lives in the Configuration page,
                // not in this card dialog (GH#1490).
                checkbox(ui, firmware_13_sector, "13-sector Firmware");
            });
        }
        SlotCardSpec::GenericHdd { firmware, images } => {
            section(ui, "Hard Disk Drives", |ui| {
                if ui.button("Swap 1 and 2").clicked() {
                    images.swap(0, 1);
                }
                for (i, img) in images.iter_mut().enumerate() {
                    form_row(ui, &format!("HDD {}:", i + 1), |ui| {
                        path_row(
                            ui,
                            "Hard disk image",
                            img,
                            Some((
                                "Hard disk images",
                                &["hdv", "po", "2mg", "2img", "gz", "zip", "dsk"],
                            )),
                        );
                    });
                }
                form_row(ui, "Firmware type:", |ui| {
                    combo(ui, "hdcfw", &HDC_FW, firmware);
                });
            });
        }
        SlotCardSpec::Ssc { .. } => {
            let Some(form) = ssc else { return };
            section(ui, "SSC", |ui| {
                ui.horizontal(|ui| {
                    radio(ui, &mut form.tcp, false, "Serial port");
                    radio(ui, &mut form.tcp, true, "TCP server");
                });
                if form.tcp {
                    form_row(ui, "TCP port:", |ui| {
                        let mut p = u32::from(form.tcp_port);
                        if ui
                            .add(egui::DragValue::new(&mut p).range(1..=65535))
                            .changed()
                        {
                            form.tcp_port = p as u16;
                        }
                    });
                    notice(ui, Level::Warning, model::SSC_TCP_WARNING);
                } else {
                    form_row(ui, "Serial port:", |ui| {
                        let shown = if form.serial_port.is_empty() {
                            "(none)".to_string()
                        } else {
                            form.serial_port.clone()
                        };
                        egui::ComboBox::from_id_salt("serialport")
                            .selected_text(shown)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut form.serial_port, String::new(), "(none)");
                                for p in &hosts.serial_ports {
                                    ui.selectable_value(&mut form.serial_port, p.clone(), p);
                                }
                            });
                    });
                    form_row(ui, "or type a name:", |ui| {
                        ui.add(
                            field(egui::TextEdit::singleline(&mut form.serial_port))
                                .desired_width(180.0),
                        );
                    });
                }
                checkbox(
                    ui,
                    &mut form.support_dcd,
                    "Support DCD (modem control lines)",
                );
            });
            *spec = form.to_spec();
        }
        SlotCardSpec::GenericPrinter(p) => {
            form_row(ui, "Printer dump filename:", |ui| {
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
                if icon_button(ui, Icon::Folder, "Browse...").clicked() {
                    if let Some(f) = browse_save("Printer dump file", "Printer.txt") {
                        p.filename = Some(f);
                    }
                }
            });
            section(ui, "Virtual printer", |ui| {
                form_row(ui, "Send output to:", |ui| {
                    for d in PrinterDestination::ALL {
                        radio(ui, &mut p.destination, d, destination_label(d));
                    }
                });
                form_row(ui, "Transport:", |ui| {
                    radio(ui, &mut p.transport, PrinterTransport::Auto, "Automatic").on_hover_text(
                        "Text sent through the card's firmware (PR#1, PRINT, LIST) loses bit 7; \
                             programs writing the port directly (graphics) send all 8 bits",
                    );
                    radio(ui, &mut p.transport, PrinterTransport::EightBit, "8 bits");
                    radio(
                        ui,
                        &mut p.transport,
                        PrinterTransport::SevenBitAppleWin,
                        "7 bits (AppleWin)",
                    );
                });
                checkbox(
                    ui,
                    &mut p.auto_open_window,
                    "Open the printer window at the first byte printed",
                );
                hint(
                    ui,
                    "The file above (Printer.txt) always receives 7-bit, filtered text.",
                );
            });
            section(ui, "Printer", |ui| {
                form_row(ui, "Printer profile:", |ui| {
                    radio(ui, &mut p.model, PrinterProfile::Lx310, "Epson LX-310");
                    radio(
                        ui,
                        &mut p.model,
                        PrinterProfile::Jx80,
                        "Epson JX-80 (colour)",
                    );
                });
                hint(
                    ui,
                    "Profile, paper and ribbon changes apply from the next print job.",
                );
                form_row(ui, "Paper", |ui| {
                    egui::ComboBox::from_id_salt("Paper")
                        .selected_text(paper_label(p.paper))
                        .show_ui(ui, |ui| {
                            for k in PrinterPaper::ALL {
                                ui.selectable_value(&mut p.paper, k, paper_label(k));
                            }
                        });
                });
                form_row(ui, "Ribbon:", |ui| {
                    radio(ui, &mut p.ribbon, PrinterRibbon::New, "New");
                    radio(ui, &mut p.ribbon, PrinterRibbon::Worn, "Worn");
                });
                ui.add_enabled_ui(p.model != PrinterProfile::Jx80, |ui| {
                    form_row(ui, "Ribbon colour:", |ui| {
                        radio(ui, &mut p.ink, PrinterInk::Black, "Black");
                        radio(ui, &mut p.ink, PrinterInk::Blue, "Blue");
                        radio(ui, &mut p.ink, PrinterInk::Purple, "Purple");
                    });
                })
                .response
                .on_disabled_hover_text(
                    "The JX-80 takes its colours from the program (ESC r); the ribbon colour \
                     does not apply.",
                );
                form_row(ui, "Character table", |ui| {
                    egui::ComboBox::from_id_salt("Character table")
                        .selected_text(table_label(p.table))
                        .show_ui(ui, |ui| {
                            for t in PrinterTable::ALL {
                                ui.selectable_value(&mut p.table, t, table_label(t));
                            }
                        });
                });
                form_row(ui, "International set (ESC R):", |ui| {
                    let mut c = u32::from(p.country);
                    if ui.add(egui::DragValue::new(&mut c).range(0..=12)).changed() {
                        p.country = c as u8;
                    }
                });
                hint(ui, "The program can change the table (ESC t, ESC R); ESC @ restores the printer's own.");
            });
            section(ui, "Advanced", |ui| {
                checkbox(
                    ui,
                    &mut p.dump_to_printer,
                    "Dump to printer (use with caution)",
                );
                checkbox(
                    ui,
                    &mut p.convert_encoding,
                    "Encoding conversion for clones",
                );
                checkbox(
                    ui,
                    &mut p.filter_unprintable,
                    "Filter unprintable characters",
                );
                checkbox(ui, &mut p.append, "Append to print file");
                form_row(
                    ui,
                    "Printer.txt: close the file after idle (seconds):",
                    |ui| {
                        ui.add(egui::DragValue::new(&mut p.idle_limit).range(1..=3600));
                    },
                );
                form_row(
                    ui,
                    "Virtual printer: finish the job after idle (seconds):",
                    |ui| {
                        ui.add(egui::DragValue::new(&mut p.virtual_idle_limit).range(1..=3600));
                    },
                );
            });
        }
        SlotCardSpec::MouseInterface {
            show_crosshair,
            restrict_to_window,
        } => {
            section(ui, "UI", |ui| {
                checkbox(ui, show_crosshair, "Show crosshairs in window's frame");
                checkbox(ui, restrict_to_window, "Restrict mouse to Apple window");
            });
        }
        SlotCardSpec::Saturn128K { banks } => {
            section(ui, "RAM Size (KB)", |ui| {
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
            section(ui, "RAM Size", |ui| {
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
            ui.label("This card has no options.");
        }
    }
}

/// The options and ROMs a card module declares.
fn module_ui(ui: &mut Ui, id: &str, options: &mut Options) {
    let Some(module) = apple2_cardkit::find(id) else {
        ui.label(format!("Unknown card module '{id}'."));
        return;
    };
    for d in module.options {
        let mut value = options
            .get(d.key)
            .and_then(|v| d.accept(v))
            .unwrap_or_else(|| d.default_value());
        let changed = match (d.kind, &mut value) {
            (OptionKind::Bool { .. }, OptionValue::Bool(b)) => checkbox(ui, b, d.label).changed(),
            (OptionKind::Int { min, max, .. }, OptionValue::Int(n)) => {
                form_row(ui, d.label, |ui| {
                    ui.add(egui::DragValue::new(n).range(min..=max)).changed()
                })
            }
            (OptionKind::Choice { choices, .. }, OptionValue::Text(t)) => {
                form_row(ui, d.label, |ui| {
                    let mut current = choices.iter().find(|(v, _)| v == t).map_or("", |(v, _)| *v);
                    let changed = combo(ui, d.key, choices, &mut current);
                    if changed {
                        *t = current.to_string();
                    }
                    changed
                })
            }
            (OptionKind::Path { extensions }, OptionValue::Text(t)) => {
                form_row(ui, d.label, |ui| path_text(ui, d.label, t, extensions))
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
    section(ui, "ROMs", |ui| {
        for rom in module.roms {
            rom_row(ui, rom, options);
        }
    });
}

/// One ROM socket: what is in it, the replacement file and what it takes.
fn rom_row(ui: &mut Ui, rom: &RomDesc, options: &mut Options) {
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
            Ok(m) => Err(format!("{} bytes: wrong size", m.len())),
            Err(e) => Err(e.to_string()),
        }
    };
    ui.horizontal(|ui| {
        ui.label(rom.name);
        if path.is_empty() {
            state(
                ui,
                if rom.bytes.is_empty() {
                    "Empty"
                } else {
                    "Embedded"
                },
            );
        } else {
            badge(ui, "Custom");
        }
        if let Some(size) = found.as_ref().ok().filter(|n| **n > 0) {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let original = path.is_empty() && rom.original;
                let origin = if original {
                    "original"
                } else {
                    "not the original"
                };
                hint(ui, format!("{size} bytes, {origin}"));
            });
        }
    });
    if ui
        .horizontal(|ui| path_text(ui, rom.name, &mut path, &["rom", "bin"]))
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
            let sizes = sizes.join(" or ");
            let without = match rom.bytes.is_empty() {
                true => "no ROM in this socket",
                false => "embedded",
            };
            hint(ui, format!("Takes {sizes} bytes. Empty = {without}."));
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
    let filter = (!extensions.is_empty()).then_some(("Files", extensions));
    let changed = path_row(ui, title, &mut path, filter);
    if changed {
        *text = path.map_or_else(String::new, |p| p.to_string_lossy().into_owned());
    }
    changed
}

fn sockets_ui(ui: &mut Ui, s: &mut SoundSockets, ay_count: usize) {
    section(ui, "Speech", |ui| {
        form_row(ui, "SSI263  $Cs40 (main):", |ui| {
            combo(ui, "ssi1", &SSI_CHIPS, &mut s.ssi263[1]);
        });
        form_row(ui, "SSI263  $Cs20 (unused):", |ui| {
            combo(ui, "ssi0", &SSI_CHIPS, &mut s.ssi263[0]);
        });
        checkbox(ui, &mut s.sc01, "SC-01");
    });
    section(ui, "Sound chips", |ui| {
        for i in 0..ay_count {
            form_row(ui, &format!("AY socket {}:", i + 1), |ui| {
                combo(ui, &format!("ay{i}"), &AY_CHIPS, &mut s.ay[i]);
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
    form_row(ui, "Interface", |ui| {
        let shown = if interface.is_empty() {
            "(none)".to_string()
        } else {
            interface.clone()
        };
        egui::ComboBox::from_id_salt("tfeif")
            .width(260.0)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(interface, String::new(), "(none)");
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
    form_row(ui, "or type a name:", |ui| {
        ui.add(field(egui::TextEdit::singleline(interface)).desired_width(200.0));
    });
    if let Some(dns) = virtual_dns {
        checkbox(ui, dns, "Virtual DNS");
    }
    section(ui, "Npcap / libpcap", |ui| {
        ui.label(
            "The Uthernet cards send raw Ethernet frames through Npcap (Windows) or libpcap (Linux, macOS). \
             Install it and run with enough privileges to capture, otherwise the card has no network.",
        );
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
            assert_ne!(title(&SlotCardSpec::new(ty)), "Card options", "{ty:?}");
        }
    }
}
