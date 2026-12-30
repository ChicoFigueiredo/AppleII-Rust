//! Issue #125, CA-03: no screen writes its own text. Every literal of the sources that reads as text
//! has to come from `lang.rs` (where a missing language does not compile) or be listed below.

use std::path::{Path, PathBuf};

/// Literals that are the same in every language, and why.
const SAME_EVERYWHERE: &[(&str, &str)] = &[
    ("AppleII-Rust", "product, card and model names (CA-05)"),
    ("AppleII-Rust - {}", "product, card and model names (CA-05)"),
    ("Apple II", "product, card and model names (CA-05)"),
    (
        "Apple II (original)",
        "product, card and model names (CA-05)",
    ),
    ("Apple II Plus", "product, card and model names (CA-05)"),
    ("Apple II J-Plus", "product, card and model names (CA-05)"),
    (
        "Apple //e (original)",
        "product, card and model names (CA-05)",
    ),
    (
        "Apple //e (enhanced)",
        "product, card and model names (CA-05)",
    ),
    ("Pravets 82", "product, card and model names (CA-05)"),
    ("Pravets 8M", "product, card and model names (CA-05)"),
    ("Pravets 8A", "product, card and model names (CA-05)"),
    ("Base 64A", "product, card and model names (CA-05)"),
    ("Super Serial Card", "product, card and model names (CA-05)"),
    ("Saturn", "product, card and model names (CA-05)"),
    ("RamWorks III", "product, card and model names (CA-05)"),
    (
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\">",
        "SVG markup of the board drawings; the letters in the drawings are part numbers",
    ),
    ("RamWorks III:", "product, card and model names (CA-05)"),
    ("Mockingboard", "product, card and model names (CA-05)"),
    ("Phasor", "product, card and model names (CA-05)"),
    ("SmartPort", "product, card and model names (CA-05)"),
    ("Epson LX-310", "product, card and model names (CA-05)"),
    ("CiderPress", "product, card and model names (CA-05)"),
    ("Npcap / libpcap", "product, card and model names (CA-05)"),
    (
        "SDS DataKey - SpeedStar",
        "product, card and model names (CA-05)",
    ),
    (
        "Cortechs Corp - CodeWriter",
        "product, card and model names (CA-05)",
    ),
    (
        "Robocom Ltd - Robo 500",
        "product, card and model names (CA-05)",
    ),
    (
        "Robocom Ltd - Robo 1000",
        "product, card and model names (CA-05)",
    ),
    (
        "Robocom Ltd - Robo 1500, CAD-2P",
        "product, card and model names (CA-05)",
    ),
    (
        "Hayden - Applesoft Compiler",
        "product, card and model names (CA-05)",
    ),
    ("QUIT.SYSTEM (Bitsy Bye)", "file names and formats"),
    ("NewDisk.{}", "file names and formats"),
    ("DebuggerAutoRun.txt", "file names and formats"),
    ("Printer.txt", "file names and formats"),
    ("AppleWin_ScreenShot", "file names and formats"),
    ("SaveState.aws.yaml", "file names and formats"),
    ("Save-State-AppleRust-{}{STAR}", "file names and formats"),
    ("%Y-%m-%d %H:%M:%S", "file names and formats"),
    ("Ctrl", "keys as written on the keyboard"),
    ("Shift", "keys as written on the keyboard"),
    ("Alt", "keys as written on the keyboard"),
    ("Enter", "keys as written on the keyboard"),
    ("Esc", "keys as written on the keyboard"),
    ("Tab", "keys as written on the keyboard"),
    ("Insert", "keys as written on the keyboard"),
    ("Delete", "keys as written on the keyboard"),
    ("Home", "keys as written on the keyboard"),
    ("End", "keys as written on the keyboard"),
    ("Pause", "keys as written on the keyboard"),
    ("Backspace", "keys as written on the keyboard"),
    ("Break", "keys as written on the keyboard"),
    ("Caps", "keys as written on the keyboard"),
    ("Space", "keys as written on the keyboard"),
    ("Espaço", "the Portuguese manual is parsed by this word"),
    ("Apple2", "model identifiers of the engine"),
    ("Apple2Plus", "model identifiers of the engine"),
    ("Apple2JPlus", "model identifiers of the engine"),
    ("Pravets82", "model identifiers of the engine"),
    ("Pravets8M", "model identifiers of the engine"),
    ("Pravets8A", "model identifiers of the engine"),
    ("Tk3000e", "model identifiers of the engine"),
    ("Base64A", "model identifiers of the engine"),
    (
        "Configuration",
        "page names of the command line, never shown (CA-05)",
    ),
    (
        "Input",
        "page names of the command line, never shown (CA-05)",
    ),
    (
        "Sound",
        "page names of the command line, never shown (CA-05)",
    ),
    (
        "Slots",
        "page names of the command line, never shown (CA-05)",
    ),
    (
        "Advanced",
        "page names of the command line, never shown (CA-05)",
    ),
    (
        "Memory map",
        "what a card module declares, looked up to translate it",
    ),
    (
        "Original",
        "what a card module declares, looked up to translate it",
    ),
    (
        "OS-9 board",
        "what a card module declares, looked up to translate it",
    ),
    (
        "empty socket",
        "what a card module declares, looked up to translate it",
    ),
    (
        "Memory",
        "what a card module declares, looked up to translate it",
    ),
    (
        "2K on board",
        "what a card module declares, looked up to translate it",
    ),
    (
        "8K on board",
        "what a card module declares, looked up to translate it",
    ),
    (
        "Controller mapping file: Failed to initialize parser or open file",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "File_hdr",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Failed to find file header",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "File_hdr: Failed to find scalar",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Tag",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "AppleWin Controller Button Remapping",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "File_hdr: Bad tag",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Version",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Controller mapping file: Version mismatch",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Unit",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Description",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Unknown top-level scalar: {k}",
        "keys and errors of the AppleWin controller mapping file, quoted in a translated warning",
    ),
    (
        "Trabalho {n}",
        "demonstration data of the Printer Center, for tests only",
    ),
    (
        "Automático",
        "demonstration data of the Printer Center, for tests only",
    ),
    (
        "dados de demonstração",
        "demonstration data of the Printer Center, for tests only",
    ),
    (
        "Trabalho 2",
        "demonstration data of the Printer Center, for tests only",
    ),
    (
        "no audio output device",
        "failures of the audio and video devices at start-up, written to the terminal",
    ),
    (
        "unsupported sample format {other:?}",
        "failures of the audio and video devices at start-up, written to the terminal",
    ),
    (
        "no suitable GPU adapter",
        "failures of the audio and video devices at start-up, written to the terminal",
    ),
    (
        "surface not supported by the adapter",
        "failures of the audio and video devices at start-up, written to the terminal",
    ),
    ("bad frame count", "command line options (CA-05)"),
    ("bad frame", "command line options (CA-05)"),
];

/// Files with no text for who uses the program, and why.
const NOT_SCREENS: &[(&str, &str)] = &[
    ("lang.rs", "the two languages"),
    ("machines_dialog/tests.rs", "unit tests"),
];

/// Calls whose text goes to a log, a terminal or a programmer (CA-05 keeps logs in English).
const NOT_SHOWN: &[&str] = &[
    "eprintln!",
    "eprint!",
    "println!",
    "log::",
    "trace!",
    "debug!",
    "info!",
    "warn!",
    "error!",
    "panic!",
    "unreachable!",
    "assert",
    "expect(",
    "#[",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The string literals of `source` with their line and the code of their statement before them.
/// Comments, character literals and the test module at the end are left out.
fn literals(source: &str) -> Vec<(usize, String, String)> {
    let source = source
        .find("#[cfg(test)]\nmod ")
        .map_or(source, |i| &source[..i]);
    let c: Vec<char> = source.chars().collect();
    let (mut i, mut line, mut statement, mut out) = (0, 1, String::new(), Vec::new());
    while i < c.len() {
        let next = c.get(i + 1).copied().unwrap_or(' ');
        match c[i] {
            '/' if next == '/' => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '/' if next == '*' => {
                while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                    line += usize::from(c[i] == '\n');
                    i += 1;
                }
                i += 2;
                continue;
            }
            // a character literal ('"', '\''), not a lifetime
            '\'' if next == '\\' => {
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            '\'' if c.get(i + 2) == Some(&'\'') => {
                i += 3;
                continue;
            }
            '"' => {
                let hashes = c[..i].iter().rev().take_while(|h| **h == '#').count();
                let raw = i > hashes && c[i - hashes - 1] == 'r';
                let (start, at) = (i + 1, line);
                i += 1;
                while i < c.len() {
                    if c[i] == '\\' && !raw {
                        line += usize::from(c.get(i + 1) == Some(&'\n'));
                        i += 2;
                        continue;
                    }
                    if c[i] == '"'
                        && (0..hashes * usize::from(raw)).all(|h| c.get(i + 1 + h) == Some(&'#'))
                    {
                        break;
                    }
                    line += usize::from(c[i] == '\n');
                    i += 1;
                }
                out.push((at, c[start..i].iter().collect(), statement.clone()));
                statement.push('"');
            }
            ch => {
                line += usize::from(ch == '\n');
                match ch {
                    ';' | '{' | '}' => statement.clear(),
                    _ => statement.push(ch),
                }
            }
        }
        i += 1;
    }
    out
}

/// Whether a literal reads as text: a capitalised word or two words in a row, once the format
/// placeholders are out. Identifiers, keys, paths and file extensions are neither.
fn reads_as_text(literal: &str) -> bool {
    let mut plain = String::new();
    let mut depth = 0;
    for ch in literal.replace("\\n", " ").chars() {
        match ch {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ if depth == 0 => plain.push(ch),
            _ => {}
        }
    }
    let words: Vec<&str> = plain.split_whitespace().collect();
    let word = |w: &str| w.chars().filter(|c| c.is_alphabetic()).count() >= 2;
    let capitalised = words.iter().any(|w| {
        let mut c = w.trim_start_matches('(').chars();
        c.next().is_some_and(char::is_uppercase) && c.next().is_some_and(char::is_lowercase)
    });
    capitalised || words.windows(2).any(|w| word(w[0]) && word(w[1]))
}

#[test]
fn no_screen_writes_its_own_text() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    files.sort();
    let mut found = Vec::new();
    let mut used = std::collections::HashSet::new();
    for path in &files {
        let name = path
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if NOT_SCREENS.iter().any(|(f, _)| *f == name) {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        for (line, text, statement) in literals(&source) {
            if !reads_as_text(&text) || NOT_SHOWN.iter().any(|m| statement.contains(m)) {
                continue;
            }
            match SAME_EVERYWHERE.iter().find(|(t, _)| *t == text) {
                Some((t, _)) => {
                    used.insert(*t);
                }
                None => found.push(format!("{name}:{line}: {text:?}")),
            }
        }
    }
    assert!(
        found.is_empty(),
        "text outside lang.rs ({}):\n{}",
        found.len(),
        found.join("\n")
    );
    let stale: Vec<_> = SAME_EVERYWHERE
        .iter()
        .filter(|(t, _)| !used.contains(t))
        .collect();
    assert!(stale.is_empty(), "exceptions no longer needed: {stale:?}");
}

#[test]
fn the_scanner_reads_rust() {
    let code = "fn f<'a>() { let q = '\"'; // \"No Comment\"\n let t = \"Two words\"; eprintln!(\"Not Shown\"); }";
    let got = literals(code);
    assert_eq!(got.len(), 2, "{got:?}");
    assert_eq!((got[0].0, got[0].1.as_str()), (2, "Two words"));
    assert!(
        reads_as_text("Save state") && reads_as_text("OK then") && !reads_as_text("card-options")
    );
    assert!(!reads_as_text("{}: {e}") && !reads_as_text("state.aws.yaml"));
}
