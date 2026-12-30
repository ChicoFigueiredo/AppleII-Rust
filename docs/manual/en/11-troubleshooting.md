# Troubleshooting

This page lists known problems and how to work around them. Part of it comes from the AppleWin problems page and applies here too.

## How to go back to the default settings

Delete the `settings.toml` file (see "Configuration" for its location on each system). On the next run the program uses the AppleWin defaults.

## The program does not start

- **Linux:** check the system libraries for audio, input and window (`libasound2`, `libudev`, `libxkbcommon`, `libwayland`). See the README.
- **No audio:** if no sound device can be opened, the program goes on without sound and prints `audio disabled: ...` in the terminal. Check the sound server (PulseAudio, PipeWire, ALSA) or use `--no-audio`.
- **Windows:** an antivirus may block the executable. Allow the program in the antivirus.
- **Black window or video error:** the program uses `wgpu` (Vulkan, Metal or DirectX 12). Update the graphics card driver.

## Nothing shows up, only the drive motor spinning

There is no disk in drive 1 or it was not read. Insert an image (F3) and restart (F2), or type Ctrl+F2 to drop into BASIC.

## The `.po` disk does not boot and falls into the monitor

Some `.po` images actually have their sectors in DOS order. Rename the file to `.do` or `.dsk`. You can also use a utility such as CiderPress to convert it to a real `.po`.

## Keyboards that are not American or British

Some keys depend on AltGr (right Alt), for example `@` on a French Canadian keyboard (AltGr+2) or `[` on an Italian keyboard (AltGr+è). Right Alt is also Solid Apple (joystick button 1). Some programs use the button or Ctrl+@ (Lode Runner uses Ctrl+@ to give lives), and AppleLogo // and AppleWorks 5.1 have problems with Italian keyboards.

As in AppleWin, the character that the layout defines for AltGr + key (`@`, `[`, `/` on ABNT2...) is typed normally, with no option. Only the combinations with no character in the layout (AltGr+A on the American layout) are discarded by default. To make them type the base key, use `-altgr-sends-wmchar` (or check "AltGr sends characters" in the configuration).

If the double use of AltGr stops you from typing a character, the way out is the `-no-hook-alt` option with Joystick 1 set to "Keyboard (numpad)", using `0` and `.` as Open Apple and Solid Apple.

## No speaker sound

Check the master volume (configuration) and whether `-m` or `disable_sound` are on. At maximum speed the sound is muted on purpose.

## Compatibility on the RGB card and in "Color (RGB Card/Monitor)"

- Dragon Wars: bit 7 of double hi-res must be inverted; use `-rgb-card-invert-bit7`.
- Renegade: changes to 160x192 on the title screen and then to black and white after the game.
- Apple AppleColor card or Video-7 RGB-SL7: there is corruption in titles or demos that switch by accident to the foreground and background hi-res mode (for example the DIGIDREAM demo by French Touch).

## I cannot change to the 2x window

If the screen is not large enough, the 2x size (1120x768 plus the bar) does not fit. Use the 1x scale or full screen (F6).

## The window looks blurry on 2K or 4K monitors or with screen scaling

Use integer scaling (the "Integer scaling" option in the configuration) or choose a window scale that is a whole number. On systems with fractional scaling (for example 150%), the system resizes the whole window.

## The mouse does not leave the window

When the Mouse card is plugged in, a click on the screen captures the pointer. Press **Ctrl+click** (or Shift+click) to release it. With "Restrict mouse to Apple window" off, it also leaves when pushed past the edge, if the Apple program turned the mouse on (see "Joystick and mouse").

## Uthernet does not work

- Uthernet I needs libpcap (Linux and macOS) or Npcap (Windows) and a version of the program built with the `pcap` feature.
- Uthernet II with TCP and UDP sockets works without libpcap.
- Turn off or configure the firewall (AppleWin mentions ZoneAlarm).
- Wi-Fi interfaces with WinPcap do not work; use a virtual machine with a bridged or NAT network.

## The SSC in TCP mode exposes a port

The SSC in TCP mode listens on all interfaces, on port 1977, as in AppleWin. Block the port in the firewall if you do not want other computers to connect.

## Breakpoint zero (Ctrl+Shift+0) does not work

On Windows, this combination may be reserved by the system keyboard switcher. In the Windows keyboard settings, set "Switch keyboard layout" to "Not assigned". In this version the debugger only has a console, so the problem only matters if the shortcut is ever implemented.

## How to report a problem

Open an issue on the project's GitHub or GitLab (see the README). Include the operating system, the output of the debugger's `VERSION` command, the command line you used and, if possible, a save state that reproduces the problem.
