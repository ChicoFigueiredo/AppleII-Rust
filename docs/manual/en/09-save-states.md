# Save states

A save state keeps the complete state of the machine in a file, at any moment. It lets you continue a session later, or save games that have no save option.

## How to use it

- **F11**, or the **Save state** button of the button bar, saves the state.
- **F12**, or the **Load state** button, loads the state. Ctrl+F12 too.
- A save-state file dragged onto the window, or given with `-load-state file`, is also loaded.
- The configuration has the name of the current state file (`savestate_filename`) and the option to save the state on exit (`save_state_on_exit`).

Before saving, the modified disk tracks are written to the image.

## What is kept

The state includes the model, main and AUX memory (80 columns, Extended 80 columns, RamWorks III), the Language Card of slot 0 or of the //e, the Saturn 128K, the soft switches, the keyboard, the speaker, the game port, the event scheduler and the cards in the slots (Disk II even during a read or write, hard disk, Mockingboard and Phasor, SAM, mouse, Z80 SoftCard, printer, SSC, No-Slot Clock, Uthernet and Uthernet II, 4Play, SNES MAX, VidHD and the dongle of the game connector; and also the PCPI Appli-Card, The Mill and the ALF AD8088, with the CPU and memory of each one).

Not included yet: the Freeze F8 ROM, the alternate F8 ROM, the alternate ROM and the alternate video ROM. The ROMs of the cards with their own processor are not included either: the ones of the current configuration are used.

## Example: keeping a BASIC program

Type the program, press **F11** and accept the suggested name. Later, even after restarting the Apple II or the emulator, press **F12** and choose the file: the machine goes back to the saved point, with the program (`LIST`), the variables and what was on the screen, without writing anything to disk.

## File name and extension

When saving, the suggested name is always a new name with the local date and time: `Save-State-AppleRust-yyyymmdd-hhmmss.star`. The dialog opens in the folder of the last state saved or loaded.

| Name typed | File written |
|---|---|
| `name.star` or `name.aws.yaml` | the same |
| `name` (no extension) | `name.star` |
| `name.aws` or `name.yaml` | `name.aws.yaml` |
| another ending (`name.dsk`) | `name.dsk.star` |

If the program changes the name you typed and the result already exists, it asks before replacing it.

`.star` and `.aws.yaml` have the same content; only the name differs. To open a `.star` in AppleWin, rename it to `.aws.yaml`.

## Save state on exit

The option **Save state on exit** writes and reopens by itself the **current state file**, which by default is `SaveState.aws.yaml` in the current directory, or the name of the inserted hard disk or floppy image, in its directory.

- A `.star` file that was saved or loaded (by the dialog, by `-load-state` or by drag and drop) does **not** become the current file: it is a resume point that the program does not overwrite by itself. On exit, the state goes to the current file, and that is the one that reopens.
- A `.aws.yaml` file chosen in the dialog or given with `-load-state` becomes the current one, as in AppleWin.
- To make a `.star` the current file, put it in the **Filename:** field of the settings (**Advanced** page). With a disk inserted, this only works if the file is in the same folder as the disk.

## Confirmation and errors

After saving or loading, a notice over the screen shows the file name (the status line shows the full path). If it fails, the notice shows the cause; a corrupted file is refused and the session continues as it was. A `.star` cut short (without the final line `...`) is also refused; a truncated `.aws.yaml` may be partly accepted.

## Formats

**AppleWin YAML format (`.aws.yaml`).** The `apple2-savestate` module reads and writes the same readable YAML document as AppleWin (`File_hdr` version 2, units `Apple2`, `Auxiliary Slot`, `Slots`, `Game I/O Connector` and `Miscellaneous`), with the same key names and unit versions. AppleWin stores the name and the absolute path of each disk image, which lets you move the file and redistribute it.

For an exact result, the writer adds an extra block to the document, `AppleII-Rust Extension`, which AppleWin ignores and which this program uses to continue from the exact point (for example the event queue). A file coming from AppleWin has no such block: it is rebuilt only with what AppleWin keeps, as faithfully as AppleWin itself can. Cards that AppleWin does not map stay only in the extra block, and AppleWin loads the file without them instead of rejecting it.

The old `.aws` format (version 1) is not accepted, as in current AppleWin. To convert it, open it in AppleWin 1.27.13 and save it again.

**In the program.** The disk images named in a state are searched for in the directory of the file, in the current directory and in the configured disk directory.

## Uthernet II

After loading a save state, the TCP and UDP sockets of the Uthernet II are closed.
