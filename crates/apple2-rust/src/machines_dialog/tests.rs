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

#[test]
fn the_drawing_puts_and_takes_cards_as_the_list_does() {
    let (mut d, _, _, dir) = dialog("board");
    assert_eq!(d.view(), View::Board);
    let slot = (1..8)
        .find(|&n| d.draft().unwrap().slot(n).card_type() == CardType::Empty)
        .unwrap();
    d.put(Spot::Slot(slot), CardType::Phasor);
    assert_eq!(d.spot(), Spot::Slot(slot));
    assert_eq!(d.slot, slot, "the list has the same slot chosen");
    assert_eq!(d.draft().unwrap().slot(slot).card_type(), CardType::Phasor);
    assert_eq!(
        board::card_at(&d.draft().unwrap(), d.spot()),
        CardType::Phasor
    );
    assert!(d.modified("mine"));
    d.put(Spot::Slot(slot), CardType::Empty);
    assert!(!d.modified("mine"));

    d.put(Spot::Aux, CardType::RamWorksIII);
    assert_eq!(d.spot(), Spot::Aux);
    assert_eq!(
        d.draft().unwrap().aux.card.card_type(),
        CardType::RamWorksIII
    );
    d.pick(Spot::Slot(2));
    assert_eq!((d.spot(), d.slot), (Spot::Slot(2), 2));
    d.pick(Spot::Aux);
    d.select("mill".into());
    assert!(
        matches!(d.spot(), Spot::Slot(_)),
        "another machine starts over"
    );
    // the view chosen stays for the next time the dialog opens
    d.set_view(View::List);
    let (store, running) = (d.store.clone().unwrap(), d.running.clone());
    d.open(store, &running, &running);
    assert_eq!(d.view(), View::List);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_drawing_offers_what_the_slot_rules_allow() {
    for m in [Model::Apple2Plus, Model::Apple2eEnhanced] {
        let mut s = Settings::default();
        model::set_model(&mut s, m);
        model::normalize(&mut s);
        let types = model::current_types(&s);
        for slot in 0..8 {
            let Some(choices) = model::slot_choices(slot, m, &types) else {
                continue;
            };
            for o in board::offers(&s, Spot::Slot(slot)) {
                assert_ne!(o.card, CardType::Empty);
                assert_eq!(
                    o.why.is_none(),
                    choices.contains(&o.card),
                    "{m:?} slot {slot}: {:?}",
                    o.card
                );
                assert_eq!(o.why, model::unfit(slot, m, &types, o.card));
            }
        }
        let aux = board::offers(&s, Spot::Aux);
        match model::aux_choices(m) {
            None => assert!(aux.is_empty()),
            Some(choices) => {
                assert!(!aux.is_empty());
                assert!(aux
                    .iter()
                    .all(|o| o.why.is_none() && choices.contains(&o.card)));
                assert!(aux.iter().all(|o| o.card != s.aux.card.card_type()));
            }
        }
    }
}

#[test]
fn every_card_of_the_catalogue_is_described_in_both_languages() {
    for m in apple2_cardkit::all() {
        let ty = CardType::from_id(m.id);
        for lang in [Lang::En, Lang::Pt] {
            let text = board::about(lang, ty);
            assert_ne!(text, lang.about_unknown(), "{}", m.id);
            assert!(text.ends_with('.'), "{}", m.id);
        }
    }
    let new = CardType::Module("a-card-of-tomorrow");
    assert_eq!(board::about(Lang::Pt, new), Lang::Pt.about_unknown());
}

#[test]
fn a_machine_opens_on_its_main_card() {
    use apple2_config::machines::Builtin;
    let at = |b: Builtin| {
        let mut s = Settings::default();
        b.hardware().apply(&mut s);
        (main_spot(&s), board::card_at(&s, main_spot(&s)))
    };
    assert_eq!(at(Builtin::SoftCard).1, CardType::Z80);
    assert_eq!(at(Builtin::AppliCard).1, CardType::Module("applicard"));
    assert_eq!(at(Builtin::Ad8088).1, CardType::Module("ad8088"));
    assert_eq!(at(Builtin::Mill).1, CardType::Module("themill"));
    assert_eq!(at(Builtin::RamWorks).0, Spot::Aux);
    assert_eq!(at(Builtin::Apple2e).1, CardType::Empty);
}
