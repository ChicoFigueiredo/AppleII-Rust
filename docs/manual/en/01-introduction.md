# Introduction

AppleII-Rust emulates the Apple II family. The goal is to behave like AppleWin, and to behave the same way on all three operating systems. The machine core is deterministic: it does not depend on a window, on audio or on the computer's clock, and it advances cycle by cycle. The window, sound, joystick and files live in a separate layer (the frontend). So a disk that boots on one platform boots on the others, in the same number of cycles.

## What is emulated

**Models**

- Apple ][, Apple ][+ and Apple ][ J-Plus.
- Apple //e (original) and Apple //e Enhanced (with 65C02).
- Clones: Pravets 82, Pravets 8M, Pravets 8A, Base64A and TK3000 //e.

The Apple IIc exists only as a porting skeleton, with no ROM, the same as in AppleWin.

**Video.** 40 and 80 column text, lo-res, hi-res, double lo-res and double hi-res, on several monitor types: monochrome (green, amber, white or custom color), "Color (Composite Idealized)", "Color (RGB Card/Monitor)", "Color (Composite Monitor)", color TV and black and white TV. There are also 50% scan lines, vertical blending and the 50 Hz PAL standard.

**Memory.** 16K Language Card (slot 0), Saturn 128K, the four //e AUX cards (empty, 1K 80-column, Extended 80-column 64K and RamWorks III) and the floating bus.

**Cards and peripherals.** Disk II, hard disk controller, Super Serial Card, parallel printer, Epson LX-310 and JX-80 virtual printer, mouse, Mockingboard C, Phasor, SAM, Z80 SoftCard (CP/M), PCPI Appli-Card, ALF AD8088 (CP/M-86 and MS-DOS), The Mill (6809), clocks, Uthernet I and II, VidHD, 4Play, SNES MAX, Breakpoint card and copy protection dongles. See "Cards by slot".

**Tools.** Debugger, debugging in VS Code, educational lab, saved machines, save states, screenshots and pasting text from the clipboard.

**Languages.** The interface is available in Portuguese and English. You choose it in **Configuration** > **Interface** > **Language** (the default follows the system).

## How the manual is organized

Start with "Getting started". If you already know AppleWin, you can go straight to "Keyboard and shortcuts" (the keys are the same) and to "Differences from AppleWin".

## License

AppleII-Rust is free software, distributed under the **GPL-2.0-or-later**. It is a work derived from AppleWin and depends on the work of its authors; see "Credits and license".
