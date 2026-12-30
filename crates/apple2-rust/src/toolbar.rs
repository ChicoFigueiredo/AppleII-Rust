//! Toolbar model (AppleWin's button column: Help, Run, Drive 1, Drive 2, Swap, Full screen,
//! Debug, Settings) and the status text. egui drawing lives in [`crate::ui`]; this part is pure.

use crate::actions::Action;
use crate::backend::{DriveActivity, DriveStatus};
use crate::emu::EmuStatus;
use crate::icons::Icon;
use crate::lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Saved machines: the first key. Not in [`Button::ALL`] and without an F-key.
    Machines,
    Help,
    Run,
    Drive1,
    Drive2,
    Swap,
    Fullscreen,
    Debug,
    Settings,
    /// Not in [`Button::ALL`] (F1..F8): these two are F11 and F12.
    SaveState,
    LoadState,
    /// Printer Center (virtual printer window). Not in [`Button::ALL`]: it exists only while a
    /// Generic Printer is configured, and it has no F-key (F9 is the video mode in AppleWin).
    Printer,
}

impl Button {
    /// In AppleWin's order: F1..F8.
    pub const ALL: [Button; 8] = [
        Button::Help,
        Button::Run,
        Button::Drive1,
        Button::Drive2,
        Button::Swap,
        Button::Fullscreen,
        Button::Debug,
        Button::Settings,
    ];

    /// `None` for the Printer button: F9..F12 already do other things in AppleWin.
    pub fn fkey(self) -> Option<u8> {
        match self {
            Button::SaveState => return Some(11),
            Button::LoadState => return Some(12),
            _ => {}
        }
        Button::ALL
            .iter()
            .position(|b| *b == self)
            .map(|i| i as u8 + 1)
    }

    /// The name written on the key.
    pub fn label(self) -> &'static str {
        let t = lang::current();
        match self {
            Button::Machines => t.tool_machines(),
            Button::Help => t.tool_help(),
            Button::Run => t.tool_run(),
            Button::Drive1 => t.tool_drive1(),
            Button::Drive2 => t.tool_drive2(),
            Button::Swap => t.tool_swap(),
            Button::Fullscreen => t.tool_fullscreen(),
            Button::Debug => t.tool_debug(),
            Button::Settings => t.tool_settings(),
            Button::SaveState => t.tool_save(),
            Button::LoadState => t.tool_load(),
            Button::Printer => t.tool_printer(),
        }
    }

    /// The name in the tooltip: the whole one where the key has no room for it.
    pub fn tip(self) -> &'static str {
        match self {
            Button::SaveState => lang::current().tip_save(),
            Button::LoadState => lang::current().tip_load(),
            _ => self.label(),
        }
    }

    /// The toolbar icon; RUN varies with the model like AppleWin's `CreateGdiObjects`.
    pub fn icon(self, model: &str) -> Icon {
        match self {
            Button::Machines => Icon::Machines,
            Button::Help => Icon::Help,
            Button::Run => Icon::run_for_model(model),
            Button::Drive1 => Icon::Drive1,
            Button::Drive2 => Icon::Drive2,
            Button::Swap => Icon::DriveSwap,
            Button::Fullscreen => Icon::Fullscreen,
            Button::Debug => Icon::Debug,
            Button::Settings => Icon::Setup,
            Button::SaveState => Icon::SaveState,
            Button::LoadState => Icon::LoadState,
            Button::Printer => Icon::Printer,
        }
    }

    /// The action a click triggers (the same as the F-key).
    pub fn action(self) -> Action {
        match self {
            Button::Machines => Action::Machines,
            Button::Help => Action::Help,
            Button::Run => Action::Reboot,
            Button::Drive1 => Action::DriveSelect(0),
            Button::Drive2 => Action::DriveSelect(1),
            Button::Swap => Action::SwapDrives,
            Button::Fullscreen => Action::ToggleFullscreen,
            Button::Debug => Action::ToggleDebugger,
            Button::Settings => Action::Settings,
            Button::SaveState => Action::SaveState,
            Button::LoadState => Action::LoadState,
            Button::Printer => Action::PrinterCenter,
        }
    }
}

/// Where a dropped disk image goes (WinFrame.cpp `WM_DROPFILES`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropTarget {
    /// 0 or 1.
    pub drive: usize,
    /// AppleWin presses the Run button (reboot) unless the file was dropped on the Drive 1
    /// button.
    pub reboot: bool,
}

/// `cursor`: pointer position (points) when the file arrived; `rects`: the Drive 1 / Drive 2
/// buttons. Outside both (or with the toolbar hidden): drive 1, with a reboot.
pub fn drop_target(cursor: Option<(f32, f32)>, rects: [Option<egui::Rect>; 2]) -> DropTarget {
    let inside = |r: Option<egui::Rect>| match (cursor, r) {
        (Some((x, y)), Some(r)) => r.contains(egui::pos2(x, y)),
        _ => false,
    };
    let on_drive2 = inside(rects[1]);
    DropTarget {
        drive: usize::from(on_drive2),
        reboot: !inside(rects[0]),
    }
}

/// The command for a dropped disk: insert (the file's own write-protect attribute decides), then
/// reboot if the target says so and the disk was accepted.
pub fn drop_command(t: &DropTarget, path: std::path::PathBuf) -> crate::emu::Command {
    crate::emu::Command::DropDisk {
        drive: t.drive,
        path,
        reboot: t.reboot,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Led {
    Off,
    /// Green: motor on, reading.
    Green,
    /// Red: writing.
    Red,
}

pub fn led(d: &DriveStatus) -> Led {
    match d.activity {
        DriveActivity::Off => Led::Off,
        DriveActivity::Read => Led::Green,
        DriveActivity::Write => Led::Red,
    }
}

/// Disk LED icon: off, read (green), write (red) or, reading a write-protected disk, orange.
pub fn led_icon(d: &DriveStatus) -> Icon {
    match led(d) {
        Led::Off => Icon::LedOff,
        Led::Green if d.write_protected => Icon::LedProtected,
        Led::Green => Icon::LedRead,
        Led::Red => Icon::LedWrite,
    }
}

/// "Drive 1: T17 S05 DOS33.dsk" (AppleWin shows track and sector in decimal; "S??" when the
/// guest OS does not say, see [`crate::backend::guest_sector`]).
pub fn drive_text(n: usize, d: &DriveStatus, sector: Option<u8>) -> String {
    let t = lang::current();
    if !d.present {
        return t.drive_absent(n + 1);
    }
    let image = d.image.as_deref().unwrap_or(t.empty_paren());
    let sector = sector.map_or("??".to_string(), |s| format!("{s:2}"));
    format!(
        "{}: T{:2} S{sector} {}{}",
        t.drive_title(n + 1),
        d.track,
        image,
        if d.write_protected { " [WP]" } else { "" }
    )
}

/// What sets the machine apart from its normal running, if anything.
pub fn mode_label(s: &EmuStatus) -> Option<&str> {
    let t = lang::current();
    if s.paused {
        Some(t.paused())
    } else if s.debugger_active || s.stepping {
        Some(t.debugger())
    } else if s.full_speed {
        Some(t.max_speed())
    } else if s.speed_label != "1.0x" && !s.speed_label.is_empty() {
        Some(&s.speed_label)
    } else {
        None
    }
}

/// Window title, like AppleWin's `GetAppModeTitle` text: model, mode, speed.
pub fn title(s: &EmuStatus) -> String {
    let mut t = format!("AppleII-Rust - {}", s.model);
    // GetAppleWindowTitle (Utilities.cpp:507-514): the video mode is part of the title, always,
    // not only after F9 (GH#343: the Win32 title lost it after a full-screen round trip).
    if !s.video.is_empty() {
        t.push_str(&format!(" - {}", s.video));
    }
    if let Some(mode) = mode_label(s) {
        t.push_str(&format!(" - {mode}"));
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_follow_function_keys() {
        assert_eq!(Button::Help.fkey(), Some(1));
        assert_eq!(Button::Drive2.fkey(), Some(4));
        assert_eq!(Button::Settings.fkey(), Some(8));
        // F9 is the video mode: the Printer button has no F-key and is not in the AppleWin column.
        assert_eq!(Button::Printer.fkey(), None);
        assert_eq!(Button::Machines.fkey(), None);
        assert!(!Button::ALL.contains(&Button::Machines));
        assert!(!Button::ALL.contains(&Button::Printer));
        // Every F1-F8 binding in `actions` matches the toolbar button of the same number.
        use crate::keymap::{HostKey, Mods};
        for b in Button::ALL
            .into_iter()
            .chain([Button::SaveState, Button::LoadState])
        {
            let key = HostKey::F(b.fkey().unwrap());
            assert_eq!(
                crate::actions::action_for(key, Mods::default()),
                Some(b.action()),
                "{b:?}"
            );
        }
    }

    #[test]
    fn led_and_drive_text() {
        let d = DriveStatus {
            present: true,
            image: Some("DOS33.dsk".into()),
            track: 17,
            activity: DriveActivity::Write,
            write_protected: true,
        };
        assert_eq!(led(&d), Led::Red);
        assert_eq!(drive_text(0, &d, None), "Drive 1: T17 S?? DOS33.dsk [WP]");
        assert_eq!(
            drive_text(0, &d, Some(5)),
            "Drive 1: T17 S 5 DOS33.dsk [WP]"
        );
        assert_eq!(drive_text(1, &DriveStatus::default(), None), "Drive 2: -");
    }

    #[test]
    fn title_reflects_mode() {
        let mut s = EmuStatus {
            model: "Apple2eEnhanced".into(),
            speed_label: "1.0x".into(),
            ..Default::default()
        };
        assert_eq!(title(&s), "AppleII-Rust - Apple2eEnhanced");
        s.paused = true;
        assert!(title(&s).ends_with("PAUSED"));
        s.paused = false;
        s.full_speed = true;
        assert!(title(&s).ends_with("MAX SPEED"));
    }

    /// GH#343: F6 (full screen), F2, F6 again must not lose the video mode in the title.
    #[test]
    fn title_keeps_the_video_mode_across_fullscreen_round_trip() {
        use crate::actions::{action_for, Action};
        use crate::keymap::{HostKey, Mods};
        let s = EmuStatus {
            model: "Apple2eEnhanced".into(),
            video: "Color (NTSC Monitor)".into(),
            speed_label: "1.0x".into(),
            ..Default::default()
        };
        let before = title(&s);
        assert_eq!(
            before,
            "AppleII-Rust - Apple2eEnhanced - Color (NTSC Monitor)"
        );
        let m = Mods::default();
        assert_eq!(action_for(HostKey::F(6), m), Some(Action::ToggleFullscreen));
        assert_eq!(action_for(HostKey::F(2), m), Some(Action::Reboot));
        assert_eq!(title(&s), before);
    }
}
