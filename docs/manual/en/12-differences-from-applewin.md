# Differences from AppleWin

The goal of the project is parity with the current AppleWin on all three platforms. This page is the honest list of what is still missing or different. It describes the state of this code in 0.3.0-alpha.1 and in the unreleased changes listed in the [CHANGELOG](../../../CHANGELOG.md) (in Portuguese). 0.3.0-alpha.1 is a development milestone, with no published packages. The numbers and the evidence are in the `docs/conformance` folder of the repository (see `relatorio-final.md` and `gaps-and-known-limitations.md`, both in Portuguese); here is what matters to people who use the program.

## What was measured against AppleWin

"Measured" means that an automated test ran AppleWin (an executable Oracle, based on the Linux fork by audetto) and AppleII-Rust with the same settings and compared the result. On Windows, the automated tests pass on a Windows 11 virtual machine, but use with a real video card, sound and controllers has **not** been verified yet; macOS has **not** been tested. The window with the new interface (from 0.3.0-alpha.1 on, including the Machines screen) was checked on a Windows 11 virtual machine; it was **not** tested on macOS. On the same virtual machine, the language switch, the MS-DOS disk, MS-DOS on the AD8088 and printing from DOS also passed. Sound was inconclusive: nobody listened to the output.

- **CPU and timing.** Instruction by instruction trace identical (cycle, PC, registers and flags) over 2 to 5 million cycles on the ][, ][+, //e and //e Enhanced models, including the DOS 3.3 boot; more than 10 million 6502 and 65C02 hardware vectors.
- **Video.** 1,573 full screens compared pixel by pixel (all modes, the 9 video types, NTSC and PAL, RGB and VidHD cards). This includes the floating bus scene of Ansi Story on the PAL Color Monitor (AppleWin #241), which used to differ by 1 pixel.
- **Disk.** 56 Disk II and hard disk cases, more than 103 million instructions compared, with the final image checked. Includes real WOZ images from the AppleWin corpus.
- **Save states.** 88 of 115 real `.aws.yaml` files (from AppleWin 1.32.1.0 and the AppleWin-Test corpus) import and run 100,000 cycles with the same trace as AppleWin; none diverges. The other 27 could not be compared (disk image missing from the corpus, real network or serial, real time, Shift Key Mod, Z80).
- **Audio.** The chip writes, timers and interrupts of the Mockingboard, the Phasor and the SSI263 have events identical to AppleWin's, cycle by cycle. The waveform (PCM) is not identical (see "Accepted limitations"). The 6522 IRQ on the last cycle of the opcode (AppleWin #1176) is handled as in AppleWin.
- **Cards that AppleWin does not have.** PCPI Appli-Card, The Mill (6809) and ALF AD8088 (8088) only have the project's own tests: there is no Oracle for them.
- **Z80.** The core passes the 1,604,000 SingleStepTests vectors and the ZEXDOC and ZEXALL tests. It was not compared with AppleWin's Z80.
- **Debugger.** Of the 91 AppleWin debugger issues that apply, 79 have a passing test (including the six approved divergences), 7 depend on a window and input and have no Oracle, and 5 stay as in AppleWin (see below).

Still not compared: command line, settings window, F1 to F12 shortcuts and menus (only the project's own tests); video of the clones (Pravets, TK3000, Base64A, J-Plus); third-party games; physical hardware (gamepad, serial, real network, audible sound).

## Divergences approved by the owner

In a few places AppleII-Rust deliberately does something different from AppleWin (commit `a8f0d1d`), because AppleWin has a defect there that only gets in the user's way. The points below were approved by the project owner on 21 October 2026 ([ADR 0006](../../adr/0006-divergencias-aprovadas-pelo-dono.md), in Portuguese). None of them touches the hardware emulation (CPU, memory, video, disk, audio, cards). The technical table, with the AppleWin code and the test for each one, is in `docs/conformance/gaps-and-known-limitations.md` (in Portuguese).

- **Pravets printer (#916).** The Latin to Cyrillic conversion comes out right (CP-1251). In AppleWin the tables were saved with the wrong encoding and the text comes out broken.
- **`DebuggerAutoRun.txt` (#855).** The script runs with the machine ready: `bsave` and `bpx` from the script work. In AppleWin the script runs before memory exists and these commands have no effect.
- **Alt+F2 (#1396).** Alt+F2 keeps Open Apple pressed after the restart, which lets you, for example, skip the hard disk boot. In AppleWin, F2 releases Open Apple.
- **Full screen (#280, #358, #1374, #117, #932, #1448).** The screen takes the full height of the monitor, keeps the 4:3 ratio (never stretches on a wide screen) and is centred; the scale uses the monitor where the window is, and the "Fastest" speed works on all models. The "Integer scaling" option brings back AppleWin's integer scale.
- **Debugger (#114, #245, #458, #466, #468, #1381).**
  - `SYMUSER LOAD file.sym` loads the file even without quotes, and `SYMUSER SAVE` writes the file and shows a message.
  - `SYM` accepts names with `#` (such as `CMDNTB.PR#`), and `CD ..` really goes to the parent directory.
  - Ctrl+Print Screen copies the 48 console lines, not only 43.
  - `DA` with an exact symbol no longer shows `da A_2101-1` when `B_2100` exists.

## Accepted limitations

These points are still different from AppleWin, and the owner decided they do not block the release (ADR 0006). They remain FAIL in the reports; they are never counted as PASS.

- **PCM of the Mockingboard/Phasor and of the speaker, and the first SSI263 phoneme (5 cases).** The chip events are identical to AppleWin's, cycle by cycle, but the samples differ, because AppleWin generates sound in time slices of the computer it runs on (sample blocks about 0.4% shorter, speaker sampled every 23 cycles, end of phoneme seen only every ~1000 cycles). AppleII-Rust generates each sample on the exact cycle. In practice, the sound is the same to the ear, but not bit for bit. The cases: `audio-ay-tone-pcm`, `audio-ay-envelope-pcm`, `audio-ay-noise-pcm`, `audio-speaker-clicks-pcm` and `audio-ssi263-phonemes-p333`.

## Differences that still exist

- **Debugger, same as AppleWin on purpose.** The owner kept parity in: single quotes (high bit set) and double quotes (high bit clear) in searches (#713), the order and repeated names of `APPLE2E.SYM` (#1145) and only 4 of the 9 symbol tables loaded at startup (#1377).
- **Debugger, postponed.** The `M` mini dump of the Language Card by bank or slot (#1426 and #1431) does not show bank 2 with the LC off, as in AppleWin; the fix requires exposing the LC per bank in the core and was left for later.
- **Wait cursor (AppleWin #781).** AppleWin shows the wait cursor while loading a large save state; AppleII-Rust does not change the cursor.

## Where AppleWin differs from the hardware and AppleII-Rust copies AppleWin

AppleII-Rust follows AppleWin where it differs from the real hardware (ADR 0004). No deviation from the hardware has been approved as an intentional divergence (the approved divergences above are not about the hardware).

- The 65C02 does not have the Rockwell/WDC instructions `BBR`, `BBS`, `RMB`, `SMB`, `WAI` and `STP`: they are 1-cycle NOPs.
- The "phantom" cycles (spurious reads and writes of some addressing modes, which on real hardware can touch `$C0xx`) are not done.
- The floating bus with `RAMRD=1` reads auxiliary RAM, like AppleWin; real hardware would read main RAM.
- NMI does not reach the CPU, as in AppleWin. The Z80 SoftCard does not wire the interrupt lines, as in AppleWin.
- Uthernet II without SPI, PPPoE and interrupts; cassette tape not emulated; Apple IIc only a skeleton; VidHD without 80x45 text or border colour.

## Card factory

From the configuration, the front end creates the three cards with their own processor (which AppleWin does not have) and all the cards that AppleWin accepts: Disk II (including the 13-sector firmware), hard disk controller (images from the configuration), Super Serial Card (TCP, a COM port with the `serialport` feature, or local loopback), parallel printer (the virtual printer, the `Printer.txt` file or another chosen one, or both), Uthernet I and II (a real network requires the `pcap` feature; without it the card has no network, but the Uthernet II virtual DNS works), Mockingboard C, Phasor, MegaAudio, SD Music, SAM, mouse, Z80 SoftCard, 4Play, SNES MAX, VidHD (the screen becomes 640x400 and Super Hi-Res is drawn), Breakpoint card, No-Slot Clock, game port dongles, Language Card, Saturn, RamWorks and the AUX card. Generic Clock and Echo are "empty" cards in AppleWin too.

Limitations: the ThunderClock Plus exists in the library, but there is no way to choose it in the configuration (AppleWin does not offer it either). The Breakpoint card receives the debugger breakpoints. The Mockingboard has one AY type per socket (the four Phasor sockets and the `6522a-bad` and `6522b-bad` keys exist). On the SNES MAX, the computer's controllers and the `-snes-max-*` options are connected.

## Interface

- **Settings window.** It reproduces the AppleWin pages (Configuration, Input, Slots, Advanced and the options of each card), plus a Sound tab for the sound switches that AppleWin only has on the command line. There is a single volume, as in the current AppleWin. Without the `pcap` feature, the list of network interfaces comes from the system (`if-addrs`), described by their IP addresses; the list of serial ports comes from `serialport` and a per-system scan.
- **Single window.** The screen, the bar and the help and settings windows are drawn inside the same window, with the egui library, not with system dialog boxes.
- **Language.** The interface and this manual exist in Brazilian Portuguese and in English, with the **Language** option in Configuration; Help follows the language.
- **Help.** F1 opens this manual inside the emulator, instead of AppleWin's CHM file.
- **Disks.** The drive menu (Ctrl+F3/F4 or right click) has insert, eject, write protection, recent images, swap drives and "Create new disk" (blank, DOS 3.3 or ProDOS). Hard disks appear in the same menu and the change takes effect at once. "Open as Read Only" is a button in the drive menu (the system file chooser does not have the checkbox). Dropping a file follows AppleWin (drive 2 if dropped on the drive 2 button; restarts, unless dropped on the drive 1 button); on Windows, winit does not report the position of the dropped file, so the last cursor position is used. There is no "Send to CiderPress" menu. What takes effect at once and what asks for a restart is in "Disk images".
- **Machines screen.** The first key of the bar (**Machines**) opens the list of **saved machines**, named configurations that AppleWin does not have: model, memory, cards with options and ROMs, and disks. It shows the model's motherboard seen from above, with each card in its slot; the slot list is on the **List** tab. Each machine is a TOML file in the `machines/` folder, next to `settings.toml`.
- **File type registration.** AppleWin registers the disk extensions on Windows; this program does not. On Linux, the package installer associates disk images and save states with the program.
- **Full screen.** Alt+Enter toggles full screen; with `-alt-enter=open-apple-enter` (or by unchecking the option) it becomes Open Apple + Return, as in AppleWin.
- **Track and sector status** of the drives (2x) is shown in the status line, not in a tooltip on the LED. The sector (`S??`) is the one of the DOS 3.3 or ProDOS RWTS, as in AppleWin.
- **Volume.** There is a single volume ("Master volume"), which applies to the speaker and the Mockingboard, as in the current AppleWin; the old "Speaker Volume" is read as the same value.

## Keyboard

- **Ctrl+V** does not paste (it sends ^V to the Apple, as in AppleWin); the extra paste is Ctrl+Shift+V. AppleWin does not play drive sounds, and neither does this program.
- With the Z80 SoftCard in use, pasting waits for the program to ask for each key; in AppleWin keys are lost under CP/M.
- The Print Screen image goes to the current directory as `AppleWin_NNNN.png`. Ctrl+Print Screen copies the 40 or 80 column text and page 2, like AppleWin.
- The "SHIFT key mod" connects Shift to button 2 and, as in AppleWin, does not count as joystick 1: the timing of paddles 2 and 3 stays "always active".
- The system key capture options (`-hook-alt-tab`, `-no-hook-system-key` and others) are accepted, but they only make sense in AppleWin for Windows and have no effect here.

## Debugger

- The keyboard shortcuts of the AppleWin debugger (arrows, Tab, Space to step, Shift+Space to step out of a subroutine, Ctrl+Space to step over, Ctrl+digits as bookmarks, mouse wheel, Home/End, Page Up/Down) exist. Ctrl+F11 as a step is an extension. The paging of long console output (`...press SPACE continue, ESC skip...`) was not ported: the console can be scrolled.
- The command names and syntax are AppleWin's. `ME` (memory editor) is not implemented in AppleWin either. In this program, memory breakpoints do not see hard disk DMA, `TL` acts like `T`, and `CODE1`, `DATA1`, `SOURCE1`, `SOURCE2`, `BPEDIT` and `SYNC` are accepted with no effect (see "Debugger").

## Files and settings

- **Configuration format.** AppleWin keeps its settings in the Windows Registry (or in an INI file on Linux). This program uses a TOML file. In Configuration, the **Import AppleWin settings...** button reads an AppleWin `.reg` or INI file; **OK** applies it.
- **`-conf file`**: an AppleWin `.ini` or `.reg` is imported at startup; any other file is read and written as an alternative `settings.toml`. `-current-dir`, `-load-state`, `-screenshot-and-exit` (writes a PNG and quits) and `-debugger-auto-run` work. `-power-on` is accepted (the program already starts running, with no logo screen).
- **`--help`, `-h` and `--version`** print the text and quit.
- **Command line.** Cards, disks and other hardware items given on the command line apply only to that run and are not saved (see "Command line").
- **Save state.** F11 and F12 (and the Save state and Load state buttons) open the file chooser, as in AppleWin, and use AppleWin's YAML format; when saving, the suggested name is a `.star` with date and time (AppleWin suggests the current file). The "Save state on exit" file is still `SaveState.aws.yaml` or the name of the inserted disk. "Save state on exit" is respected. Dropping a `.star` or `.aws.yaml` on the window loads it. The default name does not change by itself when you swap disks during the session.
- **`DELREG.INF`.** It does not exist; to restore the defaults, delete `settings.toml`.

## Emulation

- **CPU.** The undocumented NMOS 6502 opcodes that AppleWin implements (ASO/SLO, RLA, LSE/SRE, RRA, AXS/SAX, LAX, DCM/DCP, INS/ISC, ANC, ALR, ARR, XAA, OAL, SAX, LAS, AXA, SAY, TAS, XAS, the NOPs with correct size and cycles, and the HLT that locks the PC) were ported with the same formulas, including the quirks (for example, DCP of $00 clears the carry). The 65C02 does not have the Rockwell/WDC instructions (BBR, BBS, RMB, SMB, WAI, STP): $CB and $DB are 1-cycle NOPs, same as AppleWin. Klaus Dormann's extended test runs with these instructions emulated by the test itself (the pure version is `#[ignore]`). Reset follows AppleWin's `CpuReset` (S goes down 3, flags preserved); the emulation does no false reads (the only one is that of the Mockingboard 6522, in the card). NMI does not reach the CPU, as in AppleWin (there the handling is disabled in the code).
- **Apple IIc.** Only the skeleton, same as AppleWin.
- **VidHD.** The 80x45 text modes and the border colour are not modelled, as in AppleWin. The 640x400 screen and Super Hi-Res were compared pixel by pixel.
- **Z80.** No interrupt delivery by the card, as in AppleWin. In the repeating block instructions (`LDIR`, `CPIR`, `INIR`, `OTIR`), bits 3 and 5 of F follow the hardware, which is a possible difference from AppleWin's Z80; it has not been compared or approved as an intentional divergence yet.
- **RGB cards.** The state of the AppleColor/RGB card (mode, previous AN3, bit 7 inversion) goes into and comes back from the save state.
- **Uthernet II.** PPPoE, interrupts and SPI are not implemented (unsupported modes fail closed), as in AppleWin; the server side has local loopback tests, and TCP and UDP sockets are closed when a save state is loaded, as in AppleWin. There are extensions that AppleWin does not have: `LISTEN` for TCP servers and binding of UDP sockets to the requested port. On Windows, a UDP socket is no longer closed when a datagram larger than the free space or a port unreachable notice arrives: the behaviour is the Linux one on all systems (divergence approved on 22 October 2026).
- **Cassette tape.** Not emulated, same as AppleWin (only `$C020` and `$C060` read the floating bus).
- **SSC.** The 6551 limitations are the same as AppleWin's (see "Cards by slot").
- **Speech.** The duration and order of the SSI263 and SC-01 phonemes were compared with AppleWin; the timbre (PCM) of the speech is left to the listening script, which depends on a listener. The SSI263 plays the phonemes at a fixed rate, with no inflection or filters, like AppleWin.
- **No-Slot Clock on the ][ and ][+.** The "F8" socket still does not work with ProDOS-8 2.5.0a8, same as AppleWin.

## Extensions that AppleWin does not have

- **Card modules**: a single registry describes each card for the screens, the command line (`-sN-opt`), the TOML and the save state ([architecture](../../arquitetura-cartas.md), in Portuguese).
- **Cards with their own processor**: PCPI Appli-Card, The Mill (6809) and ALF AD8088 (8088, with CP/M-86 and MS-DOS 2.0). See "Cards by slot".
- **Saved machines** and the **Machines** screen with the motherboard drawn.
- **`.star` files**: the suggested name when saving a state is `Save-State-AppleRust-yyyymmdd-hhmmss.star`; the content is the same YAML, and `.aws.yaml` is still valid.
- **Virtual printer** Epson LX-310 and JX-80, with preview, PDF and print archive (chapter 17).
- **Portuguese and English** in the interface and in the manual.
- Windowless execution layer (`--headless-frames`, `--dump-screen`, `--dump-text`, `--type`) for tests and continuous integration.
- Extension block in the save state YAML, which allows resuming exactly.
- ThunderClock Plus clock really emulated (in AppleWin it is a skeleton).
- UDP sockets and TCP server on Uthernet II.
- A deterministic core with no dependency on a window, audio or the system clock.
- Time-travel debugging (chapter 16), DAP adapter for VS Code (chapter 15) and an educational Assembly lab (chapter 14).
- Opt-in web front end prototype (WASM), with no weight on the desktop program.
