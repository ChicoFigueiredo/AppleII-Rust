//! A card module goes through every door from its single registration: command line, TOML,
//! settings screen model, factory, ROM replacement and save-state.

use apple2_audio::AudioBus;
use apple2_cardkit::{
    BuildCtx, Module, OptionDesc, OptionKind, OptionValue, RomDesc, Slots, Unique,
};
use apple2_config::cmdline::CmdLine;
use apple2_config::{CardType, Settings, SlotCardSpec};
use apple2_core::{Card, CardCtx, Machine, VideoStandard};
use apple2_rust_shell::{factory, settings::model, state_io};
use std::any::Any;

static EMBEDDED: [u8; 16] = [0x11; 16];

/// Its first I/O port reads the first ROM byte plus the `add` option; port 1 is a latch.
struct TestCard {
    value: u8,
    latch: u8,
}

impl Card for TestCard {
    fn name(&self) -> &'static str {
        "Test Module Card"
    }
    fn as_any(&self) -> Option<&dyn Any> {
        Some(self)
    }
    fn io_read(&mut self, lo: u8, _ctx: &mut CardCtx) -> u8 {
        [self.value, self.latch][usize::from(lo & 1)]
    }
    fn io_write(&mut self, _lo: u8, value: u8, _ctx: &mut CardCtx) {
        self.latch = value;
    }
    fn save(&self) -> Vec<u8> {
        vec![self.latch]
    }
    fn load(&mut self, state: &[u8]) -> bool {
        let [latch] = state else { return false };
        self.latch = *latch;
        true
    }
}

fn build(ctx: &BuildCtx) -> Result<Box<dyn Card>, String> {
    let add = if ctx.bool("double") {
        2 * ctx.int("add")
    } else {
        ctx.int("add")
    };
    Ok(Box::new(TestCard {
        value: ctx.rom("boot")[0].wrapping_add(add as u8),
        latch: 0,
    }))
}

static TEST: Module = Module {
    id: "test-card",
    label: "Test card",
    card_names: &["Test Module Card"],
    cli_names: &["testcard"],
    slots: Slots::only(&[2, 4, 5]),
    unique: Unique::Machine,
    listed: true,
    options: &[
        OptionDesc {
            key: "add",
            label: "Add",
            kind: OptionKind::Int {
                min: 0,
                max: 9,
                default: 1,
            },
        },
        OptionDesc {
            key: "double",
            label: "Double",
            kind: OptionKind::Bool { default: false },
        },
    ],
    roms: &[RomDesc {
        key: "boot",
        name: "test.rom",
        sizes: &[16],
        bytes: &EMBEDDED,
        original: false,
    }],
    version: 1,
    build: Some(build),
};

fn bus() -> AudioBus {
    AudioBus::new(48_000, VideoStandard::Ntsc)
}

fn settings(args: &[&str]) -> Settings {
    apple2_cardkit::register(&TEST);
    let cmd = CmdLine::parse(args).unwrap();
    assert!(cmd.warnings.is_empty(), "{:?}", cmd.warnings);
    assert!(cmd.unsupported.is_empty(), "{:?}", cmd.unsupported);
    let mut s = Settings::default();
    cmd.apply(&mut s);
    s
}

fn port(m: &mut Machine, slot: u8, lo: u8) -> u8 {
    m.with_card(slot, |c, ctx| c.io_read(lo, ctx)).unwrap()
}

fn temp(tag: &str, bytes: &[u8]) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("apple2-module-{tag}-{}", std::process::id()));
    std::fs::write(&p, bytes).unwrap();
    p
}

#[test]
fn command_line_toml_and_factory() {
    let s = settings(&[
        "-s4",
        "testcard",
        "-s4-opt",
        "add=3",
        "-s4-opt",
        "double=on",
    ]);
    let SlotCardSpec::Module { id, options } = s.slot(4) else {
        panic!("{:?}", s.slot(4))
    };
    assert_eq!(id, "test-card");
    assert_eq!(options["add"], OptionValue::Int(3));
    assert_eq!(options["double"], OptionValue::Bool(true));

    let text = toml::to_string(&s).unwrap();
    assert_eq!(toml::from_str::<Settings>(&text).unwrap().slots, s.slots);

    let (mut m, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(port(&mut m, 4, 0), 0x11 + 6);
}

#[test]
fn settings_screen_model() {
    let mut s = settings(&["-s4", "testcard"]);
    let ty = s.slot(4).card_type();
    assert_eq!(ty, CardType::Module("test-card"));
    assert_eq!(model::card_name(ty), "Test card");
    assert!(model::has_options(ty));
    let types = model::current_types(&s);
    let m = s.machine.model;
    let offers = |slot| model::slot_choices(slot, m, &types).unwrap().contains(&ty);
    assert!(offers(4));
    assert!(!offers(5), "one per machine");
    assert!(!offers(3), "not in that slot");
    assert!(model::validate(&s).is_empty());
    s.slots.0[5] = s.slots.0[4].clone();
    assert!(!model::validate(&s).is_empty());
    let (mm, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
    assert!(mm.card::<TestCard>(5).is_none());
    assert!(
        warnings.iter().any(|w| w.contains("Test card")),
        "{warnings:?}"
    );
}

#[test]
fn bad_values_fall_back_to_defaults_with_a_warning() {
    let s = settings(&["-s4", "testcard", "-s4-opt", "add=99", "-s4-opt", "nope=1"]);
    let (mut m, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert_eq!(port(&mut m, 4, 0), 0x12);
}

#[test]
fn rom_replacement_and_fallback() {
    let good = temp("good", &[0x40; 16]);
    let s = settings(&[
        "-s4",
        "testcard",
        "-s4-opt",
        &format!("rom-boot={}", good.display()),
    ]);
    let (mut m, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(port(&mut m, 4, 0), 0x41);
    let report = s.resolve_roms().report;
    assert!(report
        .iter()
        .any(|r| r.to_string().contains("slot 4 ROM: file")));

    for bad in [temp("short", &[0; 3]), "/nonexistent/x.rom".into()] {
        let s = settings(&[
            "-s4",
            "testcard",
            "-s4-opt",
            &format!("rom-boot={}", bad.display()),
        ]);
        let (mut m, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("embedded test.rom"), "{warnings:?}");
        assert_eq!(port(&mut m, 4, 0), 0x12);
        assert_eq!(s.rom_problems().len(), 1);
    }
}

#[test]
fn save_state_round_trip_and_unknown_module() {
    let s = settings(&["-s4", "testcard", "-s4-opt", "add=5"]);
    let mut m = factory::build_machine(&s, &bus()).unwrap();
    m.with_card(4, |c, ctx| c.io_write(1, 0xA7, ctx));
    m.run_cycles(1_000);
    let saved = state_io::save_machine(&m).unwrap();
    assert!(saved.text.contains("Id: test-card"));

    let loaded = state_io::load_machine(&saved.text, &s, &bus(), None).unwrap();
    let mut back = loaded.machine;
    assert_eq!((port(&mut back, 4, 0), port(&mut back, 4, 1)), (0x16, 0xA7));
    assert_eq!(back.cycles(), m.cycles());

    let refuse = |text: String| {
        state_io::load_machine(&text, &s, &bus(), None)
            .err()
            .expect("refused")
    };
    let e = refuse(saved.text.replace("Id: test-card", "Id: gone-card"));
    assert!(e.contains("gone-card") && e.contains("does not"), "{e}");
}
