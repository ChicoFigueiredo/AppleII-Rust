//! The binary's informational flags must print and exit, never open a window.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn run_with_timeout(args: &[&str]) -> (i32, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_apple2-rust"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn apple2-rust");
    let t0 = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            let out = child.wait_with_output().unwrap();
            return (
                status.code().unwrap_or(-1),
                String::from_utf8_lossy(&out.stdout).into_owned(),
            );
        }
        if t0.elapsed() > Duration::from_secs(20) {
            let _ = child.kill();
            panic!("apple2-rust {args:?} did not exit (hang)");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn help_prints_usage_and_exits() {
    for flag in ["--help", "-h", "-help", "-?"] {
        let (code, out) = run_with_timeout(&[flag]);
        assert_eq!(code, 0, "{flag}");
        assert!(out.contains("Usage: apple2-rust"), "{flag}: {out}");
    }
}

/// #107: on Windows release builds only `apple2-rust` is a GUI-subsystem program; its console
/// twin (shipped as `apple2-rust.com`) is not.
#[cfg(windows)]
#[test]
fn only_the_gui_binary_uses_the_windows_subsystem() {
    const GUI: u16 = 2;
    const CONSOLE: u16 = 3;
    let subsystem = |exe: &str| {
        let b = std::fs::read(exe).unwrap();
        let pe = u32::from_le_bytes(b[0x3C..0x40].try_into().unwrap()) as usize;
        assert_eq!(&b[pe..pe + 4], b"PE\0\0", "{exe}");
        u16::from_le_bytes(b[pe + 0x5C..pe + 0x5E].try_into().unwrap())
    };
    let gui = if cfg!(debug_assertions) { CONSOLE } else { GUI };
    assert_eq!(subsystem(env!("CARGO_BIN_EXE_apple2-rust")), gui);
    assert_eq!(
        subsystem(env!("CARGO_BIN_EXE_apple2-rust-console")),
        CONSOLE
    );
}

/// #107: cmd's `>` reaches the console binary (it never reached the GUI one).
#[cfg(windows)]
#[test]
fn cmd_redirection_reaches_the_console_binary() {
    use std::os::windows::process::CommandExt;
    let out = std::env::temp_dir().join(format!("apple2-rust-help-{}.txt", std::process::id()));
    let status = Command::new("cmd")
        .raw_arg(format!(
            "/d /c \"\"{}\" --help > \"{}\"\"",
            env!("CARGO_BIN_EXE_apple2-rust-console"),
            out.display()
        ))
        .status()
        .unwrap();
    let text = std::fs::read_to_string(&out).unwrap_or_default();
    let _ = std::fs::remove_file(&out);
    assert!(status.success());
    assert!(text.contains("Usage: apple2-rust"), "{text:?}");
}

#[test]
fn a_closed_stdout_pipe_ends_quietly_without_a_panic() {
    // `apple2-rust --help | head -1`: the reader goes away before the output is written (#108).
    for args in [
        &["--help"][..],
        &["--version"],
        &["--headless-frames", "1", "--dump-text"],
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_apple2-rust"))
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn apple2-rust");
        drop(child.stdout.take());
        let out = child.wait_with_output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!err.contains("panicked"), "{args:?}: {err}");
        assert_eq!(out.status.code(), Some(0), "{args:?}: {err}");
    }
}

#[test]
fn bad_rom_options_exit_with_the_applewin_message_and_no_window() {
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_apple2-rust"))
            .args(args)
            .output()
            .expect("spawn apple2-rust");
        (
            o.status.code(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    };
    let (code, err) = run(&["-rom", "/nonexistent/x.rom"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("Failed to load custom rom (not found or not exactly 12KiB or 16KiB)"));
    let (code, err) = run(&["-f8rom", "/nonexistent/f8.rom"]);
    assert_eq!(code, Some(1));
    assert!(err.contains("Failed to load custom F8 rom (not found or not exactly 2KiB)"));
}

#[test]
fn version_prints_and_exits() {
    for flag in ["--version", "-version", "-V"] {
        let (code, out) = run_with_timeout(&[flag]);
        assert_eq!(code, 0, "{flag}");
        assert!(out.contains("apple2-rust"), "{flag}: {out}");
    }
}

/// Every flag the parser and the shell match must be in `--help`. The flags are read from the
/// sources, so that there is no second list to keep up to date.
#[test]
fn help_lists_every_flag() {
    let parser = include_str!("../../apple2-config/src/cmdline.rs");
    let start = parser.find("pub fn parse<").unwrap();
    let end = parser.find("fn implicit_fullscreen").unwrap();
    let shell = include_str!("../src/main.rs");
    let help = apple2_config::cmdline::HELP;
    // whole flags only: "-h" must not be found inside "-h1"
    let listed = |flag: &str| {
        help.match_indices(flag).any(|(i, _)| {
            let next = help[i + flag.len()..].chars().next();
            flag.ends_with('=') || !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
        })
    };
    let mut missing = Vec::new();
    for src in [&parser[start..end], shell] {
        // the odd pieces of a split on quotes are the string literals
        for lit in src.split('"').skip(1).step_by(2) {
            // "-s" and "-no-joystick" are prefixes: the parser reads a slot / device after them
            if !lit.starts_with('-') || lit.contains(' ') || ["-s", "-no-joystick"].contains(&lit) {
                continue;
            }
            // "-alt-enter=open-apple-enter" is listed as "-alt-enter=<a|open-apple-enter>"
            let ok = listed(lit)
                || lit.split_once('=').is_some_and(|(flag, value)| {
                    !value.is_empty() && listed(&format!("{flag}=")) && help.contains(value)
                });
            if !ok {
                missing.push(lit);
            }
        }
    }
    assert!(missing.is_empty(), "not in --help: {missing:?}");
}
