//! The registry: [`MODULES`] is the only list a new card has to join.

use crate::builtin as b;
use crate::module::Module;
use std::sync::Mutex;

/// Every module, in the order of the slot drop-downs (AppleWin's cards first, in its order).
/// **A new card adds its line at the end.**
pub static MODULES: &[&Module] = &[
    &b::EMPTY,
    &b::DISK2,
    &b::HDD,
    &b::PRINTER,
    &b::MOUSE,
    &b::LANGUAGE_CARD,
    &b::SATURN,
    &b::SSC,
    &b::FOURPLAY,
    &b::SNESMAX,
    &b::MOCKINGBOARD,
    &b::PHASOR,
    &b::SAM,
    &b::UTHERNET,
    &b::UTHERNET2,
    &b::VIDHD,
    &b::Z80,
    &b::COL80,
    &b::EXT80,
    &b::RAMWORKS,
    &b::LANGUAGE_CARD_IIE,
    &b::CLOCK,
    &b::ECHO,
    &b::MEGA_AUDIO,
    &b::SD_MUSIC,
    &b::BREAKPOINT,
    &crate::themill::THE_MILL,
    &crate::applicard::APPLICARD,
    &crate::ad8088::AD8088,
];

static EXTRA: Mutex<Vec<&'static Module>> = Mutex::new(Vec::new());

/// Adds a module at run time. For tests, which need a module without shipping it; the program's
/// cards go in [`MODULES`].
#[doc(hidden)]
pub fn register(module: &'static Module) {
    let mut extra = EXTRA.lock().unwrap_or_else(|e| e.into_inner());
    if !extra.iter().any(|m| m.id == module.id) {
        extra.push(module);
    }
}

/// Every registered module, in registry order.
pub fn all() -> impl Iterator<Item = &'static Module> {
    let extra = EXTRA.lock().unwrap_or_else(|e| e.into_inner()).clone();
    MODULES.iter().copied().chain(extra)
}

pub fn find(id: &str) -> Option<&'static Module> {
    all().find(|m| m.id == id)
}

pub fn by_cli_name(name: &str) -> Option<&'static Module> {
    all().find(|m| m.cli_names.contains(&name))
}

/// The module that builds cards whose [`apple2_core::Card::name`] is `name`.
pub fn by_card_name(name: &str) -> Option<&'static Module> {
    all().find(|m| m.card_names.contains(&name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_and_names_are_unique() {
        let (mut ids, mut cli, mut cards) = (HashSet::new(), HashSet::new(), HashSet::new());
        for m in MODULES {
            assert!(ids.insert(m.id), "id {}", m.id);
            for n in m.cli_names {
                assert!(cli.insert(n), "command-line name {n}");
            }
            for n in m.card_names {
                assert!(cards.insert(n), "card name {n}");
            }
            // A module with a builder must be reachable from a save-state.
            assert!(m.build.is_none() || !m.card_names.is_empty(), "{}", m.id);
        }
    }
}
