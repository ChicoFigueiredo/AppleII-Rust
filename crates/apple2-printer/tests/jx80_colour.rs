//! The JX-80 profile (issue #111): colour of ESC r on every dot, and the colour PDF.

use apple2_printer::color::{self, Primary};
use apple2_printer::document::PageDocument;
use apple2_printer::engine::PrinterEngine;
use apple2_printer::lx310::{Lx310, Lx310Config};
use apple2_printer::paper::{InkColor, PrinterModel, RenderOptions, Ribbon};
use apple2_printer::pdf::{export, PageSelection, PdfMeta};
use std::io::Read;

fn options(model: PrinterModel) -> RenderOptions {
    RenderOptions {
        model,
        ..RenderOptions::default()
    }
}

fn print_chunked(model: PrinterModel, data: &[u8], chunk: usize) -> PageDocument {
    let mut p = Lx310::new(Lx310Config::default());
    p.begin(options(model));
    let mut off = 0;
    for c in data.chunks(chunk) {
        p.feed(off, c);
        off += c.len() as u64;
    }
    p.finish();
    p.document().clone()
}

fn print(data: &[u8]) -> PageDocument {
    print_chunked(PrinterModel::Jx80, data, usize::MAX)
}

fn inks(doc: &PageDocument) -> Vec<u8> {
    let mut v: Vec<u8> = doc
        .pages
        .iter()
        .flat_map(|p| p.dots.iter().map(|d| d.ink))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

#[test]
fn every_colour_index_reaches_the_dots() {
    for n in 0..=6u8 {
        // text, underline and graphics
        let data = [0x1B, b'r', n, 0x1B, b'-', 1, b'A', 0x1B, b'K', 1, 0, 0xFF];
        let doc = print(&data);
        assert_eq!(inks(&doc), [n]);
        assert!(doc.diagnostics.is_empty(), "{:?}", doc.diagnostics);
    }
}

#[test]
fn reset_and_a_new_job_return_to_black() {
    assert_eq!(inks(&print(b"\x1br\x02\x1b@A")), [0]);
    let mut p = Lx310::new(Lx310Config::default());
    p.begin(options(PrinterModel::Jx80));
    p.feed(0, b"\x1br\x05A");
    p.begin(options(PrinterModel::Jx80));
    p.feed(0, b"A");
    p.finish();
    assert_eq!(inks(p.document()), [0]);
}

#[test]
fn an_invalid_colour_is_reported_and_the_colour_kept() {
    // 7 and ASCII '1' are outside the manual's 0..=6.
    for bad in [7u8, b'1', 0xFF] {
        let doc = print(&[0x1B, b'r', 1, 0x1B, b'r', bad, b'A']);
        assert_eq!(inks(&doc), [1], "{bad}");
        assert_eq!(doc.diagnostics.len(), 1);
        assert_eq!(doc.diagnostics[0].offset, 3);
        assert_eq!(doc.diagnostics[0].bytes, [0x1B, b'r', bad]);
    }
}

#[test]
fn the_lx310_still_ignores_and_reports_the_command() {
    let doc = print_chunked(PrinterModel::Lx310, b"A\x1br\x04B", usize::MAX);
    assert_eq!(inks(&doc), [0]);
    let d = &doc.diagnostics[0];
    assert_eq!((d.offset, d.bytes.as_slice()), (1, &[0x1B, b'r', 4][..]));
    assert_eq!(
        d.message,
        "comando ESC/P reconhecido, sem suporte neste perfil"
    );
}

#[test]
fn any_split_of_the_stream_gives_the_same_document() {
    let data = b"\x1br\x01ab\x1br\x09\x1br\x04cd\r\n\x1br\x02\x1bL\x04\x00\x80\x40\x20\x10\x1b@e";
    for model in [PrinterModel::Lx310, PrinterModel::Jx80] {
        let whole = print_chunked(model, data, usize::MAX);
        for chunk in 1..data.len() {
            assert_eq!(print_chunked(model, data, chunk), whole, "chunk {chunk}");
        }
    }
}

#[test]
fn a_frame_stroke_does_not_join_two_colours() {
    let dots = |second: u8| {
        let doc = print(&[0x1B, b'r', 1, 0xB3, b'\r', b'\n', 0x1B, b'r', second, 0xB3]);
        doc.pages[0].dots.len()
    };
    assert!(dots(2) < dots(1), "{} {}", dots(2), dots(1));
}

#[test]
fn the_primaries_of_each_index() {
    use Primary::{Black, Cyan, Magenta, Yellow};
    let expected: [&[Primary]; 7] = [
        &[Black],
        &[Magenta],
        &[Cyan],
        &[Magenta, Cyan],
        &[Yellow],
        &[Yellow, Magenta],
        &[Yellow, Cyan],
    ];
    for (i, want) in expected.iter().enumerate() {
        assert_eq!(color::primaries(i as u8), *want);
    }
}

/// The inflated page content streams of a PDF.
fn contents(pdf: &[u8]) -> String {
    let find = |from: usize, pat: &[u8]| {
        pdf[from..]
            .windows(pat.len())
            .position(|w| w == pat)
            .map(|p| p + from)
    };
    let mut out = String::new();
    let mut at = 0;
    while let Some(s) = find(at, b">>\nstream\n") {
        let start = s + 10;
        let end = find(start, b"\nendstream").expect("endstream");
        let mut text = String::new();
        if flate2::read::ZlibDecoder::new(&pdf[start..end])
            .read_to_string(&mut text)
            .is_ok()
        {
            out.push_str(&text);
        }
        at = end;
    }
    out
}

#[test]
fn the_colour_pdf_multiplies_one_pass_per_primary_in_y_m_c_k_order() {
    // green (yellow + cyan), violet (magenta + cyan), black
    let doc = print(b"\x1br\x06G\x1br\x03V\x1br\x00K");
    let opts = options(PrinterModel::Jx80);
    let meta = PdfMeta::default();
    let pdf = export(&doc, &opts, &meta, &PageSelection::All);
    let raw = String::from_utf8_lossy(&pdf);
    assert!(raw.contains("/Mul << /BM /Multiply >>"));
    assert!(raw.contains("/Group << /S /Transparency /CS /DeviceRGB >>"));
    let body = contents(&pdf);
    assert!(body.contains("/Mul gs"));
    let strokes: Vec<usize> = Primary::ALL
        .iter()
        .map(|p| {
            let [r, g, b] = p.rgb().map(|v| {
                let s = format!("{:.4}", f64::from(v) / 255.0);
                s.trim_end_matches('0').trim_end_matches('.').to_string()
            });
            body.find(&format!("{r} {g} {b} RG"))
                .unwrap_or_else(|| panic!("{p:?} pass missing: {r} {g} {b}"))
        })
        .collect();
    assert!(strokes.windows(2).all(|w| w[0] < w[1]), "{strokes:?}");
    // deterministic, and the ribbon colour of the options is ignored
    let blue = RenderOptions {
        ink: InkColor::Blue,
        ..opts
    };
    assert_eq!(export(&doc, &blue, &meta, &PageSelection::All), pdf);
    // a worn ribbon still varies the strength
    let worn = RenderOptions {
        ribbon: Ribbon::Worn,
        ..opts
    };
    let body = contents(&export(&doc, &worn, &meta, &PageSelection::All));
    assert!(body.contains("/A0 gs") || body.contains("/A7 gs"));
}

#[test]
fn a_manifest_without_the_model_is_an_lx310_job() {
    let new = serde_json::to_value(options(PrinterModel::Jx80)).unwrap();
    assert_eq!(new["model"], "Jx80");
    let mut old = new.clone();
    old.as_object_mut().unwrap().remove("model");
    let back: RenderOptions = serde_json::from_value(old).unwrap();
    assert_eq!(back.model, PrinterModel::Lx310);
    assert_eq!(PrinterModel::default().name(), "Epson LX-310");
}
