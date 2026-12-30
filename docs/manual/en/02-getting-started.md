# Getting started

## Starting

Run the `apple2-rust` program (see the README to build or install it). A window opens with the Apple screen (560x384 pixels, scalable), a button bar on the left and a status line at the bottom. The initial machine is an Apple //e Enhanced with a Disk II in slot 6, unless your saved configuration says otherwise.

On Linux, `./instalar.sh`, in the root of the repository, builds and installs the program with an icon in the menu and on the desktop.

To start already powered on and with a disk:

```
apple2-rust -d1 my-disk.dsk -power-on
```

## Quick start

AppleWin runs programs from **disk images**: files that hold the whole contents of a floppy disk.

1. Click the **Drive 1** button on the bar (or press **F3**) and choose an image.
2. Click **Run** (or press **F2**) to power on the machine and boot.

After booting, you use the Apple like the real computer. With no disk in drive 1, the drive motor stays on and the machine waits. To drop into BASIC, simulate Ctrl+Reset with **Ctrl+F2** or **Ctrl+Pause**.

You can also drag a disk image (or a save state file) onto the window. An image goes into drive 1 and the machine restarts; a save state is loaded. If you drop the image on the **Drive 1** button, the machine does not restart; on the **Drive 2** button, it goes into drive 2 and the machine restarts.

## The button bar

The buttons on the left match the keys F1 to F8, F11 and F12, as in AppleWin. The table uses the English names; with the interface in Portuguese, the buttons have Portuguese names.

| Key | Button | Action |
|---|---|---|
| (no shortcut) | Machines | Opens the saved machines (see "Saved machines") |
| F1 | Help | Opens this manual |
| F2 | Run | Powers on or restarts (power cycle). Ctrl+F2 does Ctrl+Reset |
| F3 | Drive 1 | Chooses the drive 1 image. Ctrl+F3 or right button: drive menu |
| F4 | Drive 2 | Chooses the drive 2 image. Ctrl+F4 or right button: drive menu |
| F5 | Swap | Swaps the disks in drives 1 and 2 |
| F6 | Full | Switches between window and full screen. Ctrl+F6 switches between 1x and 2x |
| F7 | Debug | Enters (or leaves) the debugger |
| F8 | Config | Opens the configuration window |
| F11 | Save state | Saves the machine state to a file |
| F12 | Load state | Loads a saved state |

Each button shows the icon, the shortcut and the name. In a short window only the icon remains, and the name appears when you hover over it. In the corner of a drive button there is an LED: empty ring (motor off), green disc (reading), amber disc with a bar (reading a write-protected disk) or red square (writing). The line under a button shows what is on: Help, debugger, configuration or the Machines screen open (green) and pause (amber). The drive menu offers "Insert disk image...", "Insert disk image (read only)...", "Eject", "Write protected", "Swap drives", the recent disks and the creation of a new disk.

The status line shows Caps Lock, the speed in MHz, the video mode, the state (paused, debugger, max speed) and the state of the drives (track and activity). The window title shows the model, the video mode and the state. In full screen, the bar and the status line are hidden.

## Saving your work

**F11** saves the complete state of the machine and **F12** restores it. See "Save states". Disk writes go to the image file; the changed track is written when you eject the disk, when you save a state and when you quit.

Careful: closing the program (or removing the controller) while a hard disk is being written can corrupt the image, as on the real hardware.
