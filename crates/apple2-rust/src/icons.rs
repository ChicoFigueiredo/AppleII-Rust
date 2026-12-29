//! Interface icons: one-colour SVG drawings (`assets/ui/toolbar/*.svg`, embedded here; see
//! `assets/ui/README.md`), rasterised once per pixel size with `resvg` and cached as egui textures.
//! They are white and take their colour from `Image::tint`; only the LEDs carry their own.

use egui::{ColorImage, Context, Id, Image, TextureHandle, TextureOptions, Vec2};
use resvg::{tiny_skia, usvg};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Declares [`Icon`] from (variant, file stem) pairs.
macro_rules! icons {
    ($($variant:ident => $file:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($variant,)*
        }

        impl Icon {
            pub const ALL: &'static [Icon] = &[$(Icon::$variant,)*];

            /// File stem under `assets/ui/toolbar/`.
            pub fn name(self) -> &'static str {
                match self {
                    $(Icon::$variant => $file,)*
                }
            }

            pub fn svg(self) -> &'static [u8] {
                match self {
                    $(Icon::$variant => include_bytes!(concat!(
                        "../../../assets/ui/toolbar/",
                        $file,
                        ".svg"
                    )),)*
                }
            }
        }
    };
}

icons! {
    Machines => "machines",
    Help => "help",
    Run => "run",
    RunPravets => "run-pravets",
    RunTk3000 => "run-tk3000",
    RunBase64a => "run-base64a",
    Drive1 => "drive1",
    Drive2 => "drive2",
    DriveSwap => "drive-swap",
    Fullscreen => "fullscreen",
    Debug => "debug",
    Setup => "setup",
    SaveState => "save-state",
    LoadState => "load-state",
    Printer => "printer",
    LedOff => "led-off",
    LedRead => "led-read",
    LedWrite => "led-write",
    LedProtected => "led-protected",
    CapsOff => "caps-off",
    CapsOn => "caps-on",
    CapsOnLat => "caps-on-lat",
    CapsOnP8 => "caps-on-p8",
    PageConfiguration => "page-configuration",
    PageInput => "page-input",
    PageSound => "page-sound",
    PageSlots => "page-slots",
    PageAdvanced => "page-advanced",
    PrintSavePdf => "print-save-pdf",
    PrintSaveRaw => "print-save-raw",
    PrintFinish => "print-finish",
    PrintCancel => "print-cancel",
    PrintReprint => "print-reprint",
    PrintDelete => "print-delete",
    NavFirst => "nav-first",
    NavPrev => "nav-prev",
    NavNext => "nav-next",
    NavLast => "nav-last",
    ZoomIn => "zoom-in",
    ZoomOut => "zoom-out",
    FitWidth => "fit-width",
    DlgWarning => "dlg-warning",
    DlgError => "dlg-error",
    DlgInfo => "dlg-info",
    DlgQuestion => "dlg-question",
    Eject => "eject",
    Lock => "lock",
    Folder => "folder",
}

impl Icon {
    /// AppleWin's RUN button bitmap per machine model (`Win32Frame::CreateGdiObjects`);
    /// `model` is the `Model` Debug name used by `EmuStatus`.
    pub fn run_for_model(model: &str) -> Icon {
        match model {
            "Pravets82" | "Pravets8M" | "Pravets8A" => Icon::RunPravets,
            "Tk3000e" => Icon::RunTk3000,
            "Base64A" => Icon::RunBase64a,
            _ => Icon::Run,
        }
    }

    /// The lamps bring their own colours; every other icon is white, to be tinted.
    pub fn is_lamp(self) -> bool {
        use Icon::{LedOff, LedProtected, LedRead, LedWrite};
        matches!(self, LedOff | LedRead | LedWrite | LedProtected)
    }

    /// Caps Lock indicator bitmap (`DrawStatusArea`): Pravets uses the "C" (P8) pair; the other
    /// models the "a"/"A" pair. `None` on the Apple ][ family, which has no Caps Lock.
    pub fn caps_for_model(model: &str, on: bool) -> Option<Icon> {
        if !crate::overlay::model_has_caps_lock(model) {
            return None;
        }
        let p8 = matches!(model, "Pravets82" | "Pravets8M" | "Pravets8A");
        Some(match (p8, on) {
            (true, true) => Icon::CapsOnP8,
            (_, false) => Icon::CapsOff,
            (false, true) => Icon::CapsOn,
        })
    }
}

/// Rasterises `svg` to a `px` x `px` image (premultiplied RGBA8). The viewBox is square for
/// every shipped icon. `None` if the SVG does not parse.
pub fn rasterize(svg: &[u8], px: u32) -> Option<ColorImage> {
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).ok()?;
    let mut pm = tiny_skia::Pixmap::new(px, px)?;
    let size = tree.size();
    let tf = tiny_skia::Transform::from_scale(px as f32 / size.width(), px as f32 / size.height());
    resvg::render(&tree, tf, &mut pm.as_mut());
    Some(ColorImage::from_rgba_premultiplied(
        [px as usize, px as usize],
        pm.data(),
    ))
}

/// Textures per (icon, pixel size); a new scale (`pixels_per_point`) rasterises afresh.
#[derive(Default)]
struct IconCache {
    textures: HashMap<(Icon, u32), TextureHandle>,
}

impl IconCache {
    /// Texture of `icon` for a `points` x `points` square at the context's current scale.
    fn get(&mut self, ctx: &Context, icon: Icon, points: f32) -> Option<&TextureHandle> {
        let px = (points * ctx.pixels_per_point()).round().max(8.0) as u32;
        if let std::collections::hash_map::Entry::Vacant(e) = self.textures.entry((icon, px)) {
            let img = rasterize(icon.svg(), px)?;
            e.insert(ctx.load_texture(
                format!("icon-{}-{px}", icon.name()),
                img,
                TextureOptions::LINEAR,
            ));
        }
        self.textures.get(&(icon, px))
    }
}

/// `icon` as a white image of `points` x `points`, from the cache kept in `ctx`.
pub fn image(ctx: &Context, icon: Icon, points: f32) -> Option<Image<'static>> {
    let cache = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<IconCache>>>(Id::NULL)
            .clone()
    });
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    let texture = cache.get(ctx, icon, points)?;
    Some(Image::new((texture.id(), Vec2::splat(points))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_and_caps_variants_follow_the_model() {
        assert_eq!(Icon::run_for_model("Apple2eEnhanced"), Icon::Run);
        assert_eq!(Icon::run_for_model("Pravets8M"), Icon::RunPravets);
        assert_eq!(Icon::run_for_model("Tk3000e"), Icon::RunTk3000);
        assert_eq!(Icon::run_for_model("Base64A"), Icon::RunBase64a);
        assert_eq!(Icon::caps_for_model("Apple2Plus", true), None);
        assert_eq!(Icon::caps_for_model("Apple2e", true), Some(Icon::CapsOn));
        assert_eq!(Icon::caps_for_model("Apple2e", false), Some(Icon::CapsOff));
        assert_eq!(
            Icon::caps_for_model("Pravets82", true),
            Some(Icon::CapsOnP8)
        );
    }
}
