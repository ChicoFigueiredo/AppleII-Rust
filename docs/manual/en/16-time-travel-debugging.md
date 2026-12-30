# Time-travel debugging (rewind)

The debugger (F7) goes back in time: it undoes one instruction, goes back N instructions or runs forward again with the same keys. **It is an AppleII-Rust extension; AppleWin does not have it, so the `REWIND`, `STEPBACK` and `REPLAY` commands have names of our own.**

## How it works

Recording starts when you open the debugger and is discarded when you leave it and the machine runs free again; outside the debugger it costs nothing. If you leave with active breakpoints, the debugger keeps driving the machine and recording goes on. Two things are kept:

- **Incremental checkpoints.** One at every `T`, `P` or Space, and at least one every 50,000 instructions during `G`. Every 16 checkpoints there is one with the complete state; the others keep only the 256-byte RAM pages that changed, plus the rest of the state (which is small).
- **An input log:** keys, pasted text, buttons, paddles, reset and the end of each execution batch, each with the instruction count at which it happened.

Going back to instruction `t` restores the newest checkpoint up to `t` and runs again up to it, applying the inputs from the log. Because the core is deterministic (ADR 0001), the state is identical to the original, including on cards with their own CPU.

## Debugger commands

Numbers are hexadecimal, as everywhere in the debugger.

| Command | Effect |
| --- | --- |
| `REWIND [n]` | goes back `n` instructions (1 if omitted) |
| `STEPBACK [n]` | the same, as a reverse step |
| `REPLAY` | runs forward, with the inputs from the log, to the newest point |
| `HELP REWIND` | help for each one |

An example, to find who wrote the wrong thing on the screen:

```
BPMW 400        stop when something writes to $400
G
STEPBACK 10     go back 16 instructions before the write
T               and walk forward again, watching
REPLAY          back to where the breakpoint stopped
```

The commands do not work inside scripts (`RUN`). After going back, if the instruction under the cursor hits a breakpoint, the first `G` or `T` stops on it again; the next one runs it.

Whatever changes the machine outside execution (for example `300:EA`, `R`, `OUT`, the mouse on a mouse card) opens a "gap": the state before it can still be reached, but replay does not cross the gap. Changing a floppy or a hard disk, rebooting the machine, loading a state, running a script that both writes and executes, or a Breakpoint card intercepting the breakpoints start the recording over.

If you go back and then give a new input (a key) or execute an instruction, the old future is discarded and a new one begins.

## Limits

The recording uses at most 64 MB (and 1024 checkpoints). Beyond that the **oldest** checkpoint is discarded, and with it the part of the log left behind. With a lot of RAM (an 8 MB RamWorks III) fewer points fit, and the reach gets shorter. Asking for more than there is answers `Out of range`, with the recorded interval, and changes nothing.

## External resources: stopped during replay

While running again, the printer does not print again, the SSC's serial port neither sends nor receives and the Uthernet does not touch the network. The ThunderClock clock is still the computer's. In practice:

- the internal state of these cards is restored like that of any other;
- what arrived from outside through the serial port or the network is not recorded, so a program that read that data may run differently;
- TCP and UDP connections of the Uthernet II do not survive going back;
- if after going back you run forward again (not with `REPLAY`), it is new execution: the printer prints once more.

## Limitations

- **The contents of disk images do not go back in time.** What the program wrote to the floppy or the hard disk stays in the file; running again repeats the same writes. To debug a program that writes, use a copy of the image.
