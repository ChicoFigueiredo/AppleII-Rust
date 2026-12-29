//! Drawings of the motherboards and of the cards (`assets/ui/boards/*.svg`, written by
//! `tools/placas/desenhar.py`; see `assets/ui/boards/README.md`). One unit is a hundredth of an
//! inch. A motherboard is put together with the cards seated in its slots, rasterised once per
//! pixel size and theme with `resvg`, and kept as an egui texture.

use apple2_config::CardType;
use apple2_core::Model;
use egui::{
    pos2, vec2, ColorImage, Context, Id, Rect, TextureHandle, TextureId, TextureOptions, Vec2,
};
use resvg::{tiny_skia, usvg};
use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::fmt::Write;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

/// Points per unit at most: a motherboard, and a card on its own.
pub const BOARD_SCALE: f32 = 0.36;
pub const CARD_SCALE: f32 = 0.4;
/// A seated card is seen from above and a little from the right, where its components face:
/// units across per unit of height.
const LEAN: f32 = 0.24;
/// Textures kept before the cache starts over.
const CACHE: usize = 160;

/// Colours that change with the theme: (dark, light). The drawings are written in the dark ones.
pub const THEMED: [(&str, &str); 4] = [
    ("#24402F", "#CFE3D0"), // motherboard: accent_soft
    ("#39764F", "#98BBA1"), // card: accent_soft with a third of accent
    ("#EDE6D8", "#27221C"), // silkscreen and traces: text
    ("#857B6C", "#857A64"), // outline: border_strong
];
/// Colours of both themes, as the keys and lamps: chips, pins, contacts, switches.
pub const FIXED: [&str; 9] = [
    "#15120F", "#7A6959", "#F4EEE2", "#C9BBA9", "#F2B544", "#FF6B5E", "#6E655A", "#3A2E27",
    "#5FD98A",
];

macro_rules! arts {
    ($($name:literal,)*) => {
        /// (file stem, SVG) of every drawing.
        pub const ARTS: &[(&str, &str)] = &[
            $(($name, include_str!(concat!("../../../assets/ui/boards/", $name, ".svg"))),)*
        ];
    };
}

arts! {
    "motherboard-ii",
    "motherboard-iie",
    "card-empty",
    "card-onboard",
    "card-generic",
    "card-diskii",
    "card-hdc",
    "card-parallel",
    "card-mouse",
    "card-languagecard",
    "card-saturn",
    "card-ssc",
    "card-fourplay",
    "card-snesmax",
    "card-mockingboard",
    "card-phasor",
    "card-sam",
    "card-uthernet",
    "card-uthernet2",
    "card-vidhd",
    "card-z80",
    "card-std80",
    "card-ext80",
    "card-rw3",
    "card-clock",
    "card-echo",
    "card-megaaudio",
    "card-sdmusic",
    "card-breakpointcard",
    "card-themill",
    "card-applicard",
    "card-ad8088",
}

/// The drawing every card without one of its own gets.
pub const GENERIC: &str = "card-generic";

/// File stem of the drawing of `ty`: its own, its family's, or the generic card.
pub fn card_art(ty: CardType) -> &'static str {
    match ty.name() {
        "empty" => "card-empty",
        // the //e has it on the motherboard
        "languagecard-iie" => "card-onboard",
        id => ARTS
            .iter()
            .map(|a| a.0)
            .find(|name| name.strip_prefix("card-") == Some(id))
            .unwrap_or(GENERIC),
    }
}

/// A place a card goes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spot {
    Slot(usize),
    Aux,
}

/// The two motherboards drawn; a clone gets the one of its closest relative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Motherboard {
    /// Apple ][ and ][ Plus: slots 0 to 7.
    II,
    /// Apple //e: slots 1 to 7 and the auxiliary one.
    IIe,
}

impl Motherboard {
    pub fn of(model: Model) -> Motherboard {
        if model.is_apple2() {
            Motherboard::II
        } else {
            Motherboard::IIe
        }
    }

    fn art(self) -> &'static str {
        match self {
            Motherboard::II => "motherboard-ii",
            Motherboard::IIe => "motherboard-iie",
        }
    }

    /// Width and depth in units; the back of the computer is at the top.
    pub fn size(self) -> Vec2 {
        piece(self.art()).size
    }

    /// Its places, from left to right: the order they are drawn in, each over the one before.
    pub fn spots(self) -> Vec<Spot> {
        match self {
            Motherboard::II => (0..8).map(Spot::Slot).collect(),
            Motherboard::IIe => {
                let mut v: Vec<Spot> = (1..8).map(Spot::Slot).collect();
                v.insert(3, Spot::Aux); // between slots 3 and 4, further to the front
                v
            }
        }
    }

    /// Distance between two slots.
    pub fn pitch(self) -> f32 {
        match self {
            Motherboard::II => 80.0,
            Motherboard::IIe => 78.0,
        }
    }

    /// The edge connector of `spot` seen from above; `None` when the board has no such place.
    pub fn connector(self, spot: Spot) -> Option<Rect> {
        let (x, y, length) = match (self, spot) {
            (Motherboard::II, Spot::Slot(n @ 0..=7)) => (152.0 + 80.0 * n as f32, 70.0, 290.0),
            (Motherboard::IIe, Spot::Slot(n @ 1..=7)) => {
                (196.0 + 78.0 * (n - 1) as f32, 79.0, 280.0)
            }
            (Motherboard::IIe, Spot::Aux) => (391.0, 400.0, 310.0),
            _ => return None,
        };
        Some(Rect::from_min_size(pos2(x - 12.0, y), vec2(24.0, length)))
    }

    /// Where the card `ty` shows when seated in `spot`: it leans to the left of its connector.
    /// `None` for an empty place and for what is not a card to plug in.
    pub fn seat(self, spot: Spot, ty: CardType) -> Option<Rect> {
        let (card, at) = self.seated(spot, ty)?;
        let [e, f] = at;
        Some(Rect::from_min_max(
            pos2(e + LEAN * 6.0, f - (card.size.x - 8.0)),
            pos2(e + LEAN * card.base, f - 8.0),
        ))
    }

    /// The drawing of `ty` and the translation that seats it in `spot`.
    fn seated(self, spot: Spot, ty: CardType) -> Option<(Piece, [f32; 2])> {
        let connector = self.connector(spot)?;
        let card = piece(card_art(ty));
        if ty == CardType::Empty || card.tab == 0.0 {
            return None;
        }
        let c = connector.center();
        Some((card, [c.x - card.base * LEAN, c.y + card.tab]))
    }

    /// The whole picture: the board with `cards` seated; `cmos` names the processor of a //e.
    fn svg(self, cards: &[(Spot, CardType)], cmos: bool) -> String {
        let board = piece(self.art());
        let mut s = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}">"#,
            board.size.x, board.size.y
        );
        s += board.group("art");
        s += board.group("text");
        s += board.group(if cmos { "cpu-65c02" } else { "cpu-6502" });
        for spot in self.spots() {
            let Some(&(_, ty)) = cards.iter().find(|c| c.0 == spot) else {
                continue;
            };
            if let Some((card, [e, f])) = self.seated(spot, ty) {
                // the card's length goes down the screen and its height to the left; no letters,
                // which would not be read at this size, and no comb, which is inside the slot
                let _ = write!(
                    s,
                    r#"<g transform="matrix(0 -1 {LEAN} 0 {e} {f})">{}</g>"#,
                    card.group("art")
                );
            }
        }
        s + "</svg>"
    }
}

/// One drawing, taken apart.
#[derive(Clone, Copy)]
struct Piece {
    svg: &'static str,
    size: Vec2,
    /// Middle of the comb along the card; 0 when there is no comb.
    tab: f32,
    /// Where the body ends and the comb starts.
    base: f32,
}

impl Piece {
    /// What is inside `<g id="...">`; empty when the drawing has no such group.
    fn group(&self, id: &str) -> &'static str {
        let open = format!(r#"<g id="{id}">"#);
        let Some(start) = self.svg.find(&open).map(|i| i + open.len()) else {
            return "";
        };
        let rest = &self.svg[start..];
        &rest[..rest.find("</g>").unwrap_or(0)]
    }
}

fn number(svg: &str, name: &str) -> Option<f32> {
    let start = svg.find(&format!(r#"{name}=""#))? + name.len() + 2;
    let rest = &svg[start..];
    rest[..rest.find('"')?].parse().ok()
}

fn piece(name: &str) -> Piece {
    let svg = ARTS.iter().find(|a| a.0 == name).map_or(ARTS[0].1, |a| a.1);
    let size = svg
        .split_once(r#"viewBox="0 0 "#)
        .and_then(|(_, rest)| {
            let mut n = rest[..rest.find('"')?].split(' ').map(str::parse::<f32>);
            Some(vec2(n.next()?.ok()?, n.next()?.ok()?))
        })
        .unwrap_or(vec2(100.0, 100.0));
    Piece {
        svg,
        size,
        tab: number(svg, "data-tab").unwrap_or(0.0),
        base: number(svg, "data-base").unwrap_or(0.0),
    }
}

/// `svg` in the colours of the theme.
pub fn themed(svg: &str, dark: bool) -> Cow<'_, str> {
    if dark {
        return Cow::Borrowed(svg);
    }
    let mut s = svg.to_string();
    for (from, to) in THEMED {
        s = s.replace(from, to);
    }
    Cow::Owned(s)
}

/// Rasterises `svg` to `px` (premultiplied RGBA8). `None` if it does not parse.
pub fn rasterize(svg: &str, px: [u32; 2]) -> Option<ColorImage> {
    let tree = usvg::Tree::from_data(svg.as_bytes(), &usvg::Options::default()).ok()?;
    let mut pm = tiny_skia::Pixmap::new(px[0], px[1])?;
    let size = tree.size();
    let tf =
        tiny_skia::Transform::from_scale(px[0] as f32 / size.width(), px[1] as f32 / size.height());
    resvg::render(&tree, tf, &mut pm.as_mut());
    Some(ColorImage::from_rgba_premultiplied(
        [px[0] as usize, px[1] as usize],
        pm.data(),
    ))
}

/// The card `ty` on its own, components to the front, in the colours of `dark`.
pub fn card_svg(ty: CardType, dark: bool) -> String {
    let card = piece(card_art(ty));
    themed(card.svg, dark).into_owned()
}

/// The motherboard with `cards` seated, in the colours of `dark`.
pub fn board_svg(mb: Motherboard, cards: &[(Spot, CardType)], cmos: bool, dark: bool) -> String {
    themed(&mb.svg(cards, cmos), dark).into_owned()
}

/// Size in units of the drawing of `ty` on its own.
pub fn card_size(ty: CardType) -> Vec2 {
    piece(card_art(ty)).size
}

/// Textures per (what is drawn, pixel size).
#[derive(Default)]
struct Cache {
    textures: HashMap<(u64, [u32; 2]), TextureHandle>,
}

/// A drawing of `units` at `scale` points per unit: the texture and its size in points, which is
/// a whole number of pixels. `svg` is asked for only when the texture is not there yet.
fn texture(
    ctx: &Context,
    what: impl Hash,
    units: Vec2,
    scale: f32,
    svg: impl FnOnce(bool) -> String,
) -> Option<(TextureId, Vec2)> {
    let ppp = ctx.pixels_per_point();
    let dark = ctx.style().visuals.dark_mode;
    let px = [
        (units.x * scale * ppp).round().max(1.0) as u32,
        (units.y * scale * ppp).round().max(1.0) as u32,
    ];
    let mut hasher = DefaultHasher::new();
    (what, dark).hash(&mut hasher);
    let key = (hasher.finish(), px);
    let cache = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<Cache>>>(Id::NULL)
            .clone()
    });
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    if !cache.textures.contains_key(&key) {
        if cache.textures.len() >= CACHE {
            cache.textures.clear();
        }
        let image = rasterize(&svg(dark), px)?;
        let name = format!("board-{:x}-{}x{}", key.0, px[0], px[1]);
        cache
            .textures
            .insert(key, ctx.load_texture(name, image, TextureOptions::LINEAR));
    }
    let size = vec2(px[0] as f32, px[1] as f32) / ppp;
    cache.textures.get(&key).map(|t| (t.id(), size))
}

/// The card `ty` on its own at `scale` points per unit.
pub fn card(ctx: &Context, ty: CardType, scale: f32) -> Option<(TextureId, Vec2)> {
    let art = card_art(ty);
    texture(ctx, ("card", art), piece(art).size, scale, |dark| {
        card_svg(ty, dark)
    })
}

/// The motherboard `mb` with `cards` seated at `scale` points per unit.
pub fn board(
    ctx: &Context,
    mb: Motherboard,
    cards: &[(Spot, CardType)],
    cmos: bool,
    scale: f32,
) -> Option<(TextureId, Vec2)> {
    // two cards with the same drawing make the same picture
    let seated: Vec<(Spot, &str)> = cards
        .iter()
        .filter(|c| mb.seated(c.0, c.1).is_some())
        .map(|c| (c.0, card_art(c.1)))
        .collect();
    texture(ctx, ("board", mb, seated, cmos), mb.size(), scale, |dark| {
        board_svg(mb, cards, cmos, dark)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_card_of_the_catalogue_has_a_drawing() {
        for m in apple2_cardkit::all() {
            let art = card_art(CardType::from_id(m.id));
            assert!(ARTS.iter().any(|a| a.0 == art), "{}: {art}", m.id);
            // today's cards have their own or their family's; the generic is for new ones
            assert_ne!(art, GENERIC, "{} fell to the generic drawing", m.id);
        }
        assert_eq!(card_art(CardType::Module("a-card-of-tomorrow")), GENERIC);
        assert_eq!(card_art(CardType::Empty), "card-empty");
    }

    #[test]
    fn clones_get_the_board_of_their_relative() {
        use Model::*;
        for m in [
            Apple2,
            Apple2Plus,
            Apple2JPlus,
            Pravets82,
            Pravets8M,
            Base64A,
        ] {
            assert_eq!(Motherboard::of(m), Motherboard::II, "{m:?}");
        }
        for m in [Apple2e, Apple2eEnhanced, Pravets8A, Tk3000e] {
            assert_eq!(Motherboard::of(m), Motherboard::IIe, "{m:?}");
        }
    }

    #[test]
    fn the_boards_have_the_slots_of_their_model() {
        let ii = Motherboard::II;
        assert_eq!(ii.spots(), (0..8).map(Spot::Slot).collect::<Vec<_>>());
        assert!(ii.connector(Spot::Aux).is_none());
        let iie = Motherboard::IIe;
        assert!(iie.connector(Spot::Slot(0)).is_none());
        assert_eq!(iie.spots().len(), 8);
        for mb in [ii, iie] {
            let whole = Rect::from_min_size(pos2(0.0, 0.0), mb.size());
            let mut last = f32::MIN;
            for spot in mb.spots() {
                let c = mb.connector(spot).unwrap();
                assert!(whole.contains_rect(c), "{mb:?} {spot:?}");
                assert!(c.center().x > last, "{mb:?} {spot:?} is not to the right");
                last = c.center().x;
                // the longest card stays on the board and leaves the next connector in sight
                for ty in [CardType::Phasor, CardType::RamWorksIII] {
                    let seat = mb.seat(spot, ty).unwrap();
                    assert!(whole.contains_rect(seat), "{mb:?} {spot:?} {seat:?}");
                    assert!(seat.width() <= mb.pitch() - 12.0);
                    assert!((seat.right() - c.center().x).abs() < 0.01);
                }
            }
            assert!(mb.seat(Spot::Slot(1), CardType::Empty).is_none());
        }
    }

    #[test]
    fn a_seated_card_changes_the_picture_and_only_its_side() {
        let mb = Motherboard::IIe;
        let bare = board_svg(mb, &[], false, true);
        let with = board_svg(mb, &[(Spot::Slot(4), CardType::MockingboardC)], false, true);
        assert!(with.len() > bare.len() && with.contains("matrix(0 -1"));
        assert_ne!(bare, board_svg(mb, &[], true, true), "the 65C02 is named");
        let px = [485, 591];
        let (a, b) = (rasterize(&bare, px).unwrap(), rasterize(&with, px).unwrap());
        let seat = mb.seat(Spot::Slot(4), CardType::MockingboardC).unwrap();
        let mut changed = 0;
        for (i, (p, q)) in a.pixels.iter().zip(&b.pixels).enumerate() {
            if p != q {
                changed += 1;
                let at = pos2((i % 485) as f32 * 2.0, (i / 485) as f32 * 2.0);
                assert!(seat.expand(6.0).contains(at), "{at:?} outside {seat:?}");
            }
        }
        assert!(changed > 2000, "{changed}");
    }
}
