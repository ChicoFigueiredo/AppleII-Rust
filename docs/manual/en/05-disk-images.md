# Disk images

## Introduction

An ordinary computer cannot read an Apple II floppy disk. The disks are analog and the Apple II encodes them in software as GCR (Group Code Recording), while PCs use MFM. So the emulator does not read real floppies: it uses **disk images**, files that hold the whole content of a floppy and that the machine treats exactly like a real disk.

## Accepted formats

| Extension | Format | Notes |
|---|---|---|
| `.dsk`, `.do` | Sectors in DOS 3.3 order | 143,360 bytes (35 tracks of 16 sectors of 256 bytes) |
| `.po` | Sectors in ProDOS order | Same size; the extension forces ProDOS order |
| `.nib` | Nibbles | 232,960 bytes (35 x 6656); keeps headers and sync bytes. Works for some protected disks |
| `.2mg`, `.2img` | 2IMG wrapper | Wraps DOS, ProDOS or Nibble with metadata (DOS volume, write protection) |
| `.woz` | WOZ (Applesauce) | Stores the bits of the disk surface; handles the hardest copy protections |
| `.hdv` | Hard disk | HDD images; also `.po` and `.2mg` |
| `.gz`, `.zip` | Compressed | Any format above may be compressed; in a `.zip` only the first file is used |

Details about the 143,360-byte formats:

- When the extension is `.dsk`, the program tries to find out whether the order is DOS or ProDOS by looking at the content of the disk. If the disk has no standard operating system, it assumes DOS order, the most common one. Renaming to `.po` forces ProDOS order.
- Images with an extra header or footer are usually detected and handled automatically.
- Two size variants are accepted because of bad conversions: 143,403 bytes (Castle Wolfenstein) and 143,488 bytes (Rescue Raiders).
- Disks of up to 40 tracks (163,840 bytes) are accepted if the size is a multiple of 4,096 bytes per track.
- 3.5" images (800 KB) and UniDisk/IIgs images do not fit in a Disk II; they belong to the hard disk controller.

Copy-protected disks that use special tracks only work as `.nib` or, the hardest ones, as `.woz`.

## Sizes

- Standard 5.25" floppy: 35 tracks, 140 KB.
- Extended floppy: up to 40 tracks, 160 KB.
- 3.5" floppy: 800 KB (needs ProDOS; DOS 3.3 does not support it).
- Hard disk: at most 32 MB per unit in ProDOS.

## Loading images

- **F3** (drive 1) and **F4** (drive 2) open the file picker. The emulation pauses while the picker is open, so the sound does not stutter.
- The drive menu (right click on the button, or **Ctrl+F3** and **Ctrl+F4**) lets you insert an image, insert it as **read only** ("Insert disk image (read only)...": the disk goes in write-protected, like the "Open as Read Only" box of AppleWin), eject, write-protect and swap the drives.
- **Drag and drop** a disk file on the window, as in AppleWin: dropped on the drive 2 button, it goes to drive 2; anywhere else, to drive 1. The machine reboots (as if the Run button were pressed) if the disk was accepted, **except** when the file was dropped on the drive 1 button. A file that is not a disk only shows the error. `.star` and `.aws.yaml` files load the save state.
- On the command line: `-d1 file.dsk -d2 other.dsk` or, for other slots, `-s5d1 file.dsk`. A name with no option (as in `apple2-rust game.dsk`) also inserts the disk in drive 1.
- **F5** swaps the disks of drives 1 and 2. Do not do this during a disk access: the Apple program may hang and the image may be corrupted.

## Changing images while the machine is on

What applies right away and what needs a restart follows AppleWin (`ApplyConfigAfterClose` and `IsOkToRestart`):

| Change | When it applies |
|---|---|
| Image of a Disk II (F3/F4, drive menu, drag and drop, Slots page) | Right away, the machine keeps running |
| Eject, write protection, swap drives | Right away |
| Image of a hard disk unit of a controller already in the slot (drive menu, "Hard disks" section) | Right away (units are plugged and unplugged hot) |
| Video, input, sound, speed, preferences, mouse options | Right away |
| Virtual printer: model, paper, ribbon, color, table, country and opening the window | Right away, from the next job on |
| Model, CPU, refresh rate, a card in a slot, options that build the card (Mockingboard sockets, SSC port, Uthernet, RamWorks size, destination, transport and timeouts of the printer, firmware) | Restart |

The restart is never silent: the configuration window shows the list of what changed and warns "Restarting the emulator will reset the state of the emulated machine, causing you to lose any unsaved work". **Cancel** leaves the machine as it was. Only F2 and Ctrl+F2 restart by your direct action.

The status line shows, for each drive, the track and the sector (`Drive 1: T 5 S11 game.dsk`). As in AppleWin, the sector does not come from the hardware: it is what the RWTS of DOS 3.3 or ProDOS says it is reading for that slot, and it shows as `S??` when the system is neither of them (or is talking about another slot).

The LEDs next to the drive buttons show the state: off (motor off), green (reading) or red (writing). An image opened as read only behaves like a floppy with the write protection on.

A WOZ disk that identifies itself as a 13-sector disk (DOS 3.2) makes the Disk II card use the old 13-sector firmware at the next reset. The option `-s6 diskii13` forces the 13-sector firmware for any image.

## Creating images

In the drive menu, **Create new disk...** creates an image, asks for the file name and, with **Create and insert**, puts it in the drive (for sizes above 140 KB the button is **Create on hard disk N**; see below). The types are:

- **Blank data disk**: empty and not bootable, `.dsk` file.
- **DOS 3.3 system disk**: `.dsk` file, 140 KB only.
- **ProDOS disk**: `.po` file, with the volume `BLANK`. The files `PRODOS`, `BASIC.SYSTEM`, `QUIT.SYSTEM` and `BITSY.BOOT` are copied only if you check them in **Configuration** > **Advanced** > **New disk images**; they are unchecked by default.

The blank disk and the ProDOS disk also offer 800 KB, 5 MB and 32 MB. These sizes do not fit in a floppy drive: the image (`.hdv` for the blank disk, `.po` for ProDOS) is plugged in as a hard disk in the first free unit of the first hard disk controller, without restarting the machine. With no controller in a slot, or with all 8 units in use, the **Create** button is greyed out, the menu says what is missing and no file is created.

An empty file (zero bytes) with the extension `.dsk`, `.do`, `.nib` or `.woz`, given on the command line, becomes a blank image of that type. A name that does not exist is not created.

**Formatting from inside the Apple.** The classic way still works: boot a DOS 3.3 master disk, change to an empty disk, write a boot program, for example `10 PRINT CHR$(4);"CATALOG"`, and type `INIT HELLO`. This writes DOS 3.3 to the first three tracks and makes the disk bootable.

The AppleWin sample disks (DOS 3.3 System Master, ProDOS 2.4.3) are not part of this repository.

## Copying and protected disks

Many Apple II programs were copy-protected by writing sectors with special sizes or identifications. Sector copiers cannot copy them, but nibble copiers (bit by bit per track) can. To run one of these programs in the emulator, a `.nib` image is enough. For the protections that even nibble copiers cannot copy, only a `.woz` image, made with the Applesauce hardware and software, works.

## Hard disk

The hard disk controller (HDC) usually goes in slot 7, and each card takes up to 8 units (`-s7h1` to `-s7h8`, or `-h1` and `-h2`). The images are `.hdv`, `.po` or `.2mg` of up to 32 MB.

- The Apple tries to boot from slot 7 first. With no images plugged into the HDC, it tries slot 6. To boot from a floppy with the HDC active, hold Open Apple (//e) or Shift (][ and ][+) during the reset, or type `PR#6`.
- Default firmware: ][, ][+ and original //e use the ProDOS block mode (up to 4 units); //e Enhanced uses SmartPort (up to 8 units). The options `-s7 hdc-sp`, `hdc-bm2` and `hdc-bm4` force SmartPort and block mode with 2 or 4 units; `-hdc-firmware-v1` and `-hdc-firmware-v2` choose the firmware version.
- `-harddisknumblocks N` sets the number of blocks (of 512 bytes) that the HDC reports to ProDOS.
- Do not remove the card or the disk while the Apple is writing.
- Copy ][+ 7.1 hangs when it computes free blocks; this is a bug of that program, fixed in later versions.

### MS-DOS base disk

The program includes a free MS-DOS base hard disk for the [AD8088](06-cards-by-slot.md#alf-ad8088). On the Machines screen, a machine with this card and hard disk 1 empty shows the button **Insert the MS-DOS disk**. The machine needs the hard disk controller (slot 7); without it, the button is greyed out and says what is missing. A disk you already put there is never replaced.

You work on a copy, the file `msdos/MS-DOS.hdv` in the program's data folder (on Linux, `~/.local/share/apple2-rust/`); with `-conf file.toml`, next to that file. The copy is created when the machine is written (**Save**, **Use this machine** or **Duplicate**), and **Cancel** creates nothing. If the file already exists, it is used as it is and is never overwritten: your files are in it. To start over from the original disk, close the program and rename the file (or delete it): the copy is made again when the machine opens.

## Advanced formatting options

Track-level formatting (nibblizing, 13 and 16 sectors, volume, extra tracks) is done by the `apple2-storage` library. For most uses, creating a new disk and formatting it with DOS or ProDOS is enough.
