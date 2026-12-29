//! The ALF AD8088 through the module registry: command line, factory, PROM replaced by a user
//! file, and save-state.

use apple2_audio::AudioBus;
use apple2_cards::Ad8088;
use apple2_config::cmdline::CmdLine;
use apple2_config::Settings;
use apple2_core::{Machine, VideoStandard};
use apple2_rust_shell::{factory, state_io};

fn bus() -> AudioBus {
    AudioBus::new(48_000, VideoStandard::Ntsc)
}

fn machine(args: &[&str]) -> (Settings, Machine) {
    let cmd = CmdLine::parse(args).unwrap();
    assert!(cmd.warnings.is_empty(), "{:?}", cmd.warnings);
    let mut s = Settings::default();
    cmd.apply(&mut s);
    let (m, warnings) = factory::build_machine_report(&s, &bus()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    (s, m)
}

/// Gives the card a few frames and reads the identification the PROM copies to $4000.
fn identification(m: &mut Machine) -> Vec<u8> {
    // MOVE DATA of 4 bytes from FF00:0FEC to Apple $4000, block at $300, as CPM86 does.
    let block = [0x4000u16, 0x1000, 0x0FEC, 0xFF00, 4];
    for (i, b) in block.iter().flat_map(|w| w.to_le_bytes()).enumerate() {
        m.poke(0x300 + i as u16, b);
    }
    for (port, value) in [(14, 0x00), (15, 0x03), (0, 0xFE)] {
        m.with_card(5, |c, ctx| c.io_write(port, value, ctx))
            .unwrap();
        m.run_frame();
    }
    (0x4000..0x4004).map(|a| m.peek(a)).collect()
}

#[test]
fn command_line_prom_file_and_save_state() {
    let (_, mut m) = machine(&["-s5", "ad8088"]);
    assert_eq!(identification(&mut m), b"OPEN");

    // The user's PROM file replaces ours: same code, another identification.
    let mut prom = apple2_roms::AD8088.to_vec();
    prom[0xFEC..0xFF0].copy_from_slice(b"MINE");
    let path = std::env::temp_dir().join(format!("apple2-ad8088-{}.rom", std::process::id()));
    std::fs::write(&path, prom).unwrap();
    let option = format!("rom-prom={}", path.display());
    let (s, mut m) = machine(&["-s5", "ad8088", "-s5-opt", &option, "-s5-opt", "ram=8k"]);
    assert_eq!(identification(&mut m), b"MINE");

    let saved = state_io::save_machine(&m).unwrap();
    let back = state_io::load_machine(&saved.text, &s, &bus(), None)
        .unwrap()
        .machine;
    let state = |m: &Machine| m.card::<Ad8088>(5).unwrap().save();
    assert_eq!(state(&back), state(&m));
    std::fs::remove_file(path).unwrap();
}
