# Debugging in VS Code (DAP)

The `apple2-rust-dap` program is a Debug Adapter Protocol server. It lets VS Code (or any DAP client) debug a 6502 program on a machine with no window and no audio. **It is an AppleII-Rust extension: AppleWin has nothing like it.**

The adapter creates and controls its own machine. It does not connect to the emulator window that is open. `attach` means "connect to a headless machine that the adapter itself creates".

## Build and install

```
cargo build --release -p apple2-dap
```

The executable is `target/release/apple2-rust-dap`. The `tools/vscode-apple2-rust/` folder has a minimal extension, which is not published. To use it, open the folder in VS Code and press F5, or copy the folder to `~/.vscode/extensions`. The `apple2-rust.adapterPath` setting points to the executable.

## launch.json

A full example is in `tools/vscode-apple2-rust/examples/launch.json`.

| Field | Meaning |
| --- | --- |
| `model` | `apple2`, `apple2plus`, `apple2jplus`, `apple2e`, `apple2eenhanced`, `pravets82`, `pravets8m`, `pravets8a`, `base64a`, `tk3000e` (default: `apple2eenhanced`) |
| `rom` | system ROM file that replaces the model's ROM |
| `disks` | up to two images for the Disk II in slot 6 |
| `load` | list of `{ "path", "address" }`: binaries copied to RAM before starting |
| `pc` | initial PC (for example `"0x0800"`); without it the machine starts from the reset vector |
| `stopOnEntry` | stops at the first instruction (default in `launch`) |

The machine is power cycled before the binaries are loaded.

## What the adapter supports

- **Execution:** `continue`, `pause`, `next` (steps over a JSR), `stepIn`, `stepOut`.
- **Breakpoints by address:**
  - `setInstructionBreakpoints`, with `instructionReference` such as `"0x0305"`;
  - `setBreakpoints` with the `memory` source (the `line` field is the address);
  - `setDataBreakpoints`, for reads, writes or both, with the `dataId` that `dataBreakpointInfo` returns for an address. An opcode fetch also counts as a read.
  
  Breakpoints on lines of a source file are not supported: the adapter answers `verified: false`.
- **Stack:** `stackTrace` shows the PC and, below it, the JSR return addresses it finds on the 6502 stack (heuristic).
- **Registers and flags:** `Registers` scope (A, X, Y, SP, PC, P, Cycles) and `Flags` scope (N V - B D I Z C).
- **Memory:** `readMemory` and `writeMemory`. Reading has no side effect on the soft switches. Writing ignores ROM and the I/O range (`$C000-$CFFF`), like the machine's `poke`.
- **Disassembly:** `disassemble`, with the disassembler of the native debugger.
- **Evaluation:** `evaluate` accepts debugger expressions (such as `A+1` or `PC`, evaluated with `CALC`) and a few query commands: `CALC`, `U`, `MD`, `MDB`, `SYM`, `HELP`, `BPL`, `WL`, `ZPL`, `VER`. The memory entry `0300:A9 00` is also valid. Anything else is treated as an expression.

## Security

The adapter **does not run arbitrary code outside the emulator**: no `evaluate` starts a process or touches files on the computer (the internal debugger is created without file access). The only files the adapter opens are the ones that `launch.json` asks for (`rom`, `disks`, `load`).

## Consistency with the native debugger

The automated tests run the same sequence of steps (`stepIn`, `next`, `stepOut`) through the adapter and through `apple2-debugger` and compare all the registers at each step.

## Limitations

- One thread (the 6502 CPU), no exceptions, no conditions on breakpoints and no `setVariable`.
- The adapter plays no sound and draws no screen.
- The network cards, the real serial port and the printer are not connected to the host.
