//! The Appli-Card through the module registry: command line, factory, ROM replacement and a
//! machine save-state taken while its Z80 is running (#119, CA-03).

use apple2_audio::AudioBus;
use apple2_cards::AppliCard;
use apple2_config::cmdline::CmdLine;
use apple2_config::Settings;
use apple2_core::{Machine, VideoStandard};
use apple2_rust_shell::{factory, state_io};

fn settings(args: &[&str]) -> Settings {
    let cmd = CmdLine::parse(args).unwrap();
    assert!(cmd.warnings.is_empty(), "{:?}", cmd.warnings);
    let mut s = Settings::default();
    cmd.apply(&mut s);
    s
}

fn bus() -> AudioBus {
    AudioBus::new(48_000, VideoStandard::Ntsc)
}

fn z80_state(m: &Machine) -> Vec<u8> {
    m.card::<AppliCard>(5).expect("card in slot 5").cpu().save()
}

#[test]
fn save_state_in_the_middle_of_the_z80_continues_identically() {
    let s = settings(&["-s5", "applicard"]);
    let (mut m, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    m.power_cycle();
    m.run_cycles(100_000); // the ROM is still in its memory test
    let saved = state_io::save_machine(&m).unwrap();
    let mut back = state_io::load_machine(&saved.text, &s, &bus(), None)
        .unwrap()
        .machine;
    assert_eq!(z80_state(&back), z80_state(&m));
    m.run_cycles(200_000);
    back.run_cycles(200_000);
    assert_eq!(z80_state(&back), z80_state(&m));
}

#[test]
fn user_rom_replaces_the_embedded_one() {
    // `DI; HALT`
    let rom = std::env::temp_dir().join(format!("applicard-rom-{}", std::process::id()));
    let mut bytes = vec![0; 2048];
    bytes[..2].copy_from_slice(&[0xF3, 0x76]);
    std::fs::write(&rom, bytes).unwrap();
    let s = settings(&[
        "-s5",
        "applicard",
        "-s5-opt",
        &format!("rom-boot={}", rom.display()),
    ]);
    let (mut m, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    m.run_cycles(1_000);
    assert!(m.card::<AppliCard>(5).unwrap().cpu().z80().halted);
    std::fs::remove_file(rom).unwrap();
}
