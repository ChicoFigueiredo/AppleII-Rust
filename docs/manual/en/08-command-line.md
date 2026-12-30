# Command line

```
apple2-rust [options] [file...]
```

The command line follows AppleWin's (`ProcessCmdLine`), with the single-dash spellings. Options override the saved settings for that run only. Cards inserted with `-sN` take effect before the options of each card, so `-s6 diskii -s6d1 x.dsk` works in any order.

What the command line says about the hardware (cards and their options, disks, hard disks, Model, 50 or 60 Hz, ROMs, AUX card) applies to that run only: it is not saved to `settings.toml` or to the saved machine. What you change on screen during the run is still saved. Options that are not hardware (video, sound, window, controls) are outside this rule: if the program saves the settings during the run, the value given may be kept.

Arguments that do not start with `-` are treated as files to open: a file ending in `.star`, `.aws` or `.yaml` (such as `.aws.yaml`) is loaded as a save-state, any other is inserted in drive 1 (and the machine restarts).

On Windows, the program folder has two executables. `apple2-rust.exe` is the one for double-clicking: it opens only the window, without a console. `apple2-rust.com` is the same program for the terminal. When you type `apple2-rust` (without extension) in `cmd` or PowerShell, Windows picks the `.com`: the terminal waits for the program to end, and the output of `--help`, `--version` and `--dump-text` can go to a file (`> output.txt`) or to another program (`| more`). Calling `apple2-rust.exe` directly in the terminal, the help appears on the console but cannot be redirected.

An unknown argument is kept in the list of "unsupported commands" and does not stop the program; an option that requires a value without one makes the program end with the message `option X requires a value`.

## Model and machine

| Option | Effect |
|---|---|
| `-model apple2\|apple2p\|apple2jp\|apple2e\|apple2ee` | Chooses the Model. Clones are chosen in the configuration |
| `-50hz`, `-60hz` | 50 Hz PAL or 60 Hz NTSC video |
| `-clock-multiplier N` | Speed multiplier (decimal) |
| `-memclear N` | Memory pattern at power-on, 0 to 7 |
| `-rom file` | Own system ROM: a file of exactly 16K (at $C000-$FFFF) or 12K (at $D000-$FFFF) |
| `-f8rom file` | Own ROM of exactly 2K at $F800-$FFFF |
| `-videorom file` | Own video ROM of exactly 2K, 4K, 8K or 16K |
| `-bootsector file` | Custom boot sector |
| `-no-nsc` | Removes the No-Slot Clock |
| `-alt-cpu-emu` | Alternative CPU (testing) |

The `-rom`, `-f8rom` and `-videorom` options are checked before the window opens, with the same rules and messages as AppleWin:

- `-f8rom` with a missing file or one that is not exactly 2K: `Failed to load custom F8 rom (not found or not exactly 2KiB)`.
- `-rom` with a missing file or one that is not exactly 12K or 16K: `Failed to load custom rom (not found or not exactly 12KiB or 16KiB)`.
- `-rom` and `-f8rom` together: `Unsupported -rom and -f8rom being used at the same time`.

In these three cases the program prints the message and ends with code 1, without opening the window. With a `-videorom` that does not exist or has a size other than 2K, 4K, 8K and 16K, AppleWin only warns (`Failed to load video rom (not found or not exactly 2/4/8/16KiB)`) and goes on with the built-in video ROM; here too. The ROM files of `settings.toml` (`[machine]` and `[roms]`) have a more lenient rule: if they cannot be used, the machine starts with the built-in ROM and shows a warning. See "Using your own ROMs", in the configuration chapter.

## Slots and cards

| Option | Effect |
|---|---|
| `-s0 empty\|lc\|languagecard\|saturn\|saturn128\|saturn64` | Card in slot 0 |
| `-sN card` | Card in slot N (1 to 7), see below |
| `-sN-opt key=value` | Option of a card that is a card module (see below) |
| `-aux empty\|std80\|ext80\|rw3` | Card in the //e AUX slot |
| `-r N` | RamWorks III with N 64K banks (1 to 256) |
| `-s7-empty-on-exit` | Empties slot 7 on exit |
| `-harddisknumblocks N` | Number of blocks of new hard disks |
| `-hdc-firmware-v1`, `-hdc-firmware-v2` | HDC firmware version |
| `-no-disk2-stepper-defer` | Does not defer the Disk II arm step |
| `-ssc-tcp-port N` | SSC TCP port (default 1977) |
| `-dcd`, `-modem` | The SSC uses the real DCD of the serial port |
| `-use-real-printer` | Allows printing on a real printer |
| `-no-mb` | Disables the Mockingboard family |
| `-speech` | Enables speech |
| `-mb-audit` | Exposes the extra Mockingboard card types |

Card names accepted by `-sN`:

| Name | Card |
|---|---|
| `empty` | Empty slot |
| `diskii`, `diskii13` | Disk II (16 or 13 sector firmware) |
| `hdc`, `hdc-sp`, `hdc-bm2`, `hdc-bm4` | HDC (auto, SmartPort, block mode with 2 or 4 units) |
| `saturn`, `saturn128` | Saturn 128K |
| `megaaudio`, `sdmusic` | MegaAudio, SD Music |
| `breakpointcard` | Breakpoint card |
| `z80`, `softcard` | Z80 SoftCard, for CP/M (only one) |
| `applicard` | PCPI Appli-Card (only one) |
| `themill` | The Mill, 6809 (only one) |
| `ad8088` | ALF AD8088, 8088 (only one) |
| `parallel` | Parallel printer (only one) |
| `ssc` | Super Serial Card (only one) |
| `vidhd` | VidHD (only one) |
| `sc01`, `no-sc01` | Adds or removes the Votrax SC-01 of the sound card |
| `ay-socket0=chip` to `ay-socket3=chip` | AY chip in the socket: `empty`, `ay8910`, `ay8912`, `ay8913`, `ym2149` |
| `socket0=chip`, `socket1=chip` | Speech chip: `empty`, `ssi263p`, `ssi263ap` |
| `6522a-bad`, `6522b-bad` | Faulty 6522 |

The cards with no name in `-sN` (mouse, SAM, Uthernet, 4Play, SNES MAX, Mockingboard, Phasor) are chosen in the configuration; unknown names become a warning, not an error.

If the slot already has the same card, `-sN` keeps its saved options. Another card comes in with the default options.

Options of the cards with their own processor, with `-sN-opt`:

| Card | Option | Values |
|---|---|---|
| `applicard` | `rom-boot` | 2 KB ROM file |
| `themill` | `mapping` | `original` (default), `os9` |
| `themill` | `rom-socket` | 2 KB or 4 KB PROM (the socket comes empty) |
| `ad8088` | `ram` | `plus` (default), `2k`, `8k`, `ad128k`, `ad512k` |
| `ad8088` | `rom-prom` | 2 KB or 4 KB PROM |

See "Cards by slot".

## Disks

| Option | Effect |
|---|---|
| `-d1 file`, `-d2 file` | Image in drives 1 and 2 of slot 6 |
| `-sNd1 file`, `-sNd2 file` | Image in a drive of slot N |
| `-d1-disconnected`, `-d2-disconnected` | Disconnects the drive |
| `-h1 file`, `-h2 file` | Hard disk image (slot 7) |
| `-sNh1 file` to `-sNh8 file` | Hard disk in slot N, units 1 to 8 |

## Video and window

| Option | Effect |
|---|---|
| `-f`, `-full-screen` | Full screen |
| `-no-full-screen` | Window |
| `-fs-width=N`, `-fs-height=N`, `-fs-height=best` | Full screen resolution (imply `-f`) |
| `-video-mode=idealized\|rgb-videocard\|composite-monitor` | Monitor type |
| `-video-style=vertical-blend\|no-vertical-blend` | Vertical blending |
| `-rgb-card-type apple\|sl7\|eve\|feline` | RGB card |
| `-rgb-card-foreground N`, `-rgb-card-background N` | Text colours of the RGB card (0 to 15) |
| `-rgb-card-invert-bit7` | Inverts bit 7 of double hi-res |
| `-mac-lc-card-dlgr` | Double lo-res of the Mac LC card |
| `-alt-enter=toggle-full-screen\|open-apple-enter` | What Alt+Enter does |
| `-multimon` | Multiple monitors |
| `-printscreen` | Shows the file name when capturing the screen |
| `-no-printscreen-key`, `-no-printscreen-dlg` | Does not capture the Print Screen key; no dialog |

## Input and sound

| Option | Effect |
|---|---|
| `-no-di` | Disables DirectInput (Windows) |
| `-no-hook-system-key`, `-hook-alt-tab`, `-hook-altgr-control`, `-no-hook-alt` | System keys and Alt (relevant on Windows only) |
| `-altgr-sends-wmchar` | With AltGr held, types the base key in combinations the layout does not define, such as AltGr+A on the US layout (default: discard, like AppleWin); characters the layout defines always arrive |
| `-capslock=off` | Starts with the Apple's Caps Lock off |
| `-left-alt-control-buttons`, `-right-alt-control-buttons` | Alt as buttons |
| `-swap-buttons` | Swaps buttons 0 and 1 |
| `-no-joystick1`, `-no-joystick2` | Ignores system controller 1 or 2 |
| `-snes-max-alt-joy1`, `-snes-max-alt-joy2` | Alternative SNES MAX mapping |
| `-snes-max-user-joy1 file`, `-snes-max-user-joy2 file` | User mapping |
| `-m` | Turns off the sound |
| `-spkr-inc N`, `-spkr-max N` | Speaker filter |
| `-wav-speaker file`, `-wav-mockingboard file` | Records the sound to WAV |

## State, settings and debugging

| Option | Effect |
|---|---|
| `-load-state file` | Loads a save-state on startup |
| `-load-state-ignore-hdc-fw` | When loading, ignores the HDC firmware (testing) |
| `-power-on` | Accepted for compatibility; the program already powers on the machine when it opens |
| `-current-dir dir` | Starting directory |
| `-conf file` | Another configuration: a TOML of this program (used and saved to instead of the default one) or an AppleWin `.ini`/`.reg` (imported for that run only) |
| `-noreg` | Does not register file types (Windows; no effect here) |
| `-l`, `-log` | Writes a log file |
| `-debugger-auto-run file` | Runs a debugger script when you enter it |
| `-screenshot-and-exit file` | With `-load-state`: saves the screen and exits (testing) |
| `--help`, `-help`, `-?`, `-h` | Print the help and exit |
| `--version`, `-version`, `-V` | Print the version and exit |

## The program's own options

These options exist only in AppleII-Rust, not in AppleWin. They are for testing and automation.

| Option | Effect |
|---|---|
| `--no-audio` | Does not open an audio device |
| `--headless-frames N` | Runs N frames without a window and exits |
| `--dump-screen file` | In windowless mode, saves the screen as PNG |
| `--dump-text` | In windowless mode, prints the text screen (40 or 80 columns) |
| `--type "text"` | Types the text into the Apple (`\r` or `\n` become Return) |
| `--type-at-frame N` | Frame at which `--type` starts (default 180) |
| `--dump-window file` | With a window: saves the PNG after some frames and exits |
| `--window-frames N` | Frames that `--dump-window` waits (default 120) |

In windowless mode (`--headless-frames`) the user's settings are ignored, unless you pass `-conf`: the result is reproducible, good for continuous integration.

## Examples

```
# Boot a DOS 3.3 disk in drive 1, powering on right away
apple2-rust -d1 dos33.dsk -power-on

# ][+ with Language Card and Mockingboard in slot 4 (configured), PAL video
apple2-rust -model apple2p -s0 lc -50hz

# CP/M: Z80 SoftCard in slot 4
apple2-rust -model apple2p -s4 z80 -d1 cpm.dsk -power-on

# Appli-Card in slot 5, with CP/M in drive 1
apple2-rust -s5 applicard -d1 STARCPM.DSK

# OS-9 on The Mill, on the ][+
apple2-rust -model apple2p -s2 themill -s2-opt mapping=os9 -d1 os9.po

# AD8088 with a hard disk you built (MS-DOS)
apple2-rust -model apple2ee -s5 ad8088 -h1 msdos.hdv

# ProDOS hard disk in slot 7 with SmartPort
apple2-rust -s7 hdc-sp -s7h1 mine.hdv

# Save a headless capture of the boot screen
apple2-rust --headless-frames 300 --dump-screen boot.png
```
