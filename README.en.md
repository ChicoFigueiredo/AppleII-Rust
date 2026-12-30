# AppleII-Rust

[Português](README.md) · **English**

An Apple II emulator written in Rust, for **Linux, Windows and macOS**. It is a rewrite of [AppleWin](https://github.com/AppleWin/AppleWin) that aims for the same behaviour, and adds what AppleWin does not have: cards with their own processor (CP/M, OS-9 and MS-DOS), virtual dot-matrix printers that produce PDF, and saved machines with names.

| Machines and cards | MS-DOS on the 8088 card |
|---|---|
| ![Machines screen, with drawings of the motherboard and the AD8088 card](docs/imagens/maquinas.png) | ![MS-DOS 2.11 at the C> prompt](docs/imagens/ms-dos.png) |

**Current version: [0.3.0-alpha.2](https://github.com/ChicoFigueiredo/AppleII-Rust/releases/tag/v0.3.0-alpha.2)**, a pre-release with a ready-made package for Linux x86_64 only; on the other systems, build the code (below). What is new is in the [CHANGELOG](CHANGELOG.md) (in Portuguese).

## Install on Linux

```sh
git clone https://github.com/ChicoFigueiredo/AppleII-Rust.git
cd AppleII-Rust
./instalar.sh
```

The script builds the program and installs it for your user only, in `~/.local`, without `sudo`, with an icon in the menu and on the desktop. It needs [Rust](https://rustup.rs) and, on Debian and Ubuntu, these packages:

```sh
sudo apt-get install pkg-config libasound2-dev libudev-dev libxkbcommon-dev libwayland-dev
```

A Vulkan driver is also needed (Mesa or the one for your graphics card). Other options (the script's messages are in Portuguese):

| Command | What it does |
|---|---|
| `./instalar.sh --atualizar` | update: gets the latest code, builds it and installs over the old one |
| `./instalar.sh --pacote FILE` | installs a ready-made `apple2-rust-*-linux-x64.tar.gz` package, without building |
| `./instalar.sh --sem-icone` | installs without the desktop icon |
| `./instalar.sh --remover` | uninstalls; your configuration and your files stay |

## Windows and macOS

On Windows, install Rust with the MSVC toolchain (Visual Studio Build Tools with "Desktop development with C++"). On macOS, run `xcode-select --install` and install Rust. Then, on both:

```sh
cargo build --release
```

The program is `target/release/apple2-rust` (`apple2-rust.exe` on Windows). On Windows there is also `apple2-rust-console.exe`, the same program for use in a terminal with `>` or `|`.

## Use

```sh
apple2-rust                                    # opens the last machine used
apple2-rust -d1 dos33.dsk -d2 data.dsk
apple2-rust -model apple2p -s0 lc -50hz
apple2-rust --headless-frames 300 --dump-screen boot.png   # no window, for tests
```

The [assets/disks](assets/disks) folder has a DOS 3.3 disk and a ProDOS disk to start with. The main keys:

| Key | Action |
|---|---|
| F1 | Opens the manual in the program |
| F2 | Powers on or restarts; Ctrl+F2 = Ctrl+Reset |
| F3, F4 | Picks the disk of drive 1 or 2 |
| F6 | Full screen |
| F7 | Debugger |
| F8 | Configuration |
| F11, F12 | Saves and loads the state |

The **full manual** opens with F1, in the language of the interface, and is available in [English](docs/manual/en/00-index.md) and in [Portuguese](docs/manual/00-indice.md). There is also an [illustrated printer manual](docs/manual/en/printer.html) (download it and open it in a browser), with a Print Shop card in black and in colour.

## What is emulated

- **Models:** Apple ][, ][+, ][ J-Plus, //e, //e Enhanced and the clones Pravets 82/8M/8A, Base64A and TK3000 //e. The Apple I is out of scope ([ADR 0005](docs/adr/0005-apple-i-fora-do-escopo-ate-decisao.md), in Portuguese).
- **Video:** text, 80 columns, lo-res, hi-res and double hi-res, on NTSC and PAL TVs and monitors, monochrome monitors and RGB cards.
- **Memory:** Language Card, Saturn 128K, Extended 80 Column and RamWorks III.
- **Disks:** Disk II (DSK, DO, PO, NIB, WOZ, 2MG, also inside gzip and zip) and hard disk (ProDOS and SmartPort).
- **AppleWin's cards:** Mockingboard, Phasor, SAM, Super Serial Card, printer, mouse, Z80 SoftCard, clocks, Uthernet I and II, VidHD, 4Play, SNES MAX and others.
- **Cards with their own processor, which AppleWin does not have:** [PCPI Appli-Card](docs/cartas/appli-card.md) (Z80, CP/M), [The Mill](docs/cartas/the-mill.md) (6809, OS-9) and [ALF AD8088](docs/cartas/ad8088.md) (8088, CP/M-86 and MS-DOS); these guides are in Portuguese. The MS-DOS disk comes with the program.
- **Virtual printers:** Epson LX-310 and JX-80 (colour), with live preview, print archive and PDF ([guide](docs/printer/README.md), in Portuguese).
- **Tools:** full debugger, debugging from VS Code, screenshots and save-states in AppleWin's format.
- **Interface** in Portuguese and English, with light and dark themes.

## What was tested, and what was not

| System | Status on 29 December 2026 |
|---|---|
| Linux x86_64 | full test suite and use of the window |
| Windows 11 | full test suite and use of the window, in a virtual machine; no physical PC yet (sound, controllers and graphics card) |
| macOS | not tested |

"The same as AppleWin" is measured here, not assumed: the emulator is compared with AppleWin running (a Linux fork whose core is 22 commits behind the code reference). Of the 779 cases in that comparison, 774 pass and 5 are known and accepted sound limitations. Of the 1,115 AppleWin issues examined, 489 are verified, 147 of them by direct comparison with it. The [independent review](docs/conformance/parecer-independente.md) in October scored the project 77 out of 100 and called it a **technical alpha**.

The details, with the evidence, are in [docs/conformance](docs/conformance/README.md) (in Portuguese). The differences from AppleWin are in [chapter 12 of the manual](docs/manual/en/12-differences-from-applewin.md), and what is left to do is in [docs/pendencias.md](docs/pendencias.md) (in Portuguese).

## Where to start reading the code

The core knows nothing about windows, sound, files or the computer's clock: given the same input, the result is always the same ([ADR 0001](docs/adr/0001-nucleo-headless-deterministico.md), in Portuguese). Everything that talks to the computer comes in through traits, from the outer crates. A path for a first reading:

1. [`apple2-cpu`](crates/apple2-cpu/src/lib.rs): the 6502, cycle by cycle.
2. [`machine.rs`](crates/apple2-core/src/machine.rs), in `apple2-core`: the machine. Start with `step` and `run_frame`.
3. [`card.rs`](crates/apple2-core/src/card.rs): the `Card` trait, which every card implements.
4. [`apple2-cardkit`](crates/apple2-cardkit/src/lib.rs): the registry of cards. The [guide](docs/arquitetura-cartas.md) (in Portuguese) shows how to create one.
5. [`emu.rs`](crates/apple2-rust/src/emu.rs) and [`app.rs`](crates/apple2-rust/src/app.rs), in `apple2-rust`: the emulation thread and the window.

| Crate | What it does |
|---|---|
| `apple2-cpu`, `apple2-cpu6809`, `apple2-cpu8088` | processors: 6502 and 65C02, 6809 and 8088 |
| `apple2-core` | the machine: memory, slots, video (state), keyboard, speaker |
| `apple2-roms` | embedded ROMs |
| `apple2-video` | draws the picture: NTSC, PAL, RGB and monochrome |
| `apple2-storage` | disk images, Disk II and hard disk |
| `apple2-audio` | speaker, Mockingboard, Phasor, speech |
| `apple2-cardkit` | description and single registry of the cards |
| `apple2-cards` | cards that do not talk to the computer: mouse, Z80, clocks and others |
| `apple2-hostio` | cards that talk to the computer: serial, printer, network |
| `apple2-printer` | virtual printers, PDF and print archive |
| `apple2-config` | configuration and command line |
| `apple2-savestate` | save-states, in AppleWin's YAML format |
| `apple2-debugger`, `apple2-dap`, `apple2-rewind` | debugger, VS Code connection and time travel |
| `apple2-lab` | Assembly lab ([chapter 14](docs/manual/en/14-lab.md)) |
| `apple2-conformance`, `apple2-bench` | comparison with AppleWin and performance measurement |
| `apple2-rust` | the program: window, bar, sound, controllers and screens (`winit`, `wgpu`, `egui`, `cpal`, `gilrs`) |
| `apple2-rust-web` | prototype for the browser |

The project's terms are in the [glossary](GLOSSARY.md) and the architecture decisions in [docs/adr](docs/adr), both in Portuguese.

## Develop

```sh
cargo run --release                                    # opens the emulator
cargo test --workspace --release
cargo clippy --workspace --all-targets -- -D warnings
```

See [CONTRIBUTING.md](CONTRIBUTING.md) (in Portuguese), which also explains how to port a feature from AppleWin and how a version is published. The packages are described in [packaging/README.md](packaging/README.md); they are **not signed**.

### Optional dependencies

ROMs, symbols and the manual are inside the executable. The rest depends on the system:

| Feature | Status | What it needs |
|---|---|---|
| Sound | included | ALSA, WASAPI or CoreAudio; without a device the program runs silent |
| Controllers | included | `libudev` on Linux; nothing on Windows; not tested on macOS |
| Real serial port (Super Serial Card) | included | on Linux, your user in the `dialout` or `uucp` group |
| Uthernet II with TCP and UDP | included | nothing |
| Raw Ethernet for the Uthernet I | **off**: build with `--features pcap` | libpcap (Linux and macOS) or Npcap and its SDK (Windows), and permission to capture |

Repositories: [GitHub](https://github.com/ChicoFigueiredo/AppleII-Rust) · [GitLab](https://gitlab.com/chico-figueiredo/opensourcechico/AppleII-Rust)

## License and credits

**GPL-2.0-or-later**, like AppleWin, from which this work is derived (see [LICENSE](LICENSE)). The MS-DOS disk uses material under the MIT license, described in [assets/msdos/LICENSES.md](assets/msdos/LICENSES.md).

AppleII-Rust owes everything to the work of the AppleWin team: Tom Charlesworth, Michael Pohoreski, Nick Westgate, Linards Ticmanis, Glenn Jones, Stannev, Ken Wessen, Sheldon Simms, Oliver Schmidt and all the contributors listed in the [credits](docs/manual/en/13-credits-and-license.md). Thanks also to the VICE and FUSE teams, whose modules AppleWin uses, and to Klaus Dormann for the CPU test suite.

**Trademarks.** Apple, Apple II and Apple //e are trademarks of Apple Inc. Pravets, TK3000 and Base64A belong to their respective owners. This project is not affiliated with any of them.
