//! The running program's side of the saved machines ([`apple2_config::machines`]): which
//! directory is in use, keeping the command line out of what is saved, and the names and tips of
//! the built-in ones in the interface's language. No egui in here.

use crate::lang::Lang;
use crate::msdos;
use apple2_config::machines::{without_overrides, Builtin, MachineStore};
use apple2_config::Settings;
use std::path::Path;

pub fn builtin_name(lang: Lang, b: Builtin) -> &'static str {
    match b {
        Builtin::Apple2e => lang.builtin_apple2e(),
        Builtin::RamWorks => lang.builtin_ramworks(),
        Builtin::SoftCard => lang.builtin_softcard(),
        Builtin::AppliCard => lang.builtin_applicard(),
        Builtin::Ad8088 => lang.builtin_ad8088(),
        Builtin::Mill => lang.builtin_mill(),
    }
}

/// What the user has to insert, for the machines that need a third-party disk.
pub fn builtin_hint(lang: Lang, b: Builtin) -> Option<&'static str> {
    match b {
        Builtin::Apple2e | Builtin::RamWorks => None,
        Builtin::SoftCard => Some(lang.hint_softcard()),
        Builtin::AppliCard => Some(lang.hint_applicard()),
        Builtin::Ad8088 => Some(lang.hint_ad8088()),
        Builtin::Mill => Some(lang.hint_mill()),
    }
}

#[derive(Default)]
pub struct Session {
    pub store: Option<MachineStore>,
    /// The configuration as loaded and with the command line on top, while the machine the
    /// program started with is running.
    overlay: Option<Box<(Settings, Settings)>>,
}

impl Session {
    /// Opens the machines beside `settings_file`, making `settings` belong to one of them (and
    /// saving it when that changes it). The `String` is a warning to show.
    pub fn start(
        settings: &mut Settings,
        settings_file: &Path,
        lang: Lang,
    ) -> (Session, Option<String>) {
        let store = MachineStore::beside(settings_file);
        let name = |b| builtin_name(lang, b).to_string();
        let error = match store.adopt(settings, lang.my_apple(), name) {
            Ok(true) => settings
                .save(settings_file)
                .err()
                .map(|e| lang.could_not_save_settings(&e)),
            Ok(false) => None,
            Err(e) => Some(lang.machine_error(&e)),
        };
        if let Some(dir) = settings_file.parent() {
            msdos::restore(settings, dir);
        }
        let session = Session {
            store: Some(store),
            overlay: None,
        };
        (session, error)
    }

    /// The machines beside a settings file that could not be read: nothing is written for now.
    pub fn without_adopting(settings_file: &Path) -> Session {
        Session {
            store: Some(MachineStore::beside(settings_file)),
            overlay: None,
        }
    }

    /// The command line turned `base` into `overlaid`, for this run only.
    pub fn set_overlay(&mut self, base: Settings, overlaid: Settings) {
        if base != overlaid {
            self.overlay = Some(Box::new((base, overlaid)));
        }
    }

    /// `running` as it goes to disk: without what only the command line put in the machine.
    pub fn persisted(&self, running: &Settings) -> Settings {
        match &self.overlay {
            Some(o) => without_overrides(running, &o.0, &o.1),
            None => running.clone(),
        }
    }

    /// Saves the settings file and the current machine's.
    pub fn save(&self, running: &Settings, settings_file: &Path) -> Result<(), String> {
        let s = self.persisted(running);
        s.save(settings_file).map_err(|e| e.to_string())?;
        match &self.store {
            Some(store) => store.sync(&s).map_err(|e| e.to_string()),
            None => Ok(()),
        }
    }

    /// The configuration with machine `id` in force. What the running machine had stays in its
    /// own file; the command line does not follow into the new one.
    pub fn switch(&mut self, running: &Settings, id: &str) -> Result<Settings, String> {
        let store = self
            .store
            .as_ref()
            .ok_or(crate::lang::current().no_machines_dir())?;
        let mut s = store
            .switch(&self.persisted(running), id)
            .map_err(|e| e.to_string())?;
        // `-s7-empty-on-exit` was about the machine left behind
        s.storage.slot7_empty_on_exit = false;
        if let Some(dir) = store.dir().parent() {
            msdos::restore(&s, dir);
        }
        self.overlay = None;
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apple2_config::machines::Hardware;
    use apple2_config::{CardType, CmdLine, SlotCardSpec};

    fn dir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("a2-session-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// `-s5 ad8088` for one run: neither the settings file nor the machine keeps it, whatever
    /// else gets saved during the run.
    #[test]
    fn a_card_from_the_command_line_stays_out_of_the_files() {
        let d = dir("cmd");
        let file = d.join("settings.toml");
        let mut base = Settings::default();
        let (mut session, warning) = Session::start(&mut base, &file, Lang::Pt);
        assert_eq!(warning, None);
        let mine = base.current_machine.clone().unwrap();
        let store = session.store.clone().unwrap();
        assert_eq!(store.load(&mine).unwrap().name, "Meu Apple II");
        assert_eq!(Settings::load(&file).unwrap(), base);

        let mut running = base.clone();
        CmdLine::parse(&["-s5", "ad8088", "-s7-empty-on-exit"])
            .unwrap()
            .apply(&mut running);
        session.set_overlay(base.clone(), running.clone());
        running.disk_drives_mut(6)[0].image = Some("/d/a.dsk".into());
        session.save(&running, &file).unwrap();
        let saved = Settings::load(&file).unwrap();
        let machine = store.load(&mine).unwrap().hardware;
        assert_eq!(saved.slot(5), base.slot(5));
        assert_eq!(machine, Hardware::of(&saved));
        assert!(matches!(
            machine.slots.0[6],
            SlotCardSpec::Disk2 { ref drives, .. } if drives[0].image.is_some()
        ));

        // and back and forth, with the disk kept and nothing of the command line
        let other = session.switch(&running, "ad8088-cp-m-86-e-ms-dos").unwrap();
        assert_eq!(other.slot(7).card_type(), CardType::GenericHdd);
        assert!(!other.storage.slot7_empty_on_exit);
        session.save(&other, &file).unwrap();
        let back = session.switch(&other, &mine).unwrap();
        assert_eq!(Hardware::of(&back), machine);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_deleted_ms_dos_disk_comes_back_and_a_kept_one_stays() {
        let dir = dir("msdos-again");
        let file = dir.join("settings.toml");
        let disk = msdos::disk_path(&dir);
        let mut s = Settings::default();
        s.slots.0[7] = SlotCardSpec::new(CardType::GenericHdd);
        if let SlotCardSpec::GenericHdd { images, .. } = &mut s.slots.0[7] {
            images[0] = Some(disk.clone());
        }
        let (mut session, error) = Session::start(&mut s, &file, Lang::En);
        assert_eq!(error, None);
        assert!(disk.is_file(), "made when the program starts");
        std::fs::write(&disk, b"the user's files").unwrap();
        let (_, _) = Session::start(&mut s, &file, Lang::En);
        assert_eq!(std::fs::read(&disk).unwrap(), b"the user's files");

        // and when changing to the machine
        let mine = s.current_machine.clone().unwrap();
        let other = session.switch(&s, "the-mill-6809").unwrap();
        std::fs::remove_file(&disk).unwrap();
        session.switch(&other, &mine).unwrap();
        assert!(disk.is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
