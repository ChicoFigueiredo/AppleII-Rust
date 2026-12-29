use super::*;
use crate::cmdline::CmdLine;
use crate::settings::{RefreshRate, VideoType};

/// A directory of its own, removed at the end.
struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Tmp {
        let d = std::env::temp_dir().join(format!("a2-machines-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Tmp(d)
    }

    fn store(&self) -> MachineStore {
        MachineStore::beside(&self.0.join("settings.toml"))
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn builtin_name(b: Builtin) -> String {
    format!("{b:?}")
}

/// A configuration with something in every machine table.
fn rich() -> Settings {
    let mut s = Settings::default();
    s.machine.refresh_rate = RefreshRate::Hz50;
    s.video.rgb_card = RgbCardType::LeChatMauveFeline;
    s.video.mode = VideoType::MonoGreen;
    s.sound.master_volume = 7;
    s.aux.card = SlotCardSpec::RamWorksIII { banks: 8 };
    s.disk_drives_mut(6)[0].image = Some("/d/a.dsk".into());
    s.slots.0[5] = SlotCardSpec::Module {
        id: "ad8088".into(),
        options: [(
            "ram".to_string(),
            apple2_cardkit::OptionValue::Text("8k".into()),
        )]
        .into(),
    };
    s.storage.harddisk_num_blocks = Some(1000);
    s.joystick.dongle = DongleType::Robocom500;
    s
}

fn names(store: &MachineStore) -> Vec<String> {
    store.list().iter().map(|e| e.name().to_string()).collect()
}

#[test]
fn the_first_run_keeps_the_configuration_and_adds_the_ready_machines() {
    let t = Tmp::new("first");
    let store = t.store();
    let before = rich();
    let mut s = before.clone();
    assert!(store.adopt(&mut s, "My Apple II", builtin_name).unwrap());
    let id = s.current_machine.clone().unwrap();
    assert_eq!(id, "my-apple-ii");
    let mine = store.load(&id).unwrap();
    assert_eq!(mine.hardware, Hardware::of(&before));
    assert_eq!(names(&store).len(), 7);
    // only the id changed in the live configuration
    s.current_machine = None;
    assert_eq!(s, before);
    // and it survives the settings file
    s.current_machine = Some(id);
    let back = Settings::from_toml(&s.to_toml().unwrap()).unwrap();
    assert_eq!(back, s);
    assert!(!store.adopt(&mut s, "My Apple II", builtin_name).unwrap());
    assert_eq!(names(&store).len(), 7);
}

#[test]
fn create_rename_duplicate_delete() {
    let t = Tmp::new("crud");
    let store = t.store();
    let a = store
        .create(SavedMachine::new("  Games ", Hardware::default()))
        .unwrap();
    assert_eq!(store.load(&a).unwrap().name, "Games");
    store.rename(&a, "Jogos ção").unwrap();
    assert_eq!(store.load(&a).unwrap().name, "Jogos ção");
    // the file stays where it was
    assert_eq!(a, "games");
    let b = store
        .duplicate(&store.load(&a).unwrap(), "Jogos copy")
        .unwrap();
    assert_eq!(store.load(&b).unwrap().hardware, Hardware::default());
    assert!(matches!(
        store.delete(&a, Some(&a)),
        Err(MachineError::Current)
    ));
    store.delete(&b, Some(&a)).unwrap();
    assert_eq!(names(&store), ["Jogos ção"]);
}

#[test]
fn repeated_and_awkward_names() {
    let t = Tmp::new("names");
    let store = t.store();
    let new = |n: &str| store.create(SavedMachine::new(n, Hardware::default()));
    new("CP/M").unwrap();
    let long = "x".repeat(NAME_MAX + 1);
    for (name, error) in [
        ("cp/m", NameError::Taken),
        ("  ", NameError::Empty),
        ("a\nb", NameError::BadCharacter),
        (long.as_str(), NameError::TooLong),
    ] {
        match new(name) {
            Err(MachineError::Name(e)) => assert_eq!(e, error, "{name:?}"),
            x => panic!("{name:?}: {x:?}"),
        }
    }
    // different names, same file name: a suffix
    assert_eq!(new("CP M").unwrap(), "cp-m-2");
    // nothing escapes the directory
    for name in ["../../etc/passwd", "CON", "...", "Ω"] {
        let id = new(name).unwrap();
        assert!(store.dir().join(format!("{id}.toml")).is_file(), "{name}");
        assert_eq!(store.load(&id).unwrap().name, name);
    }
    assert_eq!(slug("CON"), "con-machine");
    assert_eq!(slug("Máquina //e"), "maquina-e");
    assert!(store.load("../x").is_err());
    assert_eq!(store.free_name("CP/M"), "CP/M 2");
}

#[test]
fn switching_back_and_forth_loses_nothing() {
    let t = Tmp::new("switch");
    let store = t.store();
    let mut s = rich();
    store.adopt(&mut s, "Mine", builtin_name).unwrap();
    let mine = s.clone();
    // a disk changed while the machine ran stays in it
    s.disk_drives_mut(6)[1].image = Some("/d/b.dsk".into());
    let ran = s.clone();
    let softcard = store
        .list()
        .into_iter()
        .find(|e| e.machine.as_ref().unwrap().builtin == Some(Builtin::SoftCard))
        .unwrap()
        .id;
    let other = store.switch(&s, &softcard).unwrap();
    assert_eq!(Hardware::of(&other), Builtin::SoftCard.hardware());
    assert_eq!(other.current_machine.as_deref(), Some(softcard.as_str()));
    // common tables are the same in both
    assert_eq!(other.video.mode, mine.video.mode);
    assert_eq!(other.sound, mine.sound);
    let back = store
        .switch(&other, mine.current_machine.as_deref().unwrap())
        .unwrap();
    assert_eq!(back, ran);
}

#[test]
fn a_damaged_machine_is_shown_and_never_overwritten() {
    let t = Tmp::new("damaged");
    let store = t.store();
    let mut s = Settings::default();
    s.machine.speed = 20;
    store.adopt(&mut s, "Mine", builtin_name).unwrap();
    let file = store.dir().join("mine.toml");
    let damaged = "name = \"Mine\"\n[machine\n";
    std::fs::write(&file, damaged).unwrap();
    let e = store.list().into_iter().find(|e| e.id == "mine").unwrap();
    assert!(e.machine.is_err());
    store.sync(&s).unwrap();
    let mut elsewhere = s.clone();
    elsewhere.current_machine = Some("mill".into());
    assert!(store.switch(&elsewhere, "mine").is_err());
    // the configuration gets a machine that can be read instead
    s.machine.speed = 25;
    assert!(store.adopt(&mut s, "Mine", builtin_name).unwrap());
    assert_ne!(s.current_machine.as_deref(), Some("mine"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), damaged);
    store.delete("mine", s.current_machine.as_deref()).unwrap();
    assert!(!file.exists());
}

/// An older version of the program rewrites settings.toml without the id.
#[test]
fn a_configuration_without_id_finds_its_machine_again() {
    let t = Tmp::new("noid");
    let store = t.store();
    let mut s = rich();
    store.adopt(&mut s, "Mine", builtin_name).unwrap();
    let id = s.current_machine.take();
    assert!(store.adopt(&mut s, "Mine", builtin_name).unwrap());
    assert_eq!(s.current_machine, id);
    assert_eq!(names(&store).len(), 7);
    s.current_machine = None;
    s.machine.speed = 30;
    store.adopt(&mut s, "Mine", builtin_name).unwrap();
    assert_eq!(names(&store).len(), 8);
    let new = store.load(&s.current_machine.unwrap()).unwrap();
    assert_eq!(new.name, "Mine 2");
}

#[test]
fn a_deleted_ready_machine_stays_deleted_until_restored() {
    let t = Tmp::new("restore");
    let store = t.store();
    let mut s = Settings::default();
    s.machine.speed = 20;
    store.adopt(&mut s, "Mine", builtin_name).unwrap();
    store.delete("mill", s.current_machine.as_deref()).unwrap();
    store.rename("ad8088", "My 8088").unwrap();
    store.adopt(&mut s, "Mine", builtin_name).unwrap();
    assert_eq!(names(&store).len(), 6);
    store.restore_builtins(builtin_name).unwrap();
    let all = names(&store);
    assert_eq!(all.len(), 7, "{all:?}");
    assert!(all.contains(&"Mill".to_string()) && !all.contains(&"Ad8088".to_string()));
}

#[test]
fn every_ready_machine_is_valid_for_its_model() {
    for b in Builtin::ALL {
        let h = b.hardware();
        let e = h.machine.model.is_apple2e_family();
        for (i, card) in h.slots.0.iter().enumerate() {
            let ty = card.card_type();
            let module = ty.module().unwrap_or_else(|| panic!("{b:?}: {ty:?}"));
            assert!(module.slots.contains(i) || (i == 0 && e), "{b:?}: slot {i}");
            // no disk comes with the program
            match card {
                SlotCardSpec::Disk2 { drives, .. } => {
                    assert!(drives.iter().all(|d| d.image.is_none()))
                }
                SlotCardSpec::GenericHdd { images, .. } => {
                    assert!(images.iter().all(Option::is_none))
                }
                _ => {}
            }
        }
        assert_eq!(e, h.aux.card != SlotCardSpec::Empty, "{b:?}");
        let text = toml::to_string(&SavedMachine::new("x", h.clone())).unwrap();
        assert_eq!(toml::from_str::<SavedMachine>(&text).unwrap().hardware, h);
    }
}

/// OS-9 does not boot with the card's original memory map.
#[test]
fn the_ready_mill_has_the_os9_map() {
    let h = Builtin::Mill.hardware();
    let SlotCardSpec::Module { id, options } = &h.slots.0[2] else {
        panic!("{:?}", h.slots.0[2]);
    };
    assert_eq!(id, "themill");
    let os9 = apple2_cardkit::OptionValue::Text("os9".into());
    assert_eq!(options.get("mapping"), Some(&os9));
}

#[test]
fn the_command_line_counts_for_one_run_only() {
    let mut base = Settings::default();
    base.disk_drives_mut(6)[0].image = Some("/d/saved.dsk".into());
    let mut overlaid = base.clone();
    CmdLine::parse(&["-s5", "ad8088", "-r", "4", "-50hz", "-d1", "/d/run.dsk"])
        .unwrap()
        .apply(&mut overlaid);
    let kept = without_overrides(&overlaid, &base, &overlaid);
    assert_eq!(Hardware::of(&kept), Hardware::of(&base));
    // what the user changes afterwards stays; the rest of the command line still does not
    let mut live = overlaid.clone();
    live.disk_drives_mut(6)[1].image = Some("/d/two.dsk".into());
    live.slots.0[3] = SlotCardSpec::Sam;
    let kept = without_overrides(&live, &base, &overlaid);
    let mut want = base.clone();
    want.disk_drives_mut(6)[1].image = Some("/d/two.dsk".into());
    want.slots.0[3] = SlotCardSpec::Sam;
    assert_eq!(Hardware::of(&kept), Hardware::of(&want));
    // a disk the user inserts over the command line's one stays
    let mut live = overlaid.clone();
    live.disk_drives_mut(6)[0].image = Some("/d/mine.dsk".into());
    let kept = without_overrides(&live, &base, &overlaid);
    assert!(matches!(
        kept.slot(6),
        SlotCardSpec::Disk2 { drives, .. } if drives[0].image == Some("/d/mine.dsk".into())
    ));
}
