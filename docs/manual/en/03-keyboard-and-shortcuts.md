# Keyboard and shortcuts

## Powering on and resetting

On a real Apple II you power on the computer with a disk in the drive. Without a disk, the drive motor spins forever. To get into Applesoft BASIC and stop the drive, press Ctrl+Reset. In the emulator:

- **F2**: powers on (power cycle) or restarts.
- **Ctrl+F2** or **Ctrl+Pause**: Ctrl+Reset.

## Special Apple keys

| Apple key | PC key |
|---|---|
| Reset | Ctrl+F2 or Ctrl+Pause (Ctrl+Break) |
| Open Apple (joystick button 0) | Left Alt |
| Solid Apple / Closed Apple (button 1) | Right Alt (AltGr) |
| Numeric keypad (enhanced //e) | PC numeric keypad |
| Caps Lock | Caps Lock |

The numeric keypad only reaches the Apple if joystick emulation is not using the keyboard (see "Joystick and mouse").

**Caps Lock.** At startup the Apple's Caps Lock is on (off with `-capslock=off`), whatever the state of the PC. The program assumes the PC's Caps Lock is off at startup: the first press leaves the Apple's on and the second turns it off, as in AppleWin. The status line shows an icon with the text "Caps", highlighted when on and dimmed when off (it does not exist on the ][ and ][+). Lowercase letters exist only on //e, //e Enhanced and //e clone models, not on the ][ or ][+.

## Emulator shortcuts

| Shortcut | Action |
|---|---|
| F1 | Opens this manual |
| F2 | Powers on or restarts (power cycle) |
| Ctrl+F2 | Ctrl+Reset |
| F3 / F4 | Chooses the drive 1 / 2 image |
| Ctrl+F3 / Ctrl+F4 | Drive 1 / 2 menu (insert or eject) |
| F5 | Swaps the disks in drives 1 and 2 |
| F6 | Switches between window and full screen |
| Alt+Enter | Switches between window and full screen (with `-alt-enter=open-apple-enter`, or with "Alt+Enter toggles full-screen" turned off, it becomes Open Apple + Return on the Apple) |
| Ctrl+F6 | Switches between 1x and 2x window |
| F7 | Enters and leaves the debugger |
| Ctrl+F11 | In the debugger: executes one instruction (step) |
| F8 | Opens and closes the configuration window |
| F9 | Next video mode |
| Shift+F9 | Previous video mode |
| Ctrl+Shift+F9 | Turns the 50% scan lines on and off |
| F10 | //e and //e Enhanced: the European video ROM "rocker" switch. Pravets 8A: Caps Lock |
| F11 | Saves the state (save state); suggests a `.star` file with date and time |
| F12 | Loads the state (`.star` or `.aws.yaml`) |
| Pause | Pauses and resumes emulation |
| Scroll Lock | Full speed (see below). On the TK3000 //e it is also the Mode key |
| Ctrl+0 | Switches between the configured speed and full speed |
| Ctrl+1 | 1 MHz speed |
| Ctrl+3 | Full speed |
| Print Screen | Saves the screen to a 560x384 PNG file |
| Shift+Print Screen | Saves the 280x192 image |
| Ctrl+Print Screen | Copies the screen text (40 or 80 columns, including auxiliary memory, and page 2) to the clipboard |
| Shift+Insert or Ctrl+Shift+V | Pastes the clipboard text (Ctrl+V alone sends ^V to the Apple) |

In the debugger, Ctrl+0, Ctrl+1 and Ctrl+3 do not change the speed (Ctrl+number are bookmarks). The F1 to F8 shortcuts are the same as the bar buttons; F11 and F12 are the **Save state** and **Load state** buttons. Keys held down with the system's auto-repeat do not fire the shortcut again.

### F9 mode

F9 cycles through the video types: Monochrome (Custom), Color (Composite Idealized), Color (RGB Card/Monitor), Color (Composite Monitor), Color TV, B&W TV, Monochrome (Amber), Monochrome (Green) and Monochrome (White). This lets you change the monitor without opening the configuration.

### Full speed

Scroll Lock keeps full speed while held down, or turns it on and off if the "Scroll Lock acts as toggle for full-speed CPU" option is checked (no speed limit). In this mode sound is muted and video is updated only once per real-clock frame; effects that change the video mode in the middle of a frame ("split screen" demos) do not show correctly. With the "Enhanced floppy disk access speed (all drives)" option checked (the default), emulation also speeds up by itself while the Disk II motor is on.

### Pasting text

Shift+Insert or Ctrl+Shift+V send the clipboard text to the Apple keyboard, one character at a time (the paste queue). Line breaks become Return. Characters above Latin-1 are dropped.

In CP/M on the Z80 SoftCard, after the Z80 has run, each pasted key is delivered only when the program waits for one again, because CP/M and its programs discard what arrives while they are busy. Pasting goes at the program's pace: in WordStar, about 0.2 seconds per key at 1 MHz (full speed shortens the wait). A program that never stops to wait receives one key every 5 emulated seconds. Ctrl-Reset returns to the normal pace.

### Screenshots

Print Screen writes the 560x384 image to the current folder. The name is that of the last floppy disk image inserted, followed by a nine-digit number (`my-disk_000000000.png`, `my-disk_000000001.png` and so on; the first free name). With no floppy, the name is `AppleWin_ScreenShot_000000000.png`. Inserting or ejecting a floppy restarts the count. The message appears on the status line.

## System keys (Windows)

AppleWin intercepts Alt+Tab, Alt+Esc, Alt+Space and Ctrl+Esc on Windows. This program does not: the operating system keeps handling these combinations. The command-line options `-hook-alt-tab`, `-no-hook-system-key` and the like are accepted but have no effect.

## Non-US keyboards

Like AppleWin, this port delivers the character that your layout defines for AltGr + key (`@` on German, `/` on ABNT2, `[` on Italian), with no option needed. Only a combination that the layout does not define (AltGr+A on the US layout) is discarded; to make it type the base key, turn on `-altgr-sends-wmchar` (or "AltGr sends characters" on the Input page of the configuration). Characters above `$7F` (`€`, `°`, `ã`) follow the model's rule: a non-clone //e discards them. Because Right Alt is also Solid Apple, the Apple program may see the combination as a pressed button. See "Troubleshooting".
