# Configuration, video, sound and speed

The configuration window opens with **F8** (Config button). It has the Configuration, Input, Sound, Slots and Advanced pages in the list on the left (**Ctrl+Tab** goes to the next one), and the **OK**, **Cancel** and **Apply** buttons, as in AppleWin. Changes that do not touch the hardware (video, joystick, speed, volume, file names) take effect at once. Changing the Model, CPU, 50/60 Hz, cards, ROMs, Freeze's F8 ROM or No-Slot clock opens the question "The emulator needs to restart", which lists what changed, and restarts the machine (power-cycle) if you confirm. The Slots page marks with **CHANGED** the cards that were swapped and not yet applied, and the **Options...** buttons open the options of each card (SSC serial or TCP, printer, Disk II, hard disks, Mockingboard/Phasor, Uthernet, mouse, Saturn, RamWorks). In the SSC TCP mode the window warns that the port listens on all interfaces (port 1977 by default). The settings are kept in a TOML file in the system's configuration directory:

| System | Location |
|---|---|
| Linux | `~/.config/apple2-rust/settings.toml` |
| macOS | `~/Library/Application Support/org.AppleII-Rust.apple2-rust/settings.toml` |
| Windows | `%APPDATA%\AppleII-Rust\apple2-rust\config\settings.toml` |

**Migration from the old directory.** Up to version `0.2.0-rc.1` the directory was called `applewin-rs` (same path, with a different last name). On the first run, if the new directory has no `settings.toml` and the old one does, the program copies `settings.toml` and `recent_disks.txt` to the new one and shows a notice on the status line. The old directory is never deleted or changed, and, if both exist, the new one wins. With `-conf file` the migration does not run.

Unknown keys are ignored and missing keys take the AppleWin default values. The file can be edited by hand. Command line options override the file. The hardware ones apply to that run only; the others may be kept if the program saves the settings (see "Command line").

The `apple2-config` module can also import an existing AppleWin configuration, either a `.reg` file exported from the Windows Registry or the INI file of the Linux port (`-conf`). See "Differences from AppleWin" for what the interface offers today.

The sections below follow the pages of the AppleWin configuration (Configuration, Input, Sound, Disk, Advanced and Slots) and say which settings keys and command line options each one matches. The window covers almost all of these options; the rest are set in the TOML file and on the command line.

## Saved machines (Machines)

The first button on the bar, **Machines**, keeps several Apple II setups, each with a name. A **saved machine** has the Model, the memory, the cards with their options and ROMs, and the disks. Video, sound, joystick, keyboard, debugger and interface are common to all of them.

On the first run, the settings you already had become **My Apple II** and it is the machine in use. Six ready-made ones come with it:

| Machine | Setup | What to insert |
|---|---|---|
| Standard Apple //e | standard //e Enhanced | nothing |
| Apple //e with RamWorks III (1 MB) | 1 MB RamWorks III in the auxiliary slot | nothing |
| CP/M on the SoftCard | SoftCard in slot 4 and RamWorks | SoftCard CP/M disk in drive 1 |
| CP/M on the Appli-Card | Appli-Card in slot 5 and RamWorks | Appli-Card CP/M disk in drive 1 |
| AD8088: CP/M-86 and MS-DOS | AD8088 in slot 5 and hard disk in slot 7 | hard disk image with CP/M-86 or MS-DOS (an [MS-DOS base disk](05-disk-images.md#ms-dos-base-disk) comes with the program) |
| The Mill (6809) | ][+, The Mill in slot 2 | OS-9 disk in drive 1 (for the demonstration one, change the card's memory map to Original) |

Third-party disks do not come with the program. A machine with no disk opens anyway. On the machine with the AD8088 and hard disk 1 empty, the screen offers **Insert the MS-DOS disk**.

In the window, the list is on the left, with the light on at the machine in use. **New** creates a standard //e, **Duplicate** copies the selected one, **Rename** changes the name and **Delete** removes it (the machine in use cannot be deleted; disk images are never deleted). **Restore built-in machines** recreates the ready-made ones you deleted.

On the right is the selected machine, shown in two ways, switched with the **Motherboard** and **List** tabs:

- **Motherboard** shows a drawing of the Model's motherboard, seen from above, with the keyboard at the bottom: the ][ and ][ Plus one has slots 0 to 7; the //e one has slots 1 to 7 and the auxiliary slot (**AUX**). An empty slot shows the connector; a used slot shows the card plugged in. Click the slot, the card or the slot number to choose it: next to the board appear the name, a larger drawing of the card, what it does, **Remove**, the disks and the cards that can go there. Clicking one of them puts the card in (or swaps the one that was there). The ones that do not fit that slot are under **Do not fit here**, with the reason. Each machine opens with its main card selected (the one with its own processor, or the RamWorks). With the keyboard, Tab reaches the slot numbers and Enter selects.
- **List** shows the Model, the auxiliary memory and the eight slots as rows. Choose the slot and use **Add** in the list below; a card that cannot go there appears disabled, with the reason. **Remove** takes it out. Everything here works with the keyboard alone.

Both change the same machine. In a small window, or with the interface at 200% on a 1280x720 screen, only the list appears. Each disk drive has **Choose...** and the eject button; a file that disappeared is reported there. The options of each card stay in the Configuration (F8), which always changes the machine in use.

**Use this machine** restarts the Apple II with the selected machine. The window asks first, and **Save state first...** lets you save the state. **Save** writes the changes without switching machines. **Cancel** discards the changes not yet saved (creating, renaming, duplicating and deleting take effect at once).

On startup, the program goes back to the last machine, with the same disks. Command line options apply to that run only and do not go into the saved machine. The files are in the `machines/` folder, next to `settings.toml`, one TOML per machine (with `-conf file.toml`, next to that file). The `settings.toml` records which machine is in use, in the `current_machine` key. A damaged file appears in the list with the error and is neither deleted nor rewritten.

## General settings (Configuration)

**Model.** The emulated Model:

- Apple ][: 48K without autostart, Integer BASIC, no lowercase or 80 columns, 6502 CPU.
- Apple ][+: 64K with autostart, Applesoft.
- Apple ][ J-Plus: Japanese version of the ][+.
- Apple //e (original): 128K, lowercase and 80 columns, 6502.
- Apple //e (Enhanced): 128K, 65C02.
- Clones: Pravets 82, Pravets 8M, Pravets 8A, Base64A and TK3000 //e. On the Pravets 8A, F10 works as Caps Lock (and the PC's Caps Lock switches between Cyrillic and Latin); on the TK3000 Scroll Lock is the "mode" key (accents); on the Base64A the Delete key is "F2" (press and release F2 and then a key to type a BASIC keyword).

On the ][ and ][+ the Shift key modification is on by default (only with joystick 2 disabled).

**Confirm reboot.** Shows a question when you press F2 (`confirm_reboot` option).

**Master volume.** Volume of the speaker and the sound cards (0 is the loudest, 59 is mute, the same scale as AppleWin). The window shows the control so that dragging to the right turns the volume up.

**Video standard (60 Hz / 50 Hz).** 60 Hz NTSC (default) or 50 Hz PAL (`-50hz`, `-60hz`).

**Speed.** **Use authentic machine speed** or **Select custom speed (in MHz)**, with a control from 5 to 40 in tenths: 10 is 1.0x (the authentic speed), lower values slow down, higher values speed up, and 40 is "Fastest" (no limit). The `-clock-multiplier N` option sets an exact multiplier (for example 4 for 4.08 MHz).

**Window.** Window scale (1 to 4) and integer scaling.

**Disable sound.** Turns off all audio (`-m`).

**Theme** (Interface section) chooses the program's colours: `Dark` (default), `Light` or `Follow system`. The change shows at once and is saved with **OK** or **Apply**, in the `theme` key of `[ui]`. The Apple screen does not change.

**Language** (same section) chooses the program's language: `Follow the system` (default), `Português` or `English`. The change shows at once, without restarting the Apple II, and is saved with **OK** or **Apply**, in the `language` key of `[misc]`. **Cancel** goes back to the previous language. Following the system, a Portuguese system shows the program in Portuguese; any other, in English. Messages already on the screen stay in the language they appeared in. Help (F1) follows the language: the manual exists in Portuguese and in English.

These are not translated: card and model names, command line options, settings keys and logs.

## Video

The type of emulated monitor (F9 also cycles through them):

| Mode | What it simulates |
|---|---|
| Monochrome (Custom) | Monochrome monitor in the chosen colour |
| Color (Composite Idealized) | Idealized composite monitor: sharp text, 16 colours without smearing. The only mode with vertical blending |
| Color (RGB Card/Monitor) | Standard RGB card: sharp text, 16 colours, double hi-res in 140x192 pixels |
| Color (Composite Monitor) | NTSC (or PAL) monitor: sharp text with colour artifacts |
| Color TV | NTSC TV: blurred text and graphics with "ringing" (default) |
| B&W TV | Black and white NTSC TV |
| Monochrome (Amber) / (Green) / (White) | Monochrome in the classic colours |

Options:

- **50% scan lines** (Ctrl+Shift+F9): draws only every other line, for a look closer to the monitor.
- **Vertical blending** (`-video-style=vertical-blend`): in Composite Idealized mode, blends the hi-res screen vertically.
- **RGB card**: `-rgb-card-type apple|sl7|eve|feline` chooses the card (Apple Extended 80-Column/AppleColor, Video-7 SL7, Le Chat Mauve Eve or Feline). `-rgb-card-foreground` and `-rgb-card-background` fix the foreground and background colours of text mode (0 to 15). `-rgb-card-invert-bit7` inverts bit 7 of double hi-res (needed for Dragon Wars). `-mac-lc-card-dlgr` turns on the double lo-res of the Mac LC card.
- **Full screen**: `-f` or `-full-screen`, `-no-full-screen`, `-fs-width=N`, `-fs-height=N` or `-fs-height=best`.
- **Show the disk LEDs** and, in full screen, the state of the drives and Caps Lock.
- **Alt+Enter**: `-alt-enter=toggle-full-screen` (default) or `-alt-enter=open-apple-enter`.

See "Troubleshooting" for RGB card compatibility problems.

## Sound

The program emulates the Apple II speaker, the Mockingboard, the Phasor and the SAM. Output uses the `cpal` library (WASAPI, ALSA/PulseAudio/PipeWire and CoreAudio). If no audio device can be opened, the program goes on without sound and writes a warning to the terminal.

- **Speaker volume**: the master volume. `-spkr-inc N` and `-spkr-max N` tune the speaker filter (`speaker_error_inc` and `speaker_error_max`).
- **Sound cards**: chosen on the slots tab. `-no-mb` disables the Mockingboard family. `-m` turns off all sound.
- **Speech**: `-speech` enables speech (the SSI263 plays phonemes at a fixed rate).
- **WAV recording**: `-wav-speaker file` and `-wav-mockingboard file` record the sound of the speaker and of the cards.
- At full speed the audio is muted.

## Input

- **Joystick 0 and 1**: see "Joystick and mouse".
- **Trim X and Y**: adds a value to the centre position (127) of the keyboard joystick.
- **Cursor keys read by the keyboard**: with the arrows used as a joystick, sets whether they also reach the Apple (cursor up is Ctrl+K and down is Ctrl+J). If they do, some games (such as Lode Runner) do not work; if they do not, Applesoft line editing with the arrows does not work.
- **Swap buttons 0/1** (`-swap-buttons`).
- **Auto-fire**: inverts the button state on each read.
- **Auto-centering** of the keyboard joystick.
- **Shift key modification**: PB2 reads the Shift key (only ][ and ][+ with joystick 2 disabled). Dongles that use PB2 take priority.
- **Alt as buttons**: `-left-alt-control-buttons`, `-right-alt-control-buttons` and `-no-hook-alt`.
- **Paste from the clipboard**: Shift+Insert or Ctrl+Shift+V.
- **Scroll Lock** as a full speed toggle or only while held (`scroll_lock_toggle`).
- **Caps Lock**: `-capslock=off` starts with the Apple's Caps Lock off.

## Disks (Disk)

- **Enhanced Speed** (default) or Authentic Speed: with enhanced speed, emulation runs without limit while the Disk II motor is on. Some programs only work at authentic speed.
- Folders for disk and hard disk images (`disk_dir`, `hdv_dir`).
- **CiderPress**: path of the program for the AppleWin drive menu (not used here).
- Options for new ProDOS disks: which files are copied (`BITSY.BOOT`, `BITSY.BYE`, `BASIC.SYSTEM`, `PRODOS`).
- `-no-disk2-stepper-defer`: moves the drive arm at once, instead of deferring it as AppleWin does.
- `-s7-empty-on-exit`: empties slot 7 on exit.

## Advanced

- **Save-state file name** and **save the state on exit**. See "Save states".
- **Clone**: the clone type: Pravets 82, 8M, 8A, TK3000 //e, Base64A. For the Pravets 8A and the TK3000 there is also the keyboard layout (`Auto`, `Latin`, `Cyrillic`).
- **Freeze's F8 ROM** (][ and ][+ only): replaces the 2K ROM at $F800 with a hacker version, without autostart.
- **Alternative ROMs**: `-rom file` (full ROM), `-f8rom file` ($F800 only) and `-videorom file` (video ROM). These ROMs are not yet part of the save-state (as in AppleWin). The section "Using your own ROMs" explains the whole set, including the `[roms]` table of `settings.toml`.
- **Memory pattern at power-on**: `-memclear 0` to `7`.
- **Boot sector**: `-bootsector file`.
- **Game I/O Connector**: the protection dongle (none, SpeedStar, CodeWriter, Robocom 500/1000/1500 or Hayden).
- **No-Slot Clock**: on by default (`-no-nsc` removes it).
- **Benchmark Emulator**: button on the Advanced page, as in AppleWin. It measures for about 7 seconds, on a machine of its own (the running session is not touched), the video frames per second in text and hires, the pure CPU speed with and without video updates and the "realistic" frames per second, and shows the result in a window. The debugger's `BENCHMARK` command still exists.
- **Import AppleWin settings...**: button on the Advanced page. Reads a `.reg` exported from the Windows registry or an AppleWin `.ini` into the form; **OK** or **Apply** apply it (with the restart warning if the hardware changed).
- **Reset everything**: the **Reset all to default** button, on the Configuration page, asks for confirmation and puts the defaults in the form; **OK** or **Apply** apply them. Deleting the `settings.toml` file also goes back to the defaults.

## Using your own ROMs

The program has built-in ROMs and works without any extra file. If you have your own ROM (a different revision, a modified ROM or a clone), you can use it instead of the built-in one. The program does not distribute or download ROMs: you supply the file.

There are three ways, from the strongest to the weakest. When more than one applies to the same ROM, the first wins:

1. The command line: `-rom`, `-f8rom` and `-videorom` (see "Command line").
2. The `custom_rom`, `custom_f8_rom` and `video_rom` keys of the `[machine]` section of `settings.toml`, which are what the Advanced tab and the command line fill in.
3. The optional `[roms]` section of `settings.toml`, with one system ROM per Model.

Example `settings.toml`:

```
[roms]
apple2e_enhanced = "/home/me/roms/my-iie.rom"
apple2_plus = "/home/me/roms/my-iiplus.rom"
f8 = "/home/me/roms/f8.rom"
video = "/home/me/roms/video.rom"
```

If there is no `[roms]` section, everything works as before.

### `[roms]` keys and accepted sizes

| Key | ROM | Size |
|---|---|---|
| `apple2` | Apple ][ system | 12288 bytes (12K) |
| `apple2_plus` | Apple ][+ system | 12288 bytes (12K) |
| `apple2_jplus` | ][ J-Plus system | 12288 bytes (12K) |
| `apple2e` | Apple //e system | 16384 bytes (16K) |
| `apple2e_enhanced` | //e Enhanced system | 16384 bytes (16K) |
| `pravets82` | Pravets 82 system | 12288 bytes (12K) |
| `pravets8m` | Pravets 8M system | 12288 bytes (12K) |
| `pravets8a` | Pravets 8A system | 16384 bytes (16K) |
| `tk3000e` | TK3000 //e system | 16384 bytes (16K) |
| `base64a` | Base64A system | 49152 bytes (48K) |
| `f8` | 2K at $F800 to $FFFF (like `-f8rom`) | 2048 bytes (2K) or more; uses the first 2K |
| `video` | Character generator (like `-videorom`) | 2K, 4K, 8K or 16K |

Only the ROM of the chosen Model is read; the other keys are just kept. A 16K ROM for the //e holds the 4K internal ones at $C000 followed by the 12K from $D000; a 12K one covers only $D000 to $FFFF. The command line `-rom` applies to any Model, as in AppleWin, and beats the `[roms]` table. AppleWin does not let you replace the ROMs of the slot cards (Disk II, SSC, printer, hard disk, mouse), so this program does not either.

### Validation

On startup, the program checks each user ROM. If the file does not exist, is not a regular file, cannot be read or does not have a size the rule accepts, the machine **starts anyway with the built-in ROM**, as AppleWin does ("Failed to read custom rom"). The reason appears as a message in the window and in the log, for example:

```
custom system ROM /home/me/roms/my-iie.rom: 100 bytes, expected at least 12288 (12K); using the embedded ROM
```

The ROM report (see below) marks that ROM as `embedded ... (fallback: reason)`.

The sizes follow AppleWin's loading routines, which are lenient:

- `custom_rom` (in `settings.toml`): a file of exactly 16K counts as 4K from $C000 plus 12K from $D000; any other file supplies the first 12K and fails only if it has less than 12K. A 20K file, for example, is accepted and only the first 12K are used. On the command line the rule is stricter, as in AppleWin: `-rom` requires exactly 12K or 16K, `-f8rom` exactly 2K, and an error ends the program before the window (see "Command line").
- `-f8rom` (and the `f8` key): reads the first 2K; fails if the file has less.
- `-videorom` (and the `video` key): exactly 2K, 4K, 8K or 16K (with 16K the upper half, 8K, is used).
- Model keys of `[roms]`: the exact size in the table above. This is an extension of this program; AppleWin has no such table.

In the configuration window the rule is stricter, because it is validation on entry: a file that would fall back to the built-in ROM appears as a problem and blocks OK/Apply.

### Choosing the file in the configuration window

On the Advanced tab, under "Custom ROMs", each ROM has a text field, the Browse... button to choose the file and the Clear button to go back to the built-in ROM. The "System ROM for this model" line edits the `[roms]` key of the selected Model; "System ROM" edits the general `-rom`. Changing a ROM restarts the machine.

### Finding out which ROMs are in use

On startup the program writes one line per ROM to the log (standard error), with the source (built-in or file), the size and the SHA-256:

```
rom: system ROM: file /home/me/roms/my-iie.rom, 16384 bytes, sha256=...
rom: video ROM: embedded Apple2e_Enhanced_Video.rom, 4096 bytes, sha256=...
```

The same report (system ROM, F8, video and slot card firmware) is available for the conformance manifest. Without any override, the SHA-256 values are those of the built-in ROMs.

## Full speed

See "Keyboard and shortcuts". In short: Scroll Lock toggles full speed; disk access speeds up by itself in Enhanced Speed mode; the debugger's `GG` command runs at full speed. In this mode the sound is muted, the video is updated once per real-time frame and one processor core stays at 100%.
