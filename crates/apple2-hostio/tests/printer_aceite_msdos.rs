//! Acceptance of the MS-DOS 2.0 base disk of the AD8088 (`assets/msdos/msdos-base.hdv.gz`) with the
//! virtual printer: a //e Enhanced boots it from the hard disk card, writes and reads back a file,
//! and prints with `COPY`, `>`, Ctrl-P and INT 17h. The bytes are checked as the printer card
//! receives them; a save state is taken in the middle.

mod msdos_comum;

use apple2_printer::capture::CaptureEvent;
use msdos_comum::*;

/// PC437: é á ç, a box ╔═╗║╚╝ and a line end.
const SAMPLE: &[u8] =
    b"Acentos: \x82 \xA0 \x87\r\n\xC9\xCD\xCD\xBB\r\n\xBA  \xBA\r\n\xC8\xCD\xCD\xBC\r\n";

#[test]
fn base_disk_boots_writes_and_reads_a_file() {
    let mut r = Rig::boot(NO_PRINTER);
    r.run("DIR", "File(s)");
    r.run("CHKDSK", "bytes free");

    r.type_line("COPY CON NOTA.TXT");
    r.type_line("OLA DO APPLE");
    r.type_line("\u{1a}");
    r.wait(6000, "file copied", |l| {
        prompt(l) && has(l, "1 File(s) copied")
    });

    r.reload();
    r.run("TYPE NOTA.TXT", "OLA DO APPLE");
}

#[test]
fn dos_prints_to_the_virtual_printer() {
    let mut r = Rig::boot(USUAL);
    r.frames(60);
    assert!(r.events.is_empty(), "the start printed: {:?}", r.events);
    assert_eq!(r.sink.jobs(), 0, "the start opened the printer file");

    r.write_file("ARQ.TXT", SAMPLE);
    assert!(r.printed().is_empty());

    r.run("COPY ARQ.TXT PRN", "1 File(s) copied");
    assert_eq!(r.printed_since(0), SAMPLE);

    // A save state in the middle: the driver goes on in the other machine.
    r.reload();
    let before = r.printed().len();
    r.run("COPY ARQ.TXT LPT1", "1 File(s) copied");
    assert_eq!(r.printed_since(before), SAMPLE);

    let before = r.printed().len();
    r.type_line("CLS");
    r.wait(3000, "cleared screen", prompt);
    r.type_line("DIR > PRN");
    r.wait(20_000, "DIR > PRN", prompt);
    r.frames(60);
    let listing = String::from_utf8_lossy(&r.printed_since(before)).into_owned();
    assert!(listing.contains("Directory of  C:\\"), "{listing}");
    assert!(listing.contains("COMMAND  COM    16006"), "{listing}");
    assert!(listing.contains("File(s)"), "{listing}");
    assert!(!has(&screen(&r.machine), "Directory of"));

    // Ctrl-P echoes the console to the printer until the next Ctrl-P.
    let before = r.printed().len();
    r.type_text("\u{10}");
    r.run("VER", "MS-DOS Version  2.11");
    r.type_text("\u{10}");
    r.frames(120);
    let echo = String::from_utf8_lossy(&r.printed_since(before)).into_owned();
    assert!(echo.contains("MS-DOS Version  2.11"), "{echo:?}");
    let before = r.printed().len();
    r.run("VER", "MS-DOS Version  2.11");
    assert_eq!(r.printed_since(before), b"", "echo still on");

    let before = r.printed().len();
    r.int17(b"INT 17h: \x82\xC9\xCD\xBB\r\n");
    assert!(has(&screen(&r.machine), "AX=9000"));
    assert_eq!(r.printed_since(before), b"INT 17h: \x82\xC9\xCD\xBB\r\n");
    r.leave_debug();
    // The file output of the card got the same stream, with its 7 bits.
    assert!(r.sink.jobs() > 0);
}

#[test]
fn printer_is_found_in_another_slot() {
    let mut r = Rig::boot(Slots {
        ad8088: 2,
        printer: Some(6),
    });
    assert!(r.events.is_empty());
    r.int17(b"OK");
    assert!(has(&screen(&r.machine), "AX=9000"));
    assert_eq!(r.printed_since(0), b"OK");
}

#[test]
fn without_a_printer_dos_reports_an_error_and_goes_on() {
    let mut r = Rig::boot(NO_PRINTER);
    r.write_file("ARQ.TXT", SAMPLE);
    for command in ["COPY ARQ.TXT PRN", "DIR > PRN", "COPY ARQ.TXT LPT1"] {
        r.type_line("CLS");
        r.wait(3000, "cleared screen", prompt);
        r.type_line(command);
        r.wait(20_000, "device error", |l| has(l, "Abort, Retry, Ignore?"));
        r.show(command);
        assert!(has(&screen(&r.machine), "writing device"));
        r.type_text("A");
        r.wait(20_000, "prompt after Abort", prompt);
    }
    r.int17(b"X");
    assert!(has(&screen(&r.machine), "AX=0900"));
    r.leave_debug();
    r.run("DIR", "File(s)");
}

#[test]
fn quit_and_ctrl_reset_close_dos_and_start_it_again() {
    let mut r = Rig::boot(USUAL);
    r.type_line("COPY CON NOTA.TXT");
    r.type_line("FICA NO DISCO");
    r.type_line("\u{1a}");
    r.wait(6000, "file copied", |l| {
        prompt(l) && has(l, "1 File(s) copied")
    });

    // QUIT leaves a message; Ctrl-Reset starts the disk again. From inside DOS, the first
    // Ctrl-Reset closes it and the second starts it.
    for how in ["QUIT", "Ctrl-Reset"] {
        if how == "QUIT" {
            r.type_line("QUIT");
        } else {
            r.machine.reset();
        }
        for i in 0.. {
            r.frame();
            if screen40(&r.machine).contains("PRESS CTRL-RESET TO START AGAIN.") {
                break;
            }
            assert!(i < 6000, "{how}:\n{}", screen40(&r.machine));
        }
        eprintln!("----- {how} -----\n{}", screen40(&r.machine).trim_end());
        r.machine.reset();
        r.frames(120);
        r.wait(30_000, "C> prompt again", prompt);
        r.run("TYPE NOTA.TXT", "FICA NO DISCO");
    }
    assert!(r
        .events
        .iter()
        .all(|e| !matches!(e, CaptureEvent::Bytes { .. })));
}

/// Ctrl-P without a printer: every echoed character asks what to do; Ignore gets the user back
/// to the keyboard, where a second Ctrl-P turns the echo off.
#[test]
fn echo_without_a_printer_can_be_turned_off() {
    let mut r = Rig::boot(NO_PRINTER);
    r.type_line("CLS");
    r.wait(3000, "cleared screen", prompt);
    r.type_text("\u{10}");
    r.type_text("V");
    let asking = |r: &Rig| last(&screen(&r.machine)).ends_with("Abort, Retry, Ignore?");
    r.wait(3000, "device error", |l| has(l, "Abort, Retry, Ignore?"));
    let mut answers = 0;
    loop {
        r.frames(300);
        if !asking(&r) {
            break;
        }
        r.type_text("I");
        answers += 1;
        assert!(answers < 40, "{}", screen(&r.machine).join("\n"));
    }
    r.show("after Ignore");
    eprintln!("ignored {answers} times");
    r.type_text("\u{10}");
    r.type_line("ER");
    r.wait(6000, "VER", |l| prompt(l) && has(l, "MS-DOS Version  2.11"));
    r.show("echo off");
}
