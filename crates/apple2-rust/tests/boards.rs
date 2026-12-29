//! Drawings of the motherboards and cards (`assets/ui/boards`): every file is plain SVG in the
//! colours of the theme, every card of the catalogue has one, and all of them render in both
//! themes. Set `BOARDS_OUT=<dir>` to also save `placa-mae.png` and `placas.png`.

use apple2_config::CardType;
use apple2_rust_shell::boards::{
    board_svg, card_art, card_size, card_svg, rasterize, themed, Motherboard, Spot, ARTS, FIXED,
    THEMED,
};
use egui::ColorImage;
use image::{imageops, Rgba, RgbaImage};
use std::path::PathBuf;

const FORBIDDEN: [&str; 14] = [
    "<style",
    "class=",
    "<animate",
    "<set ",
    "<foreignobject",
    "<image",
    "<text",
    "<tspan",
    "href",
    "@import",
    "url(",
    "<script",
    "<filter",
    "<mask",
];
const WINDOW: [[u8; 3]; 2] = [[0xEE, 0xE8, 0xDA], [0x24, 0x21, 0x1D]];

fn over(img: &ColorImage, bg: [u8; 3]) -> RgbaImage {
    let mut out = RgbaImage::new(img.size[0] as u32, img.size[1] as u32);
    for (i, p) in img.pixels.iter().enumerate() {
        let inv = 255 - p.a() as u32;
        let c = |s: u8, b: u8| (s as u32 + b as u32 * inv / 255).min(255) as u8;
        out.put_pixel(
            (i % img.size[0]) as u32,
            (i / img.size[0]) as u32,
            Rgba([c(p.r(), bg[0]), c(p.g(), bg[1]), c(p.b(), bg[2]), 255]),
        );
    }
    out
}

fn colours(svg: &str) -> Vec<&str> {
    svg.match_indices('#')
        .filter_map(|(i, _)| svg.get(i..i + 7))
        .filter(|c| c[1..].bytes().all(|b| b.is_ascii_hexdigit()))
        .collect()
}

#[test]
fn every_drawing_is_plain_svg_in_the_colours_of_the_theme() {
    let total: usize = ARTS.iter().map(|a| a.1.len()).sum();
    assert!(total < 200 * 1024, "the drawings add {total} bytes");
    for (name, svg) in ARTS {
        assert!(svg.len() < 24 * 1024, "{name} is {} bytes", svg.len());
        let lower = svg.to_lowercase();
        for f in FORBIDDEN {
            assert!(!lower.contains(f), "{name} uses forbidden `{f}`");
        }
        assert!(svg.contains(r#"<g id="art">"#) && svg.contains(r#"<g id="text">"#));
        for c in colours(svg) {
            let known = FIXED.contains(&c) || THEMED.iter().any(|t| t.0 == c);
            assert!(known, "{name}: {c} is not a colour of the drawings");
        }
        let light = themed(svg, false);
        for (dark, _) in THEMED {
            assert!(
                !light.contains(dark),
                "{name}: {dark} stays in the light theme"
            );
        }
    }
}

#[test]
fn every_card_of_the_catalogue_renders_in_both_themes() {
    let out: Option<PathBuf> = std::env::var_os("BOARDS_OUT").map(PathBuf::from);
    if let Some(o) = &out {
        std::fs::create_dir_all(o).unwrap();
    }
    let cards: Vec<CardType> = apple2_cardkit::all()
        .map(|m| CardType::from_id(m.id))
        .chain([CardType::Module("a-card-of-tomorrow")])
        .collect();
    // 100% and 200% of the size on screen
    let (cell, columns) = ([330u32, 150], 4u32);
    let rows = (cards.len() as u32).div_ceil(columns);
    let mut sheet = RgbaImage::new(columns * cell[0] * 2, rows * cell[1]);
    for (n, &ty) in cards.iter().enumerate() {
        let units = card_size(ty);
        for (dark, bg) in [(false, WINDOW[0]), (true, WINDOW[1])] {
            for scale in [0.4f32, 0.8, 0.085] {
                let px = [
                    (units.x * scale).round() as u32,
                    (units.y * scale).round() as u32,
                ];
                let img = rasterize(&card_svg(ty, dark), px)
                    .unwrap_or_else(|| panic!("{} does not parse", card_art(ty)));
                assert_eq!(img.size, [px[0] as usize, px[1] as usize]);
                let inked = img.pixels.iter().filter(|p| p.a() > 0).count();
                assert!(inked * 4 > img.pixels.len(), "{} is empty", card_art(ty));
                if scale == 0.4 {
                    let x = (n as u32 % columns + columns * dark as u32) * cell[0];
                    let y = n as u32 / columns * cell[1];
                    let tile =
                        RgbaImage::from_pixel(cell[0], cell[1], Rgba([bg[0], bg[1], bg[2], 255]));
                    imageops::replace(&mut sheet, &tile, x as i64, y as i64);
                    imageops::replace(&mut sheet, &over(&img, bg), x as i64 + 8, y as i64 + 8);
                }
            }
        }
    }
    if let Some(o) = &out {
        sheet.save(o.join("placas.png")).unwrap();
    }
}

#[test]
fn both_motherboards_render_bare_and_full_in_both_themes() {
    let out: Option<PathBuf> = std::env::var_os("BOARDS_OUT").map(PathBuf::from);
    let ii = [
        (Spot::Slot(0), CardType::LanguageCard),
        (Spot::Slot(1), CardType::GenericPrinter),
        (Spot::Slot(2), CardType::Module("themill")),
        (Spot::Slot(4), CardType::MockingboardC),
        (Spot::Slot(6), CardType::Disk2),
    ];
    let iie = [
        (Spot::Slot(1), CardType::GenericPrinter),
        (Spot::Slot(2), CardType::Ssc),
        (Spot::Slot(4), CardType::MockingboardC),
        (Spot::Slot(5), CardType::Module("ad8088")),
        (Spot::Slot(6), CardType::Disk2),
        (Spot::Slot(7), CardType::MouseInterface),
        (Spot::Aux, CardType::Extended80Col),
    ];
    let scale = 0.72; // 200% of the size on screen
    let mut sheet = RgbaImage::new(4 * 720, 2 * 1060);
    for (row, (dark, bg)) in [(true, WINDOW[1]), (false, WINDOW[0])]
        .into_iter()
        .enumerate()
    {
        let tile = RgbaImage::from_pixel(4 * 720, 1060, Rgba([bg[0], bg[1], bg[2], 255]));
        imageops::replace(&mut sheet, &tile, 0, row as i64 * 1060);
        let boards: [(Motherboard, &[(Spot, CardType)]); 4] = [
            (Motherboard::II, &[]),
            (Motherboard::II, &ii),
            (Motherboard::IIe, &[]),
            (Motherboard::IIe, &iie),
        ];
        for (column, (mb, cards)) in boards.into_iter().enumerate() {
            let units = mb.size();
            let px = [
                (units.x * scale).round() as u32,
                (units.y * scale).round() as u32,
            ];
            let img = rasterize(&board_svg(mb, cards, column == 3, dark), px).unwrap();
            let filled = img.pixels.iter().filter(|p| p.a() == 255).count();
            assert!(filled * 10 > img.pixels.len() * 9, "{mb:?} has holes");
            let at = (column as i64 * 720 + 10, row as i64 * 1060 + 10);
            imageops::replace(&mut sheet, &over(&img, bg), at.0, at.1);
        }
    }
    if let Some(o) = &out {
        std::fs::create_dir_all(o).unwrap();
        sheet.save(o.join("placa-mae.png")).unwrap();
    }
}
