//! The 64-bit cycle counter wraps (#124): in debug builds too, nothing that adds to it or
//! subtracts from it may overflow.

use apple2_core::{Machine, MachineConfig, Model};

/// Timed I/O across the wrap: speaker and paddles stamp the cycle of the access.
#[test]
fn timed_io_across_the_counter_wrap() {
    for start in u64::MAX - 40..=u64::MAX {
        let mut m = Machine::new(MachineConfig::for_model(Model::Apple2eEnhanced));
        // LDA $C070 ; LDA $C064 ; LDA $C030 ; JMP $0300
        let program = [
            0xAD, 0x70, 0xC0, 0xAD, 0x64, 0xC0, 0xAD, 0x30, 0xC0, 0x4C, 0x00, 0x03,
        ];
        for (i, b) in program.into_iter().enumerate() {
            m.poke(0x300 + i as u16, b);
        }
        m.cpu_mut().pc = 0x300;
        let mut st = m.save_state();
        st.cycles = start;
        st.cpu.cycles = start;
        m.load_state(&st).unwrap();
        let done = m.run_cycles(100);
        assert_eq!(m.cycles(), start.wrapping_add(done));
    }
}
