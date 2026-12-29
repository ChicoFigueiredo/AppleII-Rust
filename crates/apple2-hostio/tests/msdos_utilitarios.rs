//! Every utility of the MS-DOS base disk does its basic job: `PRINT` in the background to the
//! virtual printer, the tools of `C:\DOS` and the demos of the root. Each test boots its own
//! copy of the disk, so the destructive ones (`FORMAT`, `RECOVER`) touch nothing else.

mod msdos_comum;

use msdos_comum::*;

/// Types `command` on a clear screen and waits for `needle`; the program may still be running.
fn ask(r: &mut Rig, command: &str, needle: &str) {
    r.type_line("CLS");
    r.wait(3000, "cleared screen", |l| prompt(l) && !has(l, needle));
    r.type_line(command);
    r.wait(30_000, needle, |l| has(l, needle));
}

fn key(r: &mut Rig, key: &str, needle: &str) {
    r.type_text(key);
    r.wait(30_000, needle, |l| has(l, needle));
}

fn text(r: &mut Rig) -> String {
    r.frames(10);
    String::from_utf8_lossy(&r.printed()).into_owned()
}

fn count(r: &mut Rig, byte: u8) -> usize {
    r.frames(1);
    r.printed().iter().filter(|&&b| b == byte).count()
}

const WORDS: &[u8] = b"zulu\r\nalfa apple\r\nmike\r\n";

/// Loads the resident part of PRINT, keeping `PRN` as the list device.
fn install_print(r: &mut Rig) {
    ask(r, "PRINT", "Name of list device [PRN]:");
    key(r, "\r", "PRINT queue is empty");
}

#[test]
fn print_sends_one_and_two_files_while_dos_waits() {
    let mut r = Rig::boot(USUAL);
    r.write_file("A.TXT", WORDS);
    r.write_file("B.TXT", b"segundo arquivo\r\n");
    install_print(&mut r);
    assert!(r.printed().is_empty());

    r.run("PRINT A.TXT", "is currently being printed");
    r.frames(2000);
    assert!(text(&mut r).contains("zulu\r\nalfa apple\r\nmike\r\n"));
    r.run("PRINT", "PRINT queue is empty");

    let before = r.printed().len();
    r.run("PRINT B.TXT A.TXT", "is in queue");
    r.frames(4000);
    let out = String::from_utf8_lossy(&r.printed_since(before)).into_owned();
    let b = out.find("segundo arquivo\r\n").expect("B.TXT printed");
    let a = out.find("zulu\r\n").expect("A.TXT printed");
    assert!(b < a, "B.TXT first");
    r.run("PRINT", "PRINT queue is empty");
}

#[test]
fn print_goes_on_during_commands_and_t_cancels_it() {
    let mut r = Rig::boot(USUAL);
    // 8 KB of "A", with DEBUG.
    r.debug();
    r.type_line("F 100 L 2000 41");
    r.type_line("N BIG.TXT");
    r.type_line("R CX");
    r.wait(3000, "CX prompt", |l| last(l) == ":");
    r.type_line("2000");
    r.type_line("W");
    r.wait(20_000, "write", |l| has(l, "Writing") && last(l) == "-");
    r.leave_debug();

    install_print(&mut r);
    r.run("PRINT BIG.TXT", "is currently being printed");
    let start = count(&mut r, b'A');
    r.frames(120);
    let idle = count(&mut r, b'A');
    assert!(idle > start && idle < 8192, "at the prompt: {start} {idle}");
    eprintln!(
        "idle at the prompt: {} characters in 120 frames",
        idle - start
    );

    r.run("TYPE \\LICENSE.TXT", "SOFTWARE");
    let busy = count(&mut r, b'A');
    assert!(busy > idle && busy < 8192, "during TYPE: {idle} {busy}");

    r.run("PRINT", "is currently being printed");
    r.run("PRINT /T", "PRINT queue is empty");
    r.frames(120);
    let stopped = count(&mut r, b'A');
    r.frames(600);
    assert_eq!(count(&mut r, b'A'), stopped);
    assert!(stopped < 8192);
    assert!(text(&mut r).contains("canceled"), "{:?}", text(&mut r));
}

/// Without a printer PRINT reads the files to the end and nothing comes out; DOS stays usable.
#[test]
fn print_without_a_printer_does_not_hang() {
    let mut r = Rig::boot(NO_PRINTER);
    r.write_file("A.TXT", WORDS);
    install_print(&mut r);
    r.run("PRINT A.TXT", "is currently being printed");
    r.run("PRINT /T", "PRINT queue is empty");
    r.run("PRINT A.TXT", "is currently being printed");
    r.frames(3000);
    r.run("PRINT", "PRINT queue is empty");
    r.run("DIR", "File(s)");
}

#[test]
fn text_utilities_work() {
    let mut r = Rig::boot(USUAL);
    r.write_file("A.TXT", WORDS);
    r.write_file("B.TXT", b"segundo arquivo\r\n");

    r.run("FIND \"apple\" A.TXT", "alfa apple");
    assert!(!has(&screen(&r.machine), "zulu"));

    r.run("SORT < A.TXT", "zulu");
    let lines = screen(&r.machine);
    let at = |s: &str| lines.iter().position(|l| l == s).expect(s);
    assert!(at("alfa apple") < at("mike") && at("mike") < at("zulu"));

    r.run("FC A.TXT B.TXT", "segundo arquivo");

    ask(&mut r, "TYPE LICENSE.TXT | MORE", "-- More --");
    for _ in 0..8 {
        if prompt(&screen(&r.machine)) {
            break;
        }
        r.type_text(" ");
        r.frames(1200);
    }
    r.wait(3000, "prompt after MORE", prompt);

    ask(&mut r, "EDLIN NEW.TXT", "New file");
    key(&mut r, "I\r", "1:*");
    key(&mut r, "linha um\r", "2:*");
    r.type_text("\u{1a}\r");
    r.frames(600);
    r.type_line("E");
    r.wait(20_000, "prompt after EDLIN", prompt);
    r.run("TYPE NEW.TXT", "linha um");

    r.run("CHKDSK", "bytes free");
}

/// EXE2BIN turns an EXE as the DOS linker writes it (512-byte header; here made with DEBUG under
/// another name) into a flat file.
#[test]
fn exe2bin_converts_an_exe() {
    // MZ, bytes in the last page, pages, relocations, header paragraphs, min/max memory, SS, SP,
    // checksum, IP, CS, relocation table, overlay.
    let mut exe: Vec<u8> = [0x5A4Du16, 11, 2, 0, 32, 0, 0xFFFF, 0, 0, 0, 0, 0, 0x1C, 0]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    exe.resize(512, 0);
    exe.extend_from_slice(b"HELLO BIN\r\n");

    let mut r = Rig::boot(USUAL);
    r.write_file("T.DAT", &exe);
    r.run("REN T.DAT T.EXE", "REN");
    r.run("EXE2BIN T", "EXE2BIN T");
    r.run("TYPE T.BIN", "HELLO BIN");
    r.run("DIR T.BIN", " 11 ");
}

#[test]
fn recover_rebuilds_a_file() {
    let mut r = Rig::boot(USUAL);
    r.write_file("A.TXT", WORDS);
    ask(&mut r, "RECOVER A.TXT", "Press any key to begin recovery");
    key(&mut r, " ", "24 of 24 bytes recovered");
    r.wait(3000, "prompt after RECOVER", prompt);
    r.run("TYPE A.TXT", "alfa apple");
}

/// The only drive is the system disk: FORMAT empties it. DOS goes on from memory.
#[test]
fn format_empties_the_disk() {
    let mut r = Rig::boot(USUAL);
    ask(&mut r, "FORMAT C:", "Press any key to begin formatting C:");
    key(&mut r, " ", "bytes available on disk");
    r.wait(6000, "prompt after FORMAT", prompt);
    r.run("DIR", "Directory of");
    assert!(!has(&screen(&r.machine), "COMMAND"));
}

#[test]
fn the_demos_run_and_return() {
    let mut r = Rig::boot(USUAL);
    ask(&mut r, "TESTGFX", "press any key to return");
    key(&mut r, " ", "Back to text mode. Exiting.");
    r.wait(3000, "prompt after TESTGFX", prompt);

    let drawn = |r: &Rig| {
        (0x2000..0x4000u16)
            .filter(|&a| r.machine.peek_main(a) != 0)
            .count()
    };
    r.type_line("CLS");
    r.wait(3000, "cleared screen", prompt);
    r.type_line("HGRCUBE");
    r.frames(1200);
    assert!(drawn(&r) > 100, "no cube: {}", drawn(&r));
    r.type_text(" ");
    r.wait(6000, "prompt after HGRCUBE", prompt);
    r.run("DIR", "File(s)");
}

/// SYS and DISKCOPY need a second drive, which the port does not have.
#[test]
fn tools_that_need_a_second_drive_are_not_on_the_disk() {
    let mut r = Rig::boot(USUAL);
    r.run("DIR \\DOS", "File(s)");
    let lines = screen(&r.machine);
    for name in [
        "MORE", "EDLIN", "DEBUG", "CHKDSK", "PRINT", "FIND", "SORT", "FC", "RECOVER",
    ] {
        assert!(has(&lines, name), "{name} missing");
    }
    assert!(has(&lines, "EXE2BIN") && has(&lines, "FORMAT"));
    assert!(!has(&lines, "DISKCOPY"));
    assert!(!lines.iter().any(|l| l.starts_with("SYS ")));
}
