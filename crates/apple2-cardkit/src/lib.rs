//! Card modules (GLOSSARY "Módulo de Carta", ADR 0009): each card is described once, as a
//! [`Module`] in the [registry](MODULES), and the settings screens, the command line, the TOML
//! configuration and the save-states read that description. How to add one:
//! `docs/arquitetura-cartas.md`.
//!
//! The cards of AppleWin are listed too (label, names, slots, uniqueness), but keep their own
//! configuration variants, screens and construction ([`Module::build`] is `None` for them).

#![forbid(unsafe_code)]

mod ad8088;
mod applicard;
mod builtin;
mod module;
mod options;
mod registry;
mod themill;

pub use module::{BuildCtx, BuildFn, Module, RomDesc, Slots, Unique};
pub use options::{OptionDesc, OptionKind, OptionValue, Options};
pub use registry::{all, by_card_name, by_cli_name, find, register, MODULES};

/// The guide's examples are compiled and run.
#[cfg(doctest)]
#[doc = include_str!("../../../docs/arquitetura-cartas.md")]
struct Guide;
