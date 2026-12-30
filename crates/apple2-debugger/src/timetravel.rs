//! `REWIND`, `STEPBACK` and `REPLAY`: **extensions of this project** (AppleWin has no time
//! travel). The debugger only parses them; a frontend that records history (apple2-rewind) sets
//! [`Debugger::time_travel`] and serves [`Debugger::time_request`].

use crate::args::Arg;
use crate::console::*;
use crate::debugger::*;

/// What one of these commands asks the frontend to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeRequest {
    /// Go back this many instructions.
    Back(u64),
    /// Replay forward to the newest recorded instruction.
    Replay,
}

/// Name, help line and usage of each command.
const COMMANDS: [(&str, &str, &str); 3] = [
    ("REWIND", "Go back n instructions", "REWIND [n]"),
    ("STEPBACK", "Reverse step", "STEPBACK [n]"),
    (
        "REPLAY",
        "Replay forward to the newest recorded instruction",
        "REPLAY",
    ),
];

impl Debugger {
    /// Handles the line if its first word is exactly one of these names.
    pub(crate) fn time_command(&mut self, args: &[Arg]) -> Option<Update> {
        let name = args.first()?.text.to_ascii_uppercase();
        COMMANDS.iter().find(|c| c.0 == name)?;
        // `n` is hexadecimal like every debugger number, but not limited to 16 bits.
        let n = match args.get(1) {
            None => Some(1),
            Some(a) => u64::from_str_radix(a.text.trim_start_matches(['$', '#']), 16).ok(),
        };
        let request = match (name.as_str(), n) {
            ("REPLAY", _) if args.len() == 1 => TimeRequest::Replay,
            ("REWIND" | "STEPBACK", Some(n)) if args.len() <= 2 => TimeRequest::Back(n),
            _ => {
                self.help_time_command(&name);
                return Some(upd::CONSOLE_DISPLAY);
            }
        };
        if !self.time_travel {
            self.console.error("Time travel is not available here");
        } else if self.script_depth > 0 {
            self.console
                .error("Time travel is not available in scripts");
        } else {
            self.time_request = Some(request);
        }
        Some(upd::CONSOLE_DISPLAY)
    }

    /// `HELP <name>` for these commands; false if `name` is not one.
    pub(crate) fn help_time_command(&mut self, name: &str) -> bool {
        let Some((n, help, usage)) = COMMANDS.iter().find(|c| c.0 == name) else {
            return false;
        };
        self.console.print(&format!(
            "{CHC_COMMAND}{n}{CHC_ARG_SEP}, {CHC_DEFAULT}{help}"
        ));
        self.console
            .print(&format!("{CHC_USAGE}Usage{CHC_DEFAULT}: {usage}"));
        self.console
            .print(" n is hexadecimal (default 1). AppleII-Rust extension, not in AppleWin.");
        true
    }
}
