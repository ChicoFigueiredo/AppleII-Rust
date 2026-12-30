# Virtual printer

AppleII-Rust prints as a 9-pin **Epson LX-310** (default) or as a color **Epson JX-80**. What the Apple II prints becomes pages in the **Printer Center**, can be saved as **PDF** and is kept in the **Print archive**. The illustrated step-by-step guide, with a Print Shop card in black and in color, is in `docs/manual/en/printer.html` (open it in the browser). The full guide is in `docs/printer/README.md` (in Portuguese).

## Turn the printer on

1. Press **F8** and open the **Slots** page.
2. In **slot 1**, choose **Printer**.
3. Confirm with **OK**. The machine restarts.

In the card options (**Options...** button), the default destination is **Virtual printer + file**: the virtual printer and AppleWin's `Printer.txt` file get the same printout.

## Print

In BASIC:

```
PR#1
LIST
PR#0
```

Programs (AppleWorks, Print Shop, dBase II on CP/M) choose the printer and slot 1 in their own menus. Choose an **Epson** (FX/MX) printer with an **Apple parallel** interface in slot 1.

In the **MS-DOS** of the AD8088 card, with the base disk that comes with the program, `PRN` and `LPT1` print (`COPY LETTER.TXT PRN`, `DIR > PRN`, Ctrl-P to echo the screen and to turn the echo off) and programs can use INT 17h. The printout goes to the first parallel printer card, searched from slot 1 to slot 7. The bytes arrive with 8 bits; if accented letters or box characters come out wrong, choose the PC character set (code page 437) on the virtual printer. Without a parallel printer card, DOS asks `Abort, Retry, Ignore?`. The SSC does not work for DOS. How to set up this machine: [AD8088 card](../../cartas/ad8088.md#disco-base) (in Portuguese). On the original image of the "Reboot Camp '83" port, `PRN` does not print.

The DOS `PRINT FILE.TXT` command prints in the background. The first time it asks `Name of list device [PRN]:`; Enter is fine. `PRINT` on its own shows the queue and `PRINT /T` cancels everything. The Apple II has no interrupt timer, so the queue only moves while DOS is waiting for the keyboard or, more slowly, while a command writes to the screen.

## Print in color

1. In the emulator, choose the **Epson JX-80 (color)** printer in the **Printer:** list of the Printer Center, or **Printer profile: Epson JX-80 (color)** in the card options. It applies to the next job.
2. In the program, choose a compatible color printer; in **The New Print Shop** it is **Epson JX 80 (C)** in the Setup menu, with the parallel interface in slot 1.

The preview and the PDF come out in color, with overlapping inks mixed (yellow over cyan gives green). A job already captured on the LX-310 can be reprinted as JX-80; it only turns out in color if the program sent the color commands.

## When a job ends

The job closes after **120 emulated seconds** with no printing (change it in the card options), on reset, when a state is loaded, when the card is removed or with **Finish job**. Two documents printed less than 120 emulated seconds apart go into the same job; **Finish job** closes it at once, without waiting. This time limit does not apply to `Printer.txt`, which closes after 10, as in AppleWin.

## Printer Center

- It opens by itself at the first byte printed, without taking the focus from the Apple II. This can be turned off in the card options, and the **Printer** button on the toolbar opens (or brings to the front) the window.
- It shows the paper being filled, with zoom and navigation between pages, the printer status and the **Save PDF…**, **Save RAW…**, **Finish job** and **Cancel job** buttons. Finish closes the job on the card (the next byte opens another one); Cancel does the same and marks the job as cancelled, without deleting the bytes. The list shows the title (first printed line and date), not the internal code. The **Print archive** tab lists the stored jobs.
- Closing the window loses nothing.
- Sequences that the printer does not understand appear as diagnostics, never silently.

## Byte transport

- **Automatic** (default): what goes through the card's firmware (`PR#1`, `PRINT`, `LIST`) loses bit 7, and what a program writes straight to the card's port arrives complete. It works for BASIC and for Print Shop graphics.
- **8 bits**: always the whole byte. It breaks BASIC text (BASIC sets bit 7 on everything).
- **7 bits (AppleWin)**: always without bit 7. Use it if a direct driver sends text with bit 7 set and it comes out as symbols.

`Printer.txt` is always 7-bit.

## Printer, paper, ribbon and PDF

- **Paper**: green-bar continuous form (default) or blue-bar, plain continuous, A4 or Letter. Printer, paper, ribbon, color, table and country apply to the next job; the table and the country are what the printer uses when it is turned on and when it receives ESC @.
- **Ribbon**: new (default) or worn; it only changes the look. The ribbon **color** exists only on the LX-310.
- **Save PDF**: vector dots plus invisible text for search and copy, with metadata; optional cover sheet.

## Print archive

Each printout is kept in the data folder (`apple2-rust/impressoes`) with the original bytes, a title and a note. **Nothing is deleted by itself.** Reprinting (Print archive tab) with another printer, paper, ribbon, color, table or country creates a new version without touching the original.

## What is an approximation

The dot-matrix font is our own design and may differ from the real Epson; the dot size and the look of the paper are estimated. Positions, pitches, margins and the commands marked as supported follow the LX-310 manual. The profiles are LX-310 and JX-80; the shades of the color ribbons are approximate and the JX-80 differs from the LX-310 only in color.
