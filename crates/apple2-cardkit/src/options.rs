//! Declared options of a module and their stored values.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A stored option value. In TOML: a boolean, an integer or a string.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OptionValue {
    Bool(bool),
    Int(i64),
    Text(String),
}

/// The options of one card in one slot; a missing key means the default.
pub type Options = BTreeMap<String, OptionValue>;

#[derive(Clone, Copy, Debug)]
pub enum OptionKind {
    Bool {
        default: bool,
    },
    Int {
        min: i64,
        max: i64,
        default: i64,
    },
    /// `(stored value, label)` pairs.
    Choice {
        choices: &'static [(&'static str, &'static str)],
        default: &'static str,
    },
    /// A file chosen by the user; empty = none.
    Path {
        extensions: &'static [&'static str],
    },
}

#[derive(Clone, Copy, Debug)]
pub struct OptionDesc {
    /// Key in the configuration and in `-sN-opt key=value`.
    pub key: &'static str,
    pub label: &'static str,
    pub kind: OptionKind,
}

impl OptionDesc {
    pub fn default_value(&self) -> OptionValue {
        match self.kind {
            OptionKind::Bool { default } => OptionValue::Bool(default),
            OptionKind::Int { default, .. } => OptionValue::Int(default),
            OptionKind::Choice { default, .. } => OptionValue::Text(default.into()),
            OptionKind::Path { .. } => OptionValue::Text(String::new()),
        }
    }

    /// `value` as this option's type (text is parsed: the command line gives only text). `None` if
    /// it does not fit.
    pub fn accept(&self, value: &OptionValue) -> Option<OptionValue> {
        use OptionValue::{Bool, Int, Text};
        match (self.kind, value) {
            (OptionKind::Bool { .. }, Bool(b)) => Some(Bool(*b)),
            (OptionKind::Bool { .. }, Text(t)) => match t.as_str() {
                "true" | "on" | "1" | "yes" => Some(Bool(true)),
                "false" | "off" | "0" | "no" => Some(Bool(false)),
                _ => None,
            },
            (OptionKind::Int { min, max, .. }, v) => {
                let n = match v {
                    Int(n) => *n,
                    Text(t) => t.parse().ok()?,
                    Bool(_) => return None,
                };
                (min..=max).contains(&n).then_some(Int(n))
            }
            (OptionKind::Choice { choices, .. }, Text(t)) => {
                choices.iter().any(|(v, _)| v == t).then(|| Text(t.clone()))
            }
            (OptionKind::Path { .. }, Text(t)) => Some(Text(t.clone())),
            _ => None,
        }
    }
}
