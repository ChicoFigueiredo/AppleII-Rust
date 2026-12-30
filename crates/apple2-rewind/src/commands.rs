//! Serves the debugger's time travel commands. **They are an extension of this project**: the
//! AppleWin debugger has no `REWIND`, `STEPBACK` or `REPLAY`.
//!
//! `apple2-debugger` parses them ([`apple2_debugger::timetravel`]) without depending on this
//! crate; the frontend takes [`Debugger::time_request`] and calls [`perform`].

use crate::{RewindError, Timeline};
use apple2_core::Machine;
use apple2_debugger::timetravel::TimeRequest;
use apple2_debugger::Debugger;

/// Moves the machine in time, reports on the debugger console and puts the cursor on the PC.
/// A target out of reach changes nothing.
pub fn perform(
    tl: &mut Timeline,
    dbg: &mut Debugger,
    m: &mut Machine,
    request: TimeRequest,
) -> Result<(), RewindError> {
    let r = match request {
        TimeRequest::Back(n) => tl.step_back(m, n),
        TimeRequest::Replay => tl.replay_to_head(m),
    };
    match &r {
        Ok(()) => {
            dbg.after_time_travel(m);
            let verb = match request {
                TimeRequest::Back(_) => "Back at",
                TimeRequest::Replay => "Replayed to",
            };
            dbg.console.print(&format!(
                "{verb} instruction ${:X} (cycle {})",
                tl.instr(),
                m.cycles()
            ));
        }
        Err(e) => {
            let text = match e {
                RewindError::OutOfRange { .. } => format!(
                    "Out of range: at ${:X}, recorded ${:X} to ${:X}",
                    tl.instr(),
                    tl.oldest_instr(),
                    tl.head_instr()
                ),
                e => e.to_string(),
            };
            dbg.console.error(&text);
        }
    }
    r
}
