# Debugger

The debugger is a port of the AppleWin debugger (`Debugger/*.cpp`): command console, expression evaluator, disassembler, mini-assembler, symbol tables, breakpoints, watches and memory windows. The core does not depend on the interface (`apple2-debugger`). The front end draws the screen as an 80x48 character text grid in place of the Apple screen.

## Entering and leaving

- **F7** (the Debug button) enters the debugger, and **F7** again leaves it. If there are breakpoints, the program leaves in single-step mode (`stepping`): the screen, the keyboard and the mouse go back to the Apple II, the **Debug** key stays lit, and the debugger comes back when a breakpoint stops the machine.
- Inside the debugger, the keyboard goes to the console. Emulation stops.
- **Ctrl+F11** runs one instruction.
- Other ways out, which stay in stepping mode:

| Command | Speed | Video | Sound |
|---|---|---|---|
| `G` | normal (faster only while the disk is active) | accurate | accurate |
| `GG` | always maximum | periodic | muted |

- To return to the debugger while stepping, use F7.
- The `VERSION` command shows the emulator and debugger versions. Include them when you report a bug.

## Console keys

| Key | Effect |
|---|---|
| Characters | Type into the console |
| Enter | Runs the command; on an empty line, toggles the full-screen console (like Ctrl+~) |
| Backspace, Delete | Erase the last character |
| Esc | Clears the input line |
| Up and Down arrows, mouse wheel | On an empty line, move the disassembler cursor (with Shift, one byte at a time) |
| Right arrow | Follows the instruction target; with Shift or Alt, returns to the PC; with Ctrl, sets the PC to the cursor |
| Left arrow | Goes to the return address on the stack |
| Ctrl+Down arrow | On an empty line, runs to the cursor |
| Tab | On an empty line, moves the cursor to the PC; Ctrl+Tab switches windows |
| Space, Ctrl+Space, Shift+Space | On an empty line: one step, step over a subroutine, step out of the subroutine |
| Page Up, Page Down | On an empty line, move one page in the disassembler; with text on the line, scroll the console |
| Home, End | On an empty line, go to $0000 and $8000 |
| Ctrl+0 to Ctrl+9 | Goes to the bookmark; with Shift, sets the bookmark at the cursor |

With the console in full screen, the Up and Down arrows, Page Up, Page Down, Home and End scroll the output. There is no key to bring back a previous command. The `T`, `P`, `RTS`, `.`, `=`, `RET` and other commands do the same as the shortcuts.

## Screen layout

The grid has 80 columns by 48 rows. The disassembled code (or a data window) is on the left. The first information column has the registers, the stack, the targets, the zero page pointers and the soft switches. The second has the breakpoints, the watches, the video scanner and two memory dumps. The console is at the bottom. `CODE` (code), `DATA` (data) and `CONSOLE` (full-screen console) choose what is shown; `CODE2` and `DATA2` split the window. `CODE1`, `DATA1`, `SOURCE1` and `SOURCE2` are accepted but change nothing.

**Soft switches.** One column summarizes the video and the MMU. The first five show `$C050` (GR/TEXT), `$C052` (FULL/MIX), `$C054` (PAGE 1/2), `$C056` (LO/HIRES) and `$C05E` (DHGR/HGR), with the active one in inverse video. The next ones show `$C000` (80STORE), `$C002-$C005` (reads and writes go to main or AUX memory), `$C00C` (80COL), `$C00E` (ALTCHARSET) and main or AUX zero page and stack. The last ones show the Language Card: the bank (2 or 1; with `r`NN, the active RamWorks bank) and whether reads (LCR) and writes (LCW) go to RAM or ROM.

## Expressions and numbers

Values are hexadecimal. The evaluator accepts registers (`A`, `X`, `Y`, `PC`, `S`, `P`), symbols, `$` (does not read what follows as a register), `#` (literal value), `( )` for the word stored at an address, `@` for a search result (`@1` is the first) and the operators `+ - * // % & | ^ !` (`//` divides, `!` inverts the bits), always evaluated from left to right, with no precedence. Ranges use `,` (address and length) and `:` (start and end). The `CALC` command shows the result of an expression.

## Execution

| Command | Effect |
|---|---|
| `G [address] [skip,len]`, `GG` | Continues execution until PC = address. If the PC leaves the given range, returns to the debugger |
| `T` | Runs one instruction (steps into subroutines) |
| `P` | Runs one instruction, stepping over subroutines |
| `RTS` | Runs until the current subroutine returns |
| `TL` | Like `T` |
| `TF [file]` | Starts writing the trace to a file (`Trace.txt`); repeat to stop |
| `R register value` | Changes a register |
| `JSR address` | Calls a subroutine |
| `NOP` | Replaces the current instruction with NOP |
| `IN $C0xx`, `OUT $C0xx value` | Reads and writes I/O ports |
| `KEY` | Sends a key to the Apple |
| `CYCLES abs\|rel\|part`, `RCC` | Cycle counter mode, and reset of the partial count |
| `LBR`, `PROFILE`, `BENCHMARK` | Last branch, profile and benchmark |
| `DISK` | Queries and controls the Disk II drives (`INFO`, `SLOT`, `EJECT`, `PROTECT`) |

Example: `R PC FA62` sets the program counter to $FA62; `G C600 D000,3000` runs in stepping mode until PC = $C600 or until the PC leaves the range $D000-$FFFF.

## Going back in time

While the debugger is in use, the program records what the machine does and you can go back. The commands are **AppleII-Rust extensions** (AppleWin does not have them): `STEPBACK [n]` and `REWIND [n]` go back `n` instructions (1 if omitted) and `REPLAY` runs again up to the newest point. For example, `BPMW 400`, `G` and, when it stops, `REWIND 100` (256 instructions: numbers are hexadecimal). The reach is "since you opened the debugger". Details and limits in [chapter 16](16-time-travel-debugging.md).

## Disassembler and mini-assembler

`U address` disassembles. `A [address]` enters the mini-assembler; the following lines are instructions. `Z` and `X` mark bytes as data or code (`B` lists the data ranges). `DB`, `DW`, `ASC`, `DF` and `DA` define data (bytes, words, text, Applesoft floating point numbers, addresses). The assembler knows the 65C02 set when the CPU is a 65C02.

## Breakpoints

Breakpoints can be disabled and enabled again without losing their definition.

| Command | Effect |
|---|---|
| `BPX address[,len]` (or `BP`) | Stops when the PC is in the range |
| `BPR register [op] value` | Stops when a register satisfies the comparison |
| `BPA address[,len]` | "Smart" breakpoint: on `$C0xx`, an I/O one; elsewhere, PC and memory |
| `BPM address[,len]` | Stops on any access (read or write) to memory, by the CPU or by hard disk DMA |
| `BPMR`, `BPMW` | Reads only, writes only |
| `BPIO $C0xx` | Access to an I/O address |
| `BPV line[,len]` | Vertical position of the video scanner (disables itself when hit) |
| `BPD #`, `BPE #`, `BPC #` | Disables, enables, removes (`BPC *` removes all) |
| `BPL` | Lists |
| `BPSAVE`, `BPCHANGE` | Saves and changes (`BPEDIT` is accepted, with no effect) |
| `BRK [0\|1\|2\|3\|all] [on\|off]` | Stops on BRK or invalid opcodes |
| `BRKOP opcode` | Stops on an opcode |
| `BRKINT [on\|off]` | Stops right after an interrupt |

For hard disk DMA, reading a block writes to memory (`BPM` and `BPMW`) and writing a block reads from memory (`BPM` and `BPMR`). Only `=` breakpoints (an address or a range) count. The stop comes after the instruction that started the transfer, with one line per chunk hit, split at 256-byte pages (up to three per block): `HDD DMA to memory $2000-20FF` or `HDD DMA from memory ...`. If the chunk hit is the last one, the disk is not busy after the transfer, as in AppleWin. A transfer that falls on I/O (or, when reading, on ROM) always stops while the debugger is following execution, even with no breakpoint at that address: `HDD DMA to I/O memory or ROM at $C000` or `HDD DMA from I/O memory at $C000`.

Comparison operators: `=` (equal), `!` (different), `<`, `>`, `<=` and `>=`. Registers: `A`, `X`, `Y`, `PC`, `S` and `P`.

Addresses accept prefixes separated by `/` (the order does not matter and the letters can be upper or lower case): `s<n>` for the slot of a Saturn, a number for the RamWorks bank (00 is main memory) or the 16K bank of the Saturn, `l1` or `l2` for the 4K bank of the Language Card and `rom` for the ROM.

```
BPX < FA62
BPR A ! 0
BPV A0
BRK ALL ON
BPM E000,2000
BP 00/L1/D000
BP ROM/FF58
BPMW 01/D000,1000
BPM S3/7/L1/D800
```

## Memory

| Command | Effect |
|---|---|
| `MD1`, `MD2` (or `D`) | Hexadecimal dump in memory areas 1 and 2 |
| `MA1`, `MA2` | ASCII text |
| `MT1`, `MT2` | Apple text |
| `MEB address value...` | Writes bytes |
| `MEW address value...` | Writes words |
| `M destination source,length` | Moves memory |
| `MC destination source,length` | Compares two regions |
| `F address,length value` | Fills memory |
| `S`, `SH` | Searches for text or hexadecimal values; `@` shows the results |
| `BLOAD`, `BSAVE` | Loads and saves a region from or to a file |
| `ME` | Memory editor: not implemented, as in AppleWin |
| `TSAVE` | Saves the text of the Apple screen to a file |

Files are read and written in the debugger directory (`PWD` shows it, `CD` changes it).

## Watches and zero page

`WA` adds a watch, `WC` removes it, `WD` and `WE` disable and enable, `WL` lists, `WSAVE` saves. `ZPA`, `ZPC`, `ZPD`, `ZPE`, `ZPL`, `ZPSAVE` and `ZP0` to `ZP7` do the same for zero page pointers.

## Symbols

A symbol is a name tied to an address. The debugger reads symbol tables from text files, one symbol per line in the `ADDRESS NAME` format or, as in the ACME assembler, `NAME = $ADDRESS`, with `;` for comments. There are nine independent tables, each one can be turned on separately:

| Table | File |
|---|---|
| MAIN | `APPLE2E.SYM` |
| BASIC | `A2_BASIC.SYM` |
| ASM | `A2_ASM.SYM` |
| User1, User2 | `A2_USER1.SYM`, `A2_USER2.SYM` |
| Src1, Src2 | `A2_SRC1.SYM`, `A2_SRC2.SYM` |
| DOS33 | `A2_DOS33.SYM2` |
| PRODOS | `A2_PRODOS.SYM` |

The MAIN, BASIC and DOS33 tables are built into the program. At startup only MAIN, BASIC, DOS33 and User1 are loaded.

| Command | Effect |
|---|---|
| `SYM` | Number of symbols in the tables |
| `SYM symbol` or `SYM address` | Searches the tables |
| `SYM name = address` | Defines or changes a symbol of the user table |
| `SYMMAIN`, `SYMBASIC`, `SYMASM`, `SYMUSER`, `SYMUSER2`, `SYMSRC`, `SYMSRC2`, `SYMDOS33`, `SYMPRODOS` | Searches one table; `LOAD` reloads, `SAVE` saves and `CLEAR` empties |
| `SYMINFO`, `SYMLIST` | Summary, and search in several tables |

## Bookmarks

`BMA` adds or updates a bookmark (a marked address), `BMC` removes it, `BML` lists, `BMG` moves the cursor to a bookmark, `BMSAVE` saves.

## Video windows

`TEXT`, `TEXT1`, `TEXT2`, `TEXT80`, `TEXT81`, `TEXT82`, `GR`, `GR1`, `GR2`, `DGR`, `DGR1`, `DGR2`, `HGR`, `HGR0` to `HGR8`, `DHGR`, `DHGR1`, `DHGR2` and `SHR` show the memory as each video mode (the backslash `\` shows the Apple output until you press a key). `VIDEOINFO` configures the video scanner information.

## Colors and settings

`COLOR`, `MONO`, `BW`, `HCOLOR`, `FONT`, `DISASM`, `NTSC`, `SAVE` and `LOAD` show, change, save and load the debugger colors and display options. `ECHO`, `PRINT`, `PRINTF`, `LOG`, `RUN file` (runs a command script), `STARTUP` (reloads the startup symbols) and `SOURCE` (reads an assembly listing) complete the set; `SYNC` is accepted, with no effect, and `FONT` does not apply. At startup, the debugger runs the `DebuggerAutoRun.txt` in its directory; the `-debugger-auto-run file` command line option runs another script instead.

## Built-in help

`?` lists all the commands. `HELP command`, or just typing the command with no arguments, shows how to use it. The names and the help of each command come from the AppleWin table (`Debugger_Commands.cpp`).
