# Time-travel debugging (rewind)

The `apple2-rewind` crate lets the debugger go back in time: undo one instruction, go back N instructions or run forward again with the same keys. **It is an AppleII-Rust extension; AppleWin does not have it, so the `REWIND`, `STEPBACK` and `REPLAY` commands have names of our own.**

**For now it is only a library.** The `apple2-rust` program does not use this crate yet: the commands below do not work in the debugger console (F7).

## How it works

A `Timeline` drives the machine in place of the frontend (`step`, `run_cycles`, `run_frame`) and keeps two things:

- **Incremental checkpoints.** One every N frames, and at least one every 50,000 instructions when the machine only moves by steps. Every K checkpoints there is one with the complete state; the others keep only the 256-byte RAM pages that changed, plus the rest of the state (which is small).
- **An input log:** keys, pasted text, buttons, paddles, reset, disk change and the end of each execution batch, each with the instruction count and the cycle at which it happened.

Going back to instruction `t` restores the newest checkpoint up to `t` and runs again up to it, applying the inputs from the log. Because the core is deterministic (ADR 0001), the state is identical to the original. The tests go 1000 steps back and forth, during boot and in a program that reads the keyboard, and compare the state hash at each step.

## Debugger commands

They are in `apple2_rewind::commands::execute`, which a frontend must call in place of `Debugger::execute`. Numbers are hexadecimal, as everywhere in the debugger.

| Command | Effect |
| --- | --- |
| `REWIND n` | goes back `n` instructions (1 if omitted) |
| `STEPBACK [n]` | reverse step; on its own, goes back one instruction |
| `REPLAY` | runs forward, with the inputs from the log, to the newest point |
| `T [n]` | the normal `T`, but recorded, so that it can be undone |

Any other command that changes the machine (for example `0300:EA`, or `G`) opens a "gap": the history before it can still be reached, but replay never crosses the gap.

If you go back and then give a new input (a key), the old future is discarded and a new one begins.

## Limits

`RewindConfig` sets the RAM limit (`max_ram_bytes`, with `with_ram_mb`) and the number of checkpoints (`max_checkpoints`). When either is exceeded, the **oldest** checkpoint is discarded (the next one becomes complete), and with it the part of the log left behind. Going back further than the oldest one returns the `OutOfRange` error.

## External resources: suspended, not recorded

The Uthernet network, the SSC's real serial port, the printer, the mouse and the ThunderClock clock depend on the host computer. We **suspend** them during replay instead of recording their traffic. Recording packets and bytes would be expensive, would reflect the host at that moment and could not be reproduced on another computer. In practice:

- the internal state of these cards is restored like that of any other;
- what arrives from outside during a replay is not recorded, and the frontend must not feed these cards while `Timeline::is_replaying()` is true or while the cursor is behind the newest point;
- `Timeline::suspended_cards` lists the affected cards, so that the frontend can warn the user.

## Limitations

- The contents of disk images do not go back in time (only which image was mounted); a write by the program to the disk stays in the file.
- The frontend is not connected to the crate yet: there is no key or command in the emulator window. Today the `Timeline` is used by the crate's tests.
