//! "Create new disk" above 140K: the image is one the hard disk controller takes, plugged into
//! the running machine.

use apple2_config::{CardType, SlotCardSpec};
use apple2_rust_shell::backend::DefaultBackend;
use apple2_rust_shell::disk_ui::{destination, with_hdd, write_new_disk, Destination, NewDiskKind};
use apple2_rust_shell::emu::Emulator;
use apple2_rust_shell::{hotswap, lang};
use apple2_storage::new_disk::ProDosFiles;

#[test]
fn new_prodos_images_plug_into_the_running_hard_disk_controller() {
    let dir = std::env::temp_dir().join(format!("new-disk-hdd-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut settings = apple2_config::Settings::default();
    settings.slots.0[7] = SlotCardSpec::new(CardType::GenericHdd);
    let mut emu = Emulator::new(settings.clone(), Box::new(DefaultBackend), 48_000).unwrap();
    for (unit, size) in [819_200, 5 * 1024 * 1024].into_iter().enumerate() {
        let to = destination(&settings, size, 0).unwrap();
        assert_eq!(to, Destination::HardDisk { slot: 7, unit });
        let path = dir.join(format!("{size}.po"));
        write_new_disk(&path, NewDiskKind::ProDos, size, ProDosFiles::default()).unwrap();
        let next = with_hdd(&settings, 7, unit, Some(path.clone()));
        for c in hotswap::commands(&settings, &next) {
            emu.apply(c);
        }
        settings = next;
        assert_eq!(
            emu.status().message,
            lang::current().hdd_inserted(unit + 1, &path.display())
        );
    }
    drop(emu);
    let _ = std::fs::remove_dir_all(dir);
}
