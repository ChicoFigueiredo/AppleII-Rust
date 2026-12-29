//! Acceptance of the PCPI Appli-Card with period CP/M programs (#119): the STARCPM disk in drive
//! 1, a program disk in drive 2 and the Generic Printer in slot 1. Each program saves to disk,
//! reads the file back and prints it.
//!
//! The disks are third-party software, not versioned: `applicard/STARCPM.DSK`,
//! `cpm/CPM_Apple_CPM.dsk` (MBASIC) and `cpm/CPM_DBase2.dsk` under
//! `target/conformance-cache/cpu-cards/`. They are read into memory and never written back.
//! Without them the test ends as BLOCKED, without failing. Use `--release`.

mod printer_aceite_common;

use apple2_cards::AppliCard;
use apple2_core::text_screen::{decode_char, row_address, COLS, ROWS};
use apple2_core::{Machine, Model};
use apple2_printer::capture::{CloseReason, Transport};
use apple2_storage::disk2::Disk2Card;
use apple2_storage::image::DiskImage;
use printer_aceite_common::*;
use std::path::PathBuf;

/// The 80-column screen (aux and main memory interleaved), trailing blanks removed.
fn screen(m: &Machine) -> Vec<String> {
    if !m.board().video.col80 {
        return apple2_core::text_screen::text_screen(m);
    }
    let alt = m.board().video.altcharset;
    (0..ROWS)
        .map(|r| {
            let base = row_address(r);
            let code = |a| decode_char(a, true, alt);
            let line: String = (0..COLS as u16)
                .flat_map(|c| [code(m.peek_aux(base + c)), code(m.peek_main(base + c))])
                .collect();
            line.trim_end().to_string()
        })
        .collect()
}

/// Boots STARCPM with `program` in drive 2 and logs drive B; `None` (BLOCKED) without the disks.
fn boot(program: &str) -> Option<Rig> {
    let cache =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/conformance-cache/cpu-cards");
    let mut drive = Disk2Card::new();
    for (i, name) in ["applicard/STARCPM.DSK", program].iter().enumerate() {
        let Ok(bytes) = std::fs::read(cache.join(name)) else {
            eprintln!("BLOCKED: disco ausente: {}", cache.join(name).display());
            return None;
        };
        drive.insert_disk(
            i,
            DiskImage::from_bytes(&format!("drive{i}.dsk"), bytes).unwrap(),
        );
    }
    let mut r = Rig::with_cards(Model::Apple2eEnhanced, Transport::Auto, |m| {
        assert!(m.insert_card(5, Box::new(AppliCard::new())));
        assert!(m.insert_card(6, Box::new(drive)));
    });
    r.machine.power_cycle();
    wait(&mut r, "A>");
    step(&mut r, "B:", "B>");
    Some(r)
}

/// Runs until the last non-blank line of the screen ends with `end`.
fn wait(r: &mut Rig, end: &str) {
    for _ in 0..600 {
        r.frames(10);
        let lines = screen(&r.machine);
        if lines
            .iter()
            .rfind(|l| !l.trim_end().is_empty())
            .is_some_and(|l| l.trim_end().ends_with(end))
        {
            r.frames(30);
            return;
        }
    }
    panic!("never {end:?}:\n{}", screen(&r.machine).join("\n"));
}

/// Types a line one key at a time (CP/M programs drop keys that arrive in bursts) and waits.
fn step(r: &mut Rig, line: &str, end: &str) {
    for ch in line.chars().chain(['\r']) {
        while !r.machine.paste(&ch.to_string()) {
            r.frames(1);
        }
        r.frames(14);
    }
    r.frames(60);
    wait(r, end);
}

fn printed(r: &mut Rig) -> String {
    r.run_until_closed(1500);
    assert_eq!(close_reasons(&r.events), vec![CloseReason::Idle]);
    String::from_utf8(r.raw()).unwrap()
}

#[test]
fn mbasic_saves_loads_and_prints() {
    let Some(mut r) = boot("cpm/CPM_Apple_CPM.dsk") else {
        return;
    };
    step(&mut r, "MBASIC", "Ok");
    for line in ["10 FOR I=1 TO 3", "20 LPRINT \"APPLI-CARD\";I*7", "30 NEXT"] {
        step(&mut r, line, line);
    }
    step(&mut r, "SAVE \"PROVA\",A", "Ok");
    step(&mut r, "NEW", "Ok");
    step(&mut r, "LOAD \"PROVA\"", "Ok");
    step(&mut r, "RUN", "Ok");
    assert_eq!(
        printed(&mut r),
        "APPLI-CARD 7 \r\nAPPLI-CARD 14 \r\nAPPLI-CARD 21 \r\n"
    );
}

#[test]
fn dbase_ii_creates_reopens_and_prints() {
    let Some(mut r) = boot("cpm/CPM_DBase2.dsk") else {
        return;
    };
    // The shipped disk is full; free space in memory only.
    for file in ["DBASEII.DOC", "ZIP.COM", "INSTALL.COM"] {
        step(&mut r, &format!("ERA {file}"), "B>");
    }
    step(&mut r, "DBASE", "NONE  :");
    step(&mut r, "", ".");
    step(&mut r, "CREATE NOMES", "001");
    step(&mut r, "NOME,C,12", "002");
    step(&mut r, "IDADE,N,3", "003");
    step(&mut r, "", "INPUT DATA NOW?");
    for key in ["Y", "MARIA", "041", "JOAO", "007", ""] {
        // The data-entry form is full screen: give it time instead of waiting for a prompt.
        for ch in key.chars().chain(match key {
            "MARIA" | "JOAO" | "" => Some('\r'),
            _ => None,
        }) {
            while !r.machine.paste(&ch.to_string()) {
                r.frames(1);
            }
            r.frames(14);
        }
        r.frames(400);
    }
    step(&mut r, "QUIT", "B>");
    step(&mut r, "DBASE", "NONE  :");
    step(&mut r, "", ".");
    step(&mut r, "USE NOMES", ".");
    step(&mut r, "SET PRINT ON", ".");
    step(&mut r, "LIST", ".");
    step(&mut r, "SET PRINT OFF", ".");
    let text = printed(&mut r);
    for row in ["00001  MARIA          41", "00002  JOAO            7"] {
        assert!(text.contains(row), "{text:?}");
    }
}
