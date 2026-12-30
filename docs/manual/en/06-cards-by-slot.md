# Cards by slot

The Apple II has seven expansion slots (1 to 7), slot 0 of the ][ and ][+ (for the Language Card) and, on the //e, the AUX slot. Each slot takes one card. On the command line, `-sN name` puts a card in slot N; in the configuration, the slots tab does the same. The **Machines** screen (first key of the button bar) shows the motherboard with the cards in the slots, and there you can also add, change or remove a card.

## Where each card can go

**Slot 0** (][ and ][+ only): Language Card (16K) or Saturn 128K. Options: `-s0 languagecard` (or `lc`), `saturn` (128K), `saturn64` and `empty`.

**Slots 1 to 7:**

| Card | Name in `-sN` | Instances |
|---|---|---|
| Disk II | `diskii`, `diskii13` | several |
| Hard disk controller | `hdc`, `hdc-sp`, `hdc-bm2`, `hdc-bm4` | several |
| Parallel printer | `parallel` | 1 |
| Super Serial Card | `ssc` | 1 |
| Mouse | see the configuration | 1 |
| Saturn 128K | `saturn`, `saturn128` | several |
| Mockingboard C | see the configuration | several |
| Phasor | see the configuration | several |
| MegaAudio | `megaaudio` | several |
| SD Music | `sdmusic` | several |
| SAM | see the configuration | several |
| VidHD | `vidhd` | 1 |
| Breakpoint card | `breakpointcard` | several |
| Uthernet, Uthernet II | see the configuration | 1 |
| Z80 SoftCard | `z80`, `softcard` | 1 |
| PCPI Appli-Card | `applicard` | 1 |
| The Mill (6809) | `themill` | 1 |
| ALF AD8088 | `ad8088` | 1 |
| 4Play, SNES MAX | see the configuration | 1 |

**AUX slot** (//e only): empty, 80 columns (1 KiB), Extended 80 columns (64 KiB) or RamWorks III (up to 16 MiB). On the command line: `-aux empty|std80|ext80|rw3`. `-r N` chooses RamWorks III with N banks of 64K (1 to 256).

Defaults: the ][ has no Language Card; the ][+ has the Language Card in slot 0; the //e has the Extended 80 columns.

## Disk II

Usually in slot 6 (sometimes a second one in slot 5). Each card has two drives. Options: the file of each drive, the 13-sector firmware (for DOS 3.2) and the option to disconnect a drive (`-d1-disconnected`, `-d2-disconnected`). See "Disk images".

## Hard disk controller (HDC)

Usually in slot 7. Up to 8 units per card, in `.hdv`, `.po` or `.2mg` files. See "Disk images".

## Parallel printer

Usually in slot 1. Everything the Apple prints goes to a text file (the name can be configured); with `-use-real-printer` it can also be sent to a real printer (Windows only). Card options: the output file, the encoding conversion for clones (for example Pravets 8 MIK to ASCII), the filter of non-printable characters, appending to the previous file and the idle time (10 seconds by default) after which the file is closed. The [virtual printer](17-virtual-printer.md) has its own idle time (120 seconds by default) and its own profile: Epson LX-310 or Epson JX-80 (color). Printing pictures on a real printer can use dozens of pages; turn off the filter and the conversion in that case.

## Mouse (AppleMouse)

Usually in slot 4. See "Joystick and mouse".

## Super Serial Card (SSC)

Emulates an SSC with the jumper block in the MODEM position, in any slot (usually slot 2). It communicates through a serial port of the computer or through a **TCP** server (port 1977 by default; change it with `-ssc-tcp-port`).

Warning: in TCP mode the program listens on **all network interfaces** of the computer, like AppleWin. Use a firewall if you do not want to expose the port.

Fixed DIP switches: 9600 baud, CIC mode, 1 stop bit, 8 bits, no parity, no line feed and with interrupts. The emulated 6551 supports receive and transmit interrupts, RTS/CTS, DSR/DTR and the undocumented 115200 baud rate.

Features not emulated, as in AppleWin: setting the DIP switches, echo mode and BRK transmission of the command register, the external clock, the rates from 50 to 150, 1800, 3600 and 7200 baud (mapped to the nearest rate), and the overrun, framing and parity error bits of the status register. DCD follows DSR; the option `-dcd` (or `-modem`) makes the program use the real DCD state of the serial port.

In TCP mode the configured rate does not matter: data goes through with no speed limit. Apple code that reads the status register more than once in the interrupt routine may lose data. With an active TCP connection, the DCD and DSR bits of the status register stay at zero, and so does CTS (DIP SW2).

To use the Apple // Game Server (AGS): start the Apple in Applesoft, type `IN#2` and, on the computer, run AGS with `localhost 1977 apple2e`. Only the //e Enhanced works.

## Mockingboard, Phasor, MegaAudio and SD Music

They can go in any slot, but many programs require slot 4 (some use two boards in slots 4 and 5, like Ultima V).

- **Mockingboard C**: two AY-3-8913 (three channels each, with tone, noise and envelope) controlled by two 6522, and an SSI263 (speech). The 6522s generate timer and end-of-phoneme interrupts.
- **Phasor**: equal to two Mockingboards, with four AY-3-8913. It starts in a mode identical to the Mockingboard C and software can switch it to native Phasor mode (four AY) or Echo+ (without the TMS5220 speech chip).
- **Speech**: up to two SSI263 (SSI263P, the original with the reset bug, or SSI263AP, the fixed version) and an aftermarket modification with the Votrax SC-01 (`-sN sc01` or `no-sc01`). The SSI263 emulation is basic: it plays the phonemes at a fixed rate, with no inflection or filters. The SC-01 is emulated by remapping its phonemes to those of the SSI263.
- **Chips**: `-sN ay-socketK=chip` (K from 0 to 3) chooses `empty`, `ay8910`, `ay8912`, `ay8913` or `ym2149`; `-sN socketK=chip` (K 0 or 1) chooses `empty`, `ssi263p` or `ssi263ap`. `-sN 6522a-bad` and `6522b-bad` simulate a faulty 6522.
- **MegaAudio** and **SD Music** are extra boards (see `-mb-audit` on the command line).

## SAM

An 8-bit digital-to-analog converter (Software Automatic Mouth) that can go in any slot. The sound comes out of the same speakers of the computer.

## Z80 SoftCard

Emulates the CP/M card with a complete Z80. Usually in slots 4 or 5.
On the command line: `-sN z80` or `-sN softcard`.

## Cards with their own processor

The SoftCard requests the bus and stops the 6502 while the Z80 works. The three cards below have an **autonomous CPU**: their processor works together with the 6502. AppleWin has none of the three. Each one goes in any slot from 1 to 7, one of each per machine. Of their system software, the program only includes the MS-DOS base disk, for the AD8088.

The options of each one are chosen in the configuration or, on the command line, with `-sN-opt key=value`. The ROMs can be replaced by a file of yours (`rom-<name>`); if the file is invalid, the built-in ROM is used.

### PCPI Appli-Card (StarCard)

A 6 MHz Z80B with 64 KB of its own RAM, for PCPI's CP/M 2.2. On the command line: `-s5 applicard`. The 2 KB ROM can be replaced (`rom-boot`). With the `STARCPM` disk in drive 1, CP/M reaches `A>`; a SoftCard disk does not boot, but it can be read in drive 2 (`DIR B:`). Details in [Appli-Card](../../cartas/appli-card.md) (in Portuguese).

### The Mill (6809)

The Stellation Two The Mill, with a 6809 at the Apple clock. On the command line: `-s2 themill`. The `mapping` option chooses the memory map: `original` (default) or `os9`, the one of the OS-9 daughter board (`-s2-opt mapping=os9`). The ROM socket ships empty; a 2 KB or 4 KB PROM goes in through `rom-socket`.

The demo of the card's disk (`-DEMO1`) uses the ][+ interrupt vector and does not work on the //e. Difference from the real card: the 6502 keeps full speed while the 6809 runs (on the card it drops to about 20%). Details in [The Mill](../../cartas/the-mill.md) (in Portuguese).

### ALF AD8088

An 8088 coprocessor that runs CP/M-86, MS-DOS and the ALF programs (for example `FTL`, which moves the Applesoft math to the card). On the command line: `-s5 ad8088`. The `ram` option chooses the memory: `plus` (default), `2k`, `8k`, `ad128k` or `ad512k`; CP/M-86 needs more than the on-board RAM, and the default `plus` is enough.

The built-in PROM belongs to this project, it is **not the original ALF one**, and can be replaced by a 2 KB or 4 KB file (`rom-prom`).

- **CP/M-86:** boots up to `C>`.
- **MS-DOS 2.0:** it is the third-party port "Reboot Camp '83". The program includes a free MS-DOS base disk: on the Machines screen, on a machine with the AD8088 and hard disk 1 empty, use **Insert the MS-DOS disk** (see [Hard disk](05-disk-images.md#ms-dos-base-disk)). On this disk DOS prints to the [virtual printer](17-virtual-printer.md) (`PRN`, `LPT1`, Ctrl-P), with a parallel printer card in the machine. The larger image, with third-party games and programs, you build on your own computer; on it the DOS printer does not print.

How to build and open MS-DOS and what was verified: [AD8088](../../cartas/ad8088.md) (in Portuguese).

## Clocks

- **No-Slot Clock** (Dallas DS1216 SmartWatch): sits under an Apple II ROM chip. It is present by default and does not get in the way when not used; `-no-nsc` removes it. It needs a software driver (DOS and ProDOS); the driver then emulates a Thunderclock. On the //e, which drivers work depends on where the chip is: socket "CD" or "CF" (all drivers), "EF" (no known driver) and slot ROM (NS.CLOCK.SYSTEM). On the ][ and ][+, the "F8" socket does not work yet with ProDOS-8 2.5.0a8.
- **Slot clock (ThunderClock Plus and the TK3000 ROM clock)**: a uPD1990AC calendar with 2K of firmware. In AppleWin this card is only a skeleton; here there is a new implementation based on the original firmware. There is no way yet to choose it in the configuration or on the command line.
- In ProDOS, the load order of the drivers matters: NS.CLOCK.SYSTEM chains to the next driver and must be the first; ZIP.SYSTEM does not chain and must be the last.

## Uthernet I and II

Usually in slot 3. The Uthernet lets you browse the internet on the Apple II with the Contiki system.

- **Uthernet I** emulates the CS8900A chip and uses a network interface of the computer through libpcap (Npcap on Windows), in a build with the `pcap` feature.
- **Uthernet II** emulates the W5100 chip with four sockets. TCP and UDP sockets are mapped to sockets of the computer (so they work without Npcap/libpcap); IP RAW and MAC RAW sockets need the raw network backend. There are also AppleII-Rust extensions: `LISTEN` for TCP servers and binding UDP sockets to the requested port.
- **Virtual DNS**: an AppleWin extension, with no equivalent in real hardware. When it is checked, the W5100 register 0x28 returns 0x00 and Apple programs that know how to use the virtual DNS (such as A2Stream) resolve names through the computer. When unchecked, the W5100 behaves like the real one (0x28). Using it with programs that do not know it is harmless.
- Limitations inherited from AppleWin: PPPoE, interrupts and SPI are not implemented, the server side has had little testing, and after loading a save state the TCP and UDP sockets are closed.
- If there are problems, disable firewalls that block the interface (AppleWin mentions ZoneAlarm). On Windows, Wi-Fi with WinPcap does not work; a virtual machine with a network card in bridge or NAT mode works around this.

## VidHD

Any slot (in slot 3 it coexists with the 80-column card of the //e). It gives all models the Super Hi-Res mode of the IIgs, used for example by Total Replay. The card is detected by three ROM bytes and mirrors the //e soft switches and the IIgs video registers. Not modeled: the 80x45 text modes and the border color.

## 4Play

Usually in slots 3, 4 or 5. The real card allows up to four Atari joysticks. The first two controllers of the computer act as joysticks 1 and 2. It uses only the slot's DEVICE SELECT space, so it coexists with the 80-column card of the //e (on a PAL //e it requires a slot riser).

## SNES MAX

Usually in slots 3, 4 or 5. Allows two Super Nintendo controllers with all 12 buttons. The first two controllers of the computer are used, preferably with 12 buttons or more. Some controllers (for example 8BitDo NES30 Pro) need remapping: use `-snes-max-alt-joy1` or `-snes-max-alt-joy2`, or a mapping file of your own with `-snes-max-user-joy1 file` and `-snes-max-user-joy2 file`.

## Breakpoint card

An auxiliary card for testing the debugger (as in AppleWin). The test code writes to a 32-entry queue the breakpoint hits it expects; on each hit reported by the debugger, one entry is compared and the card raises an IRQ if they differ. It is only useful for those who develop or test the debugger itself.

## Game I/O Connector: dongles

The internal game connector accepts four copy-protection dongles: Southwestern Data Systems (SpeedStar), Dynatech/Cortechs (CodeWriter), Robocom (Robo 500/1000/1500, RoboCAD) and Hayden (Applesoft Compiler). They can fix the state of the buttons, interfere with the Shift key modification and with RGB cards. On the ][ and ][+, a selected joystick stays connected at the same time as the dongle.

## Status in the frontend

The libraries of all the cards above exist and have tests. Which of them the frontend already creates when you select them is described in "Differences from AppleWin".
