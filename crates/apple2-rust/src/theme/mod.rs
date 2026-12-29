//! The look of the whole interface, "Painel Frontal" (docs/ui/guia-visual.md): every colour,
//! distance, radius and font size of docs/ui/tokens.toml lives here and reaches egui through
//! [`install`]. The parts the screens share (dialogs, buttons, form rows, sections...) are in
//! [`widgets`].

pub mod widgets;

use apple2_config::settings::ThemeChoice;
use egui::style::{Selection, WidgetVisuals, Widgets};
use egui::{
    Color32, Context, CornerRadius, FontFamily, FontId, Margin, Shadow, Stroke, Style, TextStyle,
    Theme, ThemePreference, Vec2, Visuals,
};

/// Colours of one theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Toolbar and status bar.
    pub rail: Color32,
    /// Windows, dialogs and panels.
    pub window: Color32,
    /// Fields, buttons and alternate table rows.
    pub field: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    /// Divisions, decorative.
    pub border: Color32,
    /// Outline of a control.
    pub border_strong: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_disabled: Color32,
    /// Focus, selection, the main button and links.
    pub accent: Color32,
    pub on_accent: Color32,
    pub accent_soft: Color32,
    pub warn: Color32,
    pub warn_soft: Color32,
    pub error: Color32,
    pub error_soft: Color32,
    pub on_error: Color32,
    /// Behind a modal dialog.
    pub scrim: Color32,
    pub shadow: Color32,
}

const fn rgb(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// `rgb` at `alpha`, premultiplied as egui wants it.
const fn rgba(v: u32, alpha: u8) -> Color32 {
    const fn mul(c: u32, a: u8) -> u8 {
        ((c & 0xFF) * a as u32 / 255) as u8
    }
    Color32::from_rgba_premultiplied(
        mul(v >> 16, alpha),
        mul(v >> 8, alpha),
        mul(v, alpha),
        alpha,
    )
}

pub const DARK: Palette = Palette {
    rail: rgb(0x1B1917),
    window: rgb(0x24211D),
    field: rgb(0x2F2B26),
    hover: rgb(0x3A352F),
    pressed: rgb(0x1F1C19),
    border: rgb(0x4D463D),
    border_strong: rgb(0x857B6C),
    text: rgb(0xEDE6D8),
    text_muted: rgb(0xB9B0A1),
    text_disabled: rgb(0x7D7568),
    accent: rgb(0x5FD98A),
    on_accent: rgb(0x0E1A12),
    accent_soft: rgb(0x24402F),
    warn: rgb(0xF2B544),
    warn_soft: rgb(0x40331A),
    error: rgb(0xFF6B5E),
    error_soft: rgb(0x47231F),
    on_error: rgb(0x1F0907),
    scrim: rgba(0x000000, 0xA6),
    shadow: rgba(0x000000, 0x80),
};

pub const LIGHT: Palette = Palette {
    rail: rgb(0xD8CFBB),
    window: rgb(0xEEE8DA),
    field: rgb(0xFBF8F1),
    hover: rgb(0xE3DBC9),
    pressed: rgb(0xCFC5AF),
    border: rgb(0xB3A891),
    border_strong: rgb(0x857A64),
    text: rgb(0x27221C),
    text_muted: rgb(0x5A5145),
    text_disabled: rgb(0x8A8071),
    accent: rgb(0x165C33),
    on_accent: rgb(0xFFFFFF),
    accent_soft: rgb(0xCFE3D0),
    warn: rgb(0x774900),
    warn_soft: rgb(0xF3E2B8),
    error: rgb(0xA3211A),
    error_soft: rgb(0xF4D5CF),
    on_error: rgb(0xFFFFFF),
    scrim: rgba(0x27221C, 0x73),
    shadow: rgba(0x27221C, 0x40),
};

/// Colours that are the same in both themes: the keys of the toolbar and the lamps.
pub mod fixed {
    use super::rgb;
    use egui::Color32;

    /// Around the Apple II screen.
    pub const SCREEN_SURROUND: Color32 = Color32::BLACK;
    pub const KEY: Color32 = rgb(0x3A2E27);
    pub const KEY_HOVER: Color32 = rgb(0x4A3B32);
    pub const KEY_PRESSED: Color32 = rgb(0x2A211C);
    pub const KEY_EDGE: Color32 = rgb(0x7A6959);
    pub const KEY_LEGEND: Color32 = rgb(0xF4EEE2);
    pub const KEY_LEGEND_DIM: Color32 = rgb(0xC9BBA9);
    pub const LAMP_OFF: Color32 = rgb(0x6E655A);
    pub const LAMP_GREEN: Color32 = rgb(0x5FD98A);
    pub const LAMP_AMBER: Color32 = rgb(0xF2B544);
    pub const LAMP_RED: Color32 = rgb(0xFF6B5E);
}

/// The colours in force.
pub fn palette(visuals: &Visuals) -> &'static Palette {
    if visuals.dark_mode {
        &DARK
    } else {
        &LIGHT
    }
}

/// Distances, in points.
pub mod space {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
}

pub mod radius {
    pub const KEY: u8 = 5;
    pub const CONTROL: u8 = 4;
    pub const WINDOW: u8 = 8;
    pub const BADGE: u8 = 3;
}

/// Font sizes, in points. Ubuntu Light and Hack, the two fonts egui embeds.
pub mod font {
    pub const TITLE: f32 = 18.0;
    pub const HEADING: f32 = 15.0;
    pub const BODY: f32 = 14.0;
    pub const SMALL: f32 = 12.0;
    /// Section labels: capitals, monospaced.
    pub const LABEL: f32 = 11.0;
    /// Values that come from the machine, monospaced.
    pub const DATA: f32 = 13.0;
    /// "F1" on a key of the toolbar.
    pub const KEY: f32 = 10.0;
    /// What a key of the toolbar does.
    pub const NAME: f32 = 12.0;
}

/// Sizes of the parts, in points.
pub mod size {
    use egui::Vec2;

    pub const RAIL_WIDTH: f32 = 84.0;
    pub const KEY: Vec2 = Vec2::new(72.0, 50.0);
    pub const KEY_COMPACT: Vec2 = Vec2::new(72.0, 26.0);
    pub const KEY_ICON_COMPACT: f32 = 20.0;
    /// Between keys and between groups when the keys are compact.
    pub const KEY_GAP_COMPACT: [f32; 2] = [2.0, 4.0];
    pub const KEY_ICON: f32 = 24.0;
    pub const KEY_GAP: f32 = 4.0;
    pub const KEY_GROUP_GAP: f32 = 12.0;
    /// When the named keys do not fit with [`KEY_GROUP_GAP`].
    pub const KEY_GROUP_GAP_TIGHT: f32 = 8.0;
    /// Gap and group gap of compact keys in a very short window.
    pub const KEY_GAP_TIGHT: [f32; 2] = [1.0, 2.0];
    pub const LAMP: f32 = 10.0;
    pub const STATUS_HEIGHT: f32 = 26.0;
    pub const CONTROL_HEIGHT: f32 = 28.0;
    pub const SMALL_ICON: f32 = 16.0;
    pub const NAV_WIDTH: f32 = 168.0;
    pub const NAV_ITEM_HEIGHT: f32 = 32.0;
    pub const DIALOG_SM: f32 = 400.0;
    pub const DIALOG_MD: f32 = 480.0;
    pub const SETTINGS: Vec2 = Vec2::new(760.0, 540.0);
    pub const HELP: Vec2 = Vec2::new(860.0, 560.0);
    pub const DIALOG_ICON: f32 = 24.0;
}

const FOCUS: f32 = 2.0;
const HOVER_SECONDS: f32 = 0.08;

/// Puts both themes into `ctx`; [`choose`] says which one is used.
pub fn install(ctx: &Context) {
    ctx.set_style_of(Theme::Dark, style(&DARK, true));
    ctx.set_style_of(Theme::Light, style(&LIGHT, false));
}

/// The "Theme" option of the Configuration page.
pub fn choose(ctx: &Context, choice: ThemeChoice) {
    ctx.set_theme(match choice {
        ThemeChoice::System => ThemePreference::System,
        ThemeChoice::Light => ThemePreference::Light,
        ThemeChoice::Dark => ThemePreference::Dark,
    });
}

fn style(p: &Palette, dark: bool) -> Style {
    let mut s = Style {
        visuals: visuals(p, dark),
        animation_time: HOVER_SECONDS,
        text_styles: [
            (TextStyle::Small, font::SMALL, FontFamily::Proportional),
            (TextStyle::Body, font::BODY, FontFamily::Proportional),
            (TextStyle::Button, font::BODY, FontFamily::Proportional),
            (TextStyle::Heading, font::HEADING, FontFamily::Proportional),
            (TextStyle::Monospace, font::DATA, FontFamily::Monospace),
        ]
        .into_iter()
        .map(|(style, size, family)| (style, FontId::new(size, family)))
        .collect(),
        ..Default::default()
    };
    let sp = &mut s.spacing;
    sp.item_spacing = Vec2::splat(space::SM);
    sp.button_padding = Vec2::new(space::MD, 5.0);
    sp.interact_size.y = size::CONTROL_HEIGHT;
    sp.window_margin = Margin::same(space::LG as i8);
    sp.menu_margin = Margin::same(space::XS as i8);
    sp.icon_width = 16.0;
    sp.icon_width_inner = 8.0;
    sp.icon_spacing = space::SM;
    sp.combo_width = 160.0;
    sp.slider_width = 180.0;
    sp.slider_rail_height = 4.0;
    s
}

fn visuals(p: &Palette, dark: bool) -> Visuals {
    let state = |fill: Color32, border: Stroke, text: Color32| WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: border,
        corner_radius: CornerRadius::same(radius::CONTROL),
        fg_stroke: Stroke::new(1.0_f32, text),
        expansion: 0.0,
    };
    let outline = Stroke::new(1.0_f32, p.border_strong);
    let base = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    Visuals {
        widgets: Widgets {
            noninteractive: state(p.window, Stroke::new(1.0_f32, p.border), p.text),
            inactive: state(p.field, outline, p.text),
            hovered: state(p.hover, outline, p.text),
            // pressed, and also where the keyboard is
            active: state(p.pressed, Stroke::new(FOCUS, p.accent), p.text),
            open: state(p.hover, outline, p.text),
        },
        selection: Selection {
            bg_fill: p.accent_soft,
            stroke: Stroke::new(1.0_f32, p.accent),
        },
        hyperlink_color: p.accent,
        faint_bg_color: p.field,
        extreme_bg_color: p.field,
        code_bg_color: p.field,
        warn_fg_color: p.warn,
        error_fg_color: p.error,
        window_corner_radius: CornerRadius::same(radius::WINDOW),
        window_shadow: Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: p.shadow,
        },
        popup_shadow: Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: p.shadow,
        },
        window_fill: p.window,
        window_stroke: Stroke::new(1.0_f32, p.border),
        menu_corner_radius: CornerRadius::same(radius::CONTROL),
        panel_fill: p.window,
        slider_trailing_fill: true,
        clip_rect_margin: 0.0,
        ..base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKENS: &str = include_str!("../../../../docs/ui/tokens.toml");

    fn hex(s: &str) -> Color32 {
        let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap();
        if s.len() == 9 {
            rgba(v >> 8, v as u8)
        } else {
            rgb(v)
        }
    }

    #[test]
    fn the_constants_are_the_tokens() {
        let t: toml::Table = TOKENS.parse().unwrap();
        for (name, p) in [("dark", DARK), ("light", LIGHT)] {
            let t = &t[name];
            for (key, c) in [
                ("rail", p.rail),
                ("window", p.window),
                ("field", p.field),
                ("hover", p.hover),
                ("pressed", p.pressed),
                ("border", p.border),
                ("border_strong", p.border_strong),
                ("text", p.text),
                ("text_muted", p.text_muted),
                ("text_disabled", p.text_disabled),
                ("accent", p.accent),
                ("on_accent", p.on_accent),
                ("accent_soft", p.accent_soft),
                ("warn", p.warn),
                ("warn_soft", p.warn_soft),
                ("error", p.error),
                ("error_soft", p.error_soft),
                ("on_error", p.on_error),
                ("scrim", p.scrim),
                ("shadow", p.shadow),
            ] {
                assert_eq!(hex(t[key].as_str().unwrap()), c, "{name}.{key}");
            }
        }
        for (key, c) in [
            ("screen_surround", fixed::SCREEN_SURROUND),
            ("key", fixed::KEY),
            ("key_hover", fixed::KEY_HOVER),
            ("key_pressed", fixed::KEY_PRESSED),
            ("key_edge", fixed::KEY_EDGE),
            ("key_legend", fixed::KEY_LEGEND),
            ("key_legend_dim", fixed::KEY_LEGEND_DIM),
            ("lamp_off", fixed::LAMP_OFF),
            ("lamp_green", fixed::LAMP_GREEN),
            ("lamp_amber", fixed::LAMP_AMBER),
            ("lamp_red", fixed::LAMP_RED),
        ] {
            assert_eq!(hex(t["fixed"][key].as_str().unwrap()), c, "fixed.{key}");
        }
        for (key, v) in [
            ("title", font::TITLE),
            ("heading", font::HEADING),
            ("body", font::BODY),
            ("small", font::SMALL),
            ("label", font::LABEL),
            ("data", font::DATA),
            ("key", font::KEY),
            ("name", font::NAME),
        ] {
            assert_eq!(
                t["font"]["size"][key].as_float(),
                Some(f64::from(v)),
                "{key}"
            );
        }
        for (key, v) in [
            ("rail_width", size::RAIL_WIDTH),
            ("key_icon", size::KEY_ICON),
            ("key_icon_compact", size::KEY_ICON_COMPACT),
            ("key_gap", size::KEY_GAP),
            ("key_group_gap", size::KEY_GROUP_GAP),
            ("lamp", size::LAMP),
            ("status_height", size::STATUS_HEIGHT),
            ("control_height", size::CONTROL_HEIGHT),
        ] {
            assert_eq!(t["size"][key].as_float(), Some(f64::from(v)), "{key}");
        }
    }

    #[test]
    fn the_names_of_the_keys_fit_in_both_languages() {
        let ctx = egui::Context::default();
        install(&ctx);
        let _ = ctx.run(Default::default(), |ctx| {
            for name in [
                "Drive 1",
                "Swap",
                "Debug",
                "Config",
                "Save state",
                "Load state",
                "Printer",
                "Ajuda",
                "Tela cheia",
                "Depurar",
                "Config.",
                "Carregar",
                "Impressora",
            ] {
                let id = egui::FontId::proportional(font::NAME);
                let g = ctx.fonts(|f| f.layout_no_wrap(name.into(), id, Color32::WHITE));
                assert!(g.size().x <= size::KEY.x - 6.0, "{name}: {:?}", g.size());
            }
        });
    }

    /// WCAG 2 contrast ratio.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let lum = |c: Color32| {
            let l = egui::Rgba::from(c);
            0.2126 * l.r() + 0.7152 * l.g() + 0.0722 * l.b()
        };
        let (a, b) = (lum(a), lum(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_is_readable_on_every_background() {
        for p in [DARK, LIGHT] {
            for (fg, bg) in [
                (p.text, p.pressed),
                (p.text, p.hover),
                (p.text, p.warn_soft),
                (p.text, p.error_soft),
                (p.on_accent, p.accent),
                (p.on_error, p.error),
                (p.accent, p.accent_soft),
                (fixed::KEY_LEGEND, fixed::KEY_HOVER),
                (fixed::KEY_LEGEND_DIM, fixed::KEY_HOVER),
            ] {
                let c = contrast(fg, bg);
                assert!(c >= 4.5, "{fg:?} on {bg:?}: {c:.2}");
            }
            for bg in [p.rail, p.window, p.field] {
                for fg in [p.text, p.text_muted, p.accent, p.warn, p.error] {
                    let c = contrast(fg, bg);
                    assert!(c >= 4.5, "{fg:?} on {bg:?}: {c:.2}");
                }
            }
        }
    }

    #[test]
    fn both_themes_are_installed_and_chosen() {
        let ctx = Context::default();
        install(&ctx);
        for (choice, theme, p) in [
            (ThemeChoice::Dark, Theme::Dark, DARK),
            (ThemeChoice::Light, Theme::Light, LIGHT),
        ] {
            choose(&ctx, choice);
            assert_eq!(ctx.theme(), theme);
            assert_eq!(*palette(&ctx.style().visuals), p);
            assert_eq!(ctx.style().visuals.window_fill, p.window);
        }
    }
}
