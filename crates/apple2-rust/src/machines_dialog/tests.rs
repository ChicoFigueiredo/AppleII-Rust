use super::*;

/// A dialog over a fresh directory, with the running configuration adopted as "Mine".
fn dialog(tag: &str) -> (MachinesDialog, MachineStore, Settings, PathBuf) {
    let dir = std::env::temp_dir().join(format!("a2-dialog-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = MachineStore::new(dir.join("machines"));
    let mut running = Settings::default();
    store
        .adopt(&mut running, "Mine", |b| format!("{b:?}"))
        .unwrap();
    let mut d = MachinesDialog::default();
    d.open(store.clone(), &running, &running);
    (d, store, running, dir)
}

#[test]
fn opens_on_the_current_machine_and_nothing_changed_applies_nothing() {
    let (mut d, _, _, dir) = dialog("open");
    assert_eq!(d.selected(), "mine");
    let mut ev = Vec::new();
    d.save(&mut ev);
    assert!(ev.is_empty() && !d.open);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_card_change_of_the_current_machine_asks_before_restarting() {
    let (mut d, _, _, dir) = dialog("card");
    d.edit(|s| model::set_slot_card(s, 5, CardType::Phasor));
    let mut ev = Vec::new();
    d.save(&mut ev);
    assert!(ev.is_empty() && d.open);
    assert!(matches!(
        d.question,
        Some(Question::Restart { switch: None, .. })
    ));
    d.restart(None, &mut ev);
    assert!(matches!(
        ev.as_slice(),
        [UiEvent::Apply(s)] if s.slot(5).card_type() == CardType::Phasor
    ));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_disk_of_the_current_machine_goes_in_without_restart() {
    let (mut d, _, _, dir) = dialog("disk");
    d.edit(|s| s.disk_drives_mut(6)[0].image = Some("/d/a.dsk".into()));
    let mut ev = Vec::new();
    d.save(&mut ev);
    assert!(matches!(ev.as_slice(), [UiEvent::ApplyLive(_)]));
    assert!(!d.open);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn use_another_machine_saves_its_edits_and_asks_to_switch() {
    let (mut d, store, _, dir) = dialog("use");
    d.select("mill".into());
    d.edit(|s| s.disk_drives_mut(6)[0].image = Some("/d/os9.po".into()));
    assert!(d.modified("mill"));
    let mut ev = Vec::new();
    d.use_selected(&mut ev);
    // nothing is written before the answer
    assert!(ev.is_empty());
    let before = store.load("mill").unwrap();
    assert_eq!(
        before.hardware,
        apple2_config::machines::Builtin::Mill.hardware()
    );
    d.restart(Some("mill".into()), &mut ev);
    assert!(matches!(
        ev.as_slice(),
        [UiEvent::SwitchMachine { id, current: None }] if id == "mill"
    ));
    assert_ne!(store.load("mill").unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn new_duplicate_rename_delete() {
    let (mut d, store, _, dir) = dialog("crud");
    d.name_given(Naming::New, "Games").unwrap();
    assert_eq!(d.selected(), "games");
    d.slot = 5;
    d.name_given(Naming::Rename, "Arcade").unwrap();
    assert_eq!(d.slot, 5, "renaming keeps the picked slot");
    d.name_given(Naming::Duplicate, "Arcade 2").unwrap();
    assert_eq!(d.selected(), "arcade-2");
    assert!(matches!(
        d.name_given(Naming::Rename, "mine"),
        Err(MachineError::Name(NameError::Taken))
    ));
    d.delete();
    assert_eq!(d.selected(), "mine");
    assert!(store.load("arcade-2").is_err());
    // the current one stays
    d.delete();
    assert!(!d.errors.is_empty() && store.load("mine").is_ok());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_damaged_machine_cannot_be_used() {
    let (mut d, store, _, dir) = dialog("damaged");
    std::fs::write(store.dir().join("mill.toml"), "name = [").unwrap();
    d.reload();
    d.select("mill".into());
    let mut ev = Vec::new();
    d.use_selected(&mut ev);
    assert!(ev.is_empty() && d.question.is_none() && d.open && !d.errors.is_empty());
    std::fs::remove_dir_all(dir).unwrap();
}
