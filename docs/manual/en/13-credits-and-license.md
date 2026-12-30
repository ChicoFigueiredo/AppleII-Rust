# Credits and license

## License

AppleII-Rust is free software, distributed under the **GNU General Public License, version 2 or, at your option, any later version (GPL-2.0-or-later)**. The full text is in the `LICENSE` file of the repository. The program is distributed in the hope that it will be useful, but without any warranty, not even the implied warranty of merchantability or fitness for a particular purpose.

AppleII-Rust is a work derived from **AppleWin**, which is also GPL. The emulation behavior inherited from AppleWin was ported from its source code, and each ported module cites the original file. What AppleWin does not have, such as the virtual printer, the PCPI Appli-Card and the ALF AD8088, belongs to this project. The ROMs and resources copied from AppleWin are treated as in the original project.

The MS-DOS 2.0 base disk (`assets/msdos/msdos-base.hdv.gz`) contains only material under the MIT license; the authors and texts are in [assets/msdos/LICENSES.md](../../../assets/msdos/LICENSES.md) (in Portuguese).

## The AppleWin team

AppleII-Rust exists thanks to the work of the AppleWin team:

- Tom Charlesworth (project leader)
- Michael Pohoreski (debugger rewrite, half-pixel video, user interface improvements)
- Nick Westgate (floating bus, parallel printer)
- Linards Ticmanis (illegal or undefined opcodes)
- Glenn Jones (Uthernet card)
- Stannev (Pravets, the Bulgarian Apple II clone)
- Ken Wessen (CP/M support, from Fábio Belavenuto's TK3000 //e emulator)
- Sheldon Simms (2x window and NTSC emulation)
- Oliver Schmidt (consulting)

## Acknowledgements

The AppleWin team thanks these people, and so do we:

- Brian Broker: the original HTML/CHM help file, on which this manual is based.
- Thomas Stahl: vertical blending in "Color (Composite Idealized)" mode.
- Greg Hedger: SSI263 phoneme samples.
- Robert Hoem: hard disk card (module and firmware).
- The VICE team: TFE, Z80 and MC6821 PIA modules. In particular Spiro Trikaliotis (TFE), whose code Glenn Jones adapted for Uthernet.
- The FUSE team: AY-3-8910 module.
- Kyle Kim: mouse card support, from code by Apple in PC.
- Fábio Belavenuto: Brazilian TK3000 //e clone (and the original Z80Em integration).
- Bob Sander-Cederlof: Applesoft symbols (S-C DocuMentor).
- David Schmidt: help file updates.
- Mike Harvey, founder and editor of Nibble magazine.
- Andrea Odetti: source code portability and the Uthernet II card.
- Iván Izaguirre: Taiwanese Copam Base64A clone.
- Arnaud C: debugger suggestions and help with 6502, 6522 and video timing.
- Cyril Lambin: RGB card and monitor rendering, debugger improvements.
- Alex Lukacz: 4Play and SNES MAX cards.
- Matthew D'Asaro: game connector copy protection dongles.
- Erik Struiksma: SNES MAX mapping files.
- John Leffingwell: LFSR logic of the CodeWriter dongle.
- Hugh Hood: loan of the Robocom dongles.
- Klaus Dormann: 6502/65C02 functional test suite used in `apple2-cpu`.
- Stanislav Georgiev: historical text about the Pravetz clones.

## About the Pravetz clones

In the 1980s Bulgaria was the largest computer manufacturer in the region. The IMKO 1 and IMKO 2 models (1980 and 1982) were Apple II clones; in 1983 the IMKO 2 was renamed Pravetz 82. The Pravetz 8M had two CPUs (6502 and Z80 for CP/M) and 64 KB of RAM. Then came //e clones: 8E, 8A, 8C and 8S.

## Open source

The source code, issue reports and contributions are at:

- GitHub: https://github.com/ChicoFigueiredo/AppleII-Rust
- GitLab: https://gitlab.com/chico-figueiredo/opensourcechico/AppleII-Rust

The original AppleWin: https://github.com/AppleWin/AppleWin
