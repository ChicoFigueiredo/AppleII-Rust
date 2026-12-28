//! The LX-310 profile's PDF must stay byte for byte what it was before the JX-80 profile existed
//! (issue #111). The expected values were produced by the code of the commit before it.

use apple2_printer::engine::PrinterEngine;
use apple2_printer::lx310::{Lx310, Lx310Config};
use apple2_printer::paper::{InkColor, Paper, PaperKind, RenderOptions, Ribbon};
use apple2_printer::pdf::{export, PageSelection, PdfMeta};

/// Text with attributes, frame characters, bit-image graphics and the colour command (ignored and
/// reported by the LX-310).
fn stream() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"\x1bEBOLD\x1bF \x1b-\x01under\x1b-\x00 \x1bGtwice\x1bH\r\n");
    b.extend_from_slice(b"\xda\xc4\xbf\r\n\xb3 \xb3\r\n\xc0\xc4\xd9\r\n");
    b.extend_from_slice(b"\x1br\x01magenta\x1br\x04yellow\x1br\x09bad\r\n");
    b.extend_from_slice(b"\x1bL\x20\x00");
    b.extend((0u8..32).map(|i| 0x80 | i));
    b.extend_from_slice(b"\r\n\x0cpage two\r\n");
    b
}

fn fnv64(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn lx310_pdf_and_diagnostics_are_unchanged() {
    let cases = [
        (PaperKind::GreenBar, Ribbon::New, InkColor::Black),
        (PaperKind::BlueBar, Ribbon::Worn, InkColor::Blue),
        (PaperKind::A4, Ribbon::New, InkColor::Purple),
    ];
    let mut got = Vec::new();
    for (paper, ribbon, ink) in cases {
        let options = RenderOptions {
            paper: Paper::preset(paper),
            ribbon,
            ink,
            ..RenderOptions::default()
        };
        let mut lx = Lx310::new(Lx310Config::default());
        lx.begin(options);
        lx.feed(0, &stream());
        lx.finish();
        let meta = PdfMeta {
            app_version: "test".into(),
            cover: true,
            ..PdfMeta::default()
        };
        let pdf = export(lx.document(), &options, &meta, &PageSelection::All);
        let diags: String = lx
            .document()
            .diagnostics
            .iter()
            .map(|d| format!("{}|{:02X?}|{}\n", d.offset, d.bytes, d.message))
            .collect();
        got.push((pdf.len(), fnv64(&pdf), fnv64(diags.as_bytes())));
    }
    assert_eq!(got, EXPECTED, "{got:#x?}");
}

const EXPECTED: [(usize, u64, u64); 3] = [
    (0x322b, 0x926d_9aad_d75a_7771, 0xeab5_ee02_f061_9336),
    (0x34d8, 0x136a_ad42_eb08_47ba, 0xeab5_ee02_f061_9336),
    (0x219a, 0x661a_236c_caf4_18d9, 0xeab5_ee02_f061_9336),
];
