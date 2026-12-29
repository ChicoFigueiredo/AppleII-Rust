//! The parts every screen is made of (docs/ui/guia-visual.md, sections 4, 5 and 8).

use super::{fixed, font, palette, radius, size, space, Palette};
use crate::icons::{self, Icon};
use egui::{
    pos2, vec2, Align, Align2, Area, Button, Checkbox, Color32, Context, FontId, Frame, Id, Key,
    Label, Layout, Margin, Modal, Modifiers, Order, RadioButton, Rect, Response, RichText,
    ScrollArea, Sense, Slider, Stroke, StrokeKind, TextEdit, TextStyle, Ui, Vec2,
};

const BUTTON_MIN_WIDTH: f32 = 76.0;
const BAR: f32 = 3.0;
const TITLE_HEIGHT: f32 = 48.0;
const FOOTER_HEIGHT: f32 = 56.0;
/// Label column of a [`form_row`].
pub const LABEL_WIDTH: f32 = 130.0;

fn colors(ui: &Ui) -> &'static Palette {
    palette(ui.visuals())
}

// ---- controls --------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    /// The one action the window is for; answers Enter.
    Primary,
    Secondary,
    /// Loses data: outlined in red.
    Destructive,
    /// The main button of a question about losing data.
    DestructivePrimary,
}

pub fn button(ui: &mut Ui, kind: ButtonKind, label: &str) -> Response {
    let p = colors(ui);
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        let (fill, text) = match kind {
            ButtonKind::Primary => (Some(p.accent), p.on_accent),
            ButtonKind::DestructivePrimary => (Some(p.error), p.on_error),
            ButtonKind::Secondary => (None, p.text),
            ButtonKind::Destructive => (None, p.error),
        };
        for (state, shade) in [
            (&mut w.inactive, 1.0),
            (&mut w.hovered, 1.08),
            (&mut w.active, 0.92),
        ] {
            state.fg_stroke.color = text;
            if let Some(fill) = fill {
                state.weak_bg_fill = scaled(fill, shade);
                state.bg_stroke = Stroke::NONE;
            } else if kind == ButtonKind::Destructive {
                state.bg_stroke.color = p.error;
            }
        }
        let min = vec2(BUTTON_MIN_WIDTH, size::CONTROL_HEIGHT);
        let r = ui.add(Button::new(label).min_size(min));
        focus_ring(ui, &r);
        r
    })
    .inner
}

fn scaled(c: Color32, k: f32) -> Color32 {
    let f = |v: u8| (f32::from(v) * k).min(255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

fn button_width(ui: &Ui, label: &str) -> f32 {
    let font = TextStyle::Button.resolve(ui.style());
    let text = ui.fonts(|f| {
        f.layout_no_wrap(label.to_string(), font, Color32::WHITE)
            .size()
            .x
    });
    (text + 2.0 * ui.spacing().button_padding.x).max(BUTTON_MIN_WIDTH)
}

/// A button with one of the 16-point icons and, unless empty, a label.
pub fn icon_button(ui: &mut Ui, icon: Icon, label: &str) -> Response {
    let color = if ui.is_enabled() {
        colors(ui).text
    } else {
        colors(ui).text_disabled
    };
    let image = icons::image(ui.ctx(), icon, size::SMALL_ICON).map(|i| i.tint(color));
    let text = (!label.is_empty()).then(|| label.into());
    let min = Vec2::splat(size::CONTROL_HEIGHT);
    let r = ui
        .scope(|ui| {
            if label.is_empty() {
                ui.spacing_mut().button_padding.x = 5.0;
            }
            ui.add(Button::opt_image_and_text(image, text).min_size(min))
        })
        .inner;
    focus_ring(ui, &r);
    r
}

/// Outline of the widget the keyboard acts on.
fn focus_ring(ui: &Ui, r: &Response) {
    if r.has_focus() {
        ring(ui, r.rect.expand(2.0));
    }
}

/// Marks `rect` as what the next key, or the file being dragged, goes to.
pub fn ring(ui: &Ui, rect: Rect) {
    ui.painter().rect_stroke(
        rect,
        radius::CONTROL + 2,
        Stroke::new(2.0_f32, colors(ui).accent),
        StrokeKind::Outside,
    );
}

/// Runs `add` with a marked check box or radio button painted in the accent colour.
fn marked<R>(ui: &mut Ui, on: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = colors(ui);
    ui.scope(|ui| {
        if on {
            let w = &mut ui.visuals_mut().widgets;
            for state in [&mut w.inactive, &mut w.hovered, &mut w.active] {
                state.bg_fill = p.accent;
                state.bg_stroke = Stroke::NONE;
                state.fg_stroke = Stroke::new(2.0_f32, p.on_accent);
            }
        }
        add(ui)
    })
    .inner
}

/// Keeps options on the same line from running into each other.
fn apart(ui: &mut Ui) {
    if ui.layout().is_horizontal() {
        ui.add_space(space::SM);
    }
}

pub fn checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    let text = RichText::new(label).color(colors(ui).text);
    let r = marked(ui, *value, |ui| ui.add(Checkbox::new(value, text)));
    focus_ring(ui, &r);
    apart(ui);
    r
}

pub fn radio<T: PartialEq>(ui: &mut Ui, value: &mut T, option: T, label: &str) -> Response {
    let on = *value == option;
    let text = RichText::new(label).color(colors(ui).text);
    let mut r = marked(ui, on, |ui| ui.add(RadioButton::new(on, text)));
    focus_ring(ui, &r);
    if r.clicked() && !on {
        *value = option;
        r.mark_changed();
    }
    apart(ui);
    r
}

/// A text field whose line is as tall as the buttons beside it.
pub fn field(edit: TextEdit<'_>) -> TextEdit<'_> {
    edit.margin(Margin::symmetric(space::SM as i8, 6))
}

pub fn slider(ui: &mut Ui, slider: Slider<'_>) -> Response {
    let p = colors(ui);
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.widgets.inactive.bg_fill = p.border_strong;
        v.selection.bg_fill = p.accent;
        // the knob is as big as the row, and the number has to line up with it
        ui.spacing_mut().interact_size.y = 20.0;
        ui.spacing_mut().button_padding.y = 1.5;
        ui.add(slider)
    })
    .inner
}

// ---- text ------------------------------------------------------------------------------------

/// A quiet remark.
pub fn hint(ui: &mut Ui, text: impl Into<String>) -> Response {
    let color = colors(ui).text_muted;
    ui.label(RichText::new(text).small().color(color))
}

/// Title of a page or panel.
pub fn heading(ui: &mut Ui, text: &str) -> Response {
    ui.label(RichText::new(text).heading())
}

/// Silk-screened caption: small spaced capitals.
pub fn caption(ui: &mut Ui, text: &str) -> Response {
    let color = colors(ui).text_muted;
    ui.add(
        Label::new(
            RichText::new(text.to_uppercase())
                .font(FontId::monospace(font::LABEL))
                .extra_letter_spacing(1.0)
                .color(color),
        )
        .extend(),
    )
}

/// A value that comes from the machine.
pub fn data(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.label(RichText::new(text).monospace())
}

/// The name of a key, drawn as one.
pub fn keycap(ui: &mut Ui, key: &str) -> Response {
    Frame::new()
        .fill(fixed::KEY)
        .stroke(Stroke::new(1.0_f32, fixed::KEY_EDGE))
        .corner_radius(radius::BADGE)
        .inner_margin(Margin::symmetric(5, 1))
        .show(ui, |ui| {
            let text = RichText::new(key).font(FontId::monospace(font::SMALL));
            ui.label(text.color(fixed::KEY_LEGEND));
        })
        .response
}

/// A short state that asks for attention.
pub fn badge(ui: &mut Ui, text: &str) -> Response {
    let color = colors(ui).warn;
    outlined(ui, text, color)
}

/// A short state, nothing special.
pub fn state(ui: &mut Ui, text: &str) -> Response {
    let color = colors(ui).text_muted;
    outlined(ui, text, color)
}

fn outlined(ui: &mut Ui, text: &str, color: Color32) -> Response {
    Frame::new()
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(radius::BADGE)
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            let text = RichText::new(text.to_uppercase())
                .font(FontId::monospace(font::LABEL))
                .extra_letter_spacing(1.0);
            ui.add(Label::new(text.color(color)).extend());
        })
        .response
}

// ---- layout ----------------------------------------------------------------------------------

/// A division across the available width.
pub fn line(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, colors(ui).border);
}

/// A captioned block of a dialog or page.
pub fn section<R>(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.add_space(space::XS);
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 16.0;
        caption(ui, title);
        line(ui);
    });
    let r = add(ui);
    ui.add_space(space::SM);
    r
}

/// `label` in a fixed column, then its controls.
pub fn form_row<R>(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let color = if ui.is_enabled() {
        colors(ui).text_muted
    } else {
        colors(ui).text_disabled
    };
    ui.horizontal(|ui| {
        let font = TextStyle::Body.resolve(ui.style());
        let galley = ui.fonts(|f| f.layout_no_wrap(label.to_string(), font, color));
        let width = galley.size().x.max(LABEL_WIDTH);
        let height = galley.size().y.max(ui.spacing().interact_size.y);
        let (r, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let at = Align2::LEFT_CENTER.anchor_size(r.left_center(), galley.size());
        ui.painter().galley(at.min, galley, color);
        add(ui)
    })
    .inner
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Info,
    /// Something the user asked for is done.
    Ok,
    Warning,
    Error,
}

impl Level {
    fn look(self, p: &Palette) -> (Icon, Color32, Color32) {
        match self {
            Level::Info => (Icon::DlgInfo, p.border_strong, p.field),
            Level::Ok => (Icon::DlgInfo, p.accent, p.accent_soft),
            Level::Warning => (Icon::DlgWarning, p.warn, p.warn_soft),
            Level::Error => (Icon::DlgError, p.error, p.error_soft),
        }
    }
}

/// A message the user should not miss.
pub fn notice(ui: &mut Ui, level: Level, text: &str) -> Response {
    let p = colors(ui);
    let (icon, color, fill) = level.look(p);
    let r = Frame::new()
        .fill(fill)
        .inner_margin(Margin::symmetric(space::MD as i8, space::SM as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                if let Some(i) = icons::image(ui.ctx(), icon, size::SMALL_ICON) {
                    ui.add(i.tint(if level == Level::Info { p.text } else { color }));
                }
                ui.add(Label::new(RichText::new(text).color(p.text)).wrap());
            });
        })
        .response;
    let bar = Rect::from_min_size(r.rect.min, vec2(BAR, r.rect.height()));
    ui.painter().rect_filled(bar, 0.0, color);
    r
}

/// Lines from the machine or the system that a question is about.
pub fn data_block(ui: &mut Ui, text: &str) {
    let p = colors(ui);
    let r = Frame::new()
        .fill(p.field)
        .inner_margin(Margin::symmetric(space::MD as i8, space::SM as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Label::new(RichText::new(text).monospace()).wrap());
        })
        .response;
    let bar = Rect::from_min_size(r.rect.min, vec2(BAR, r.rect.height()));
    ui.painter().rect_filled(bar, 0.0, p.warn);
}

/// A row of a list: an optional icon, the title and a quieter second line.
pub fn list_item(
    ui: &mut Ui,
    selected: bool,
    icon: Option<Icon>,
    title: &str,
    detail: &str,
) -> Response {
    let p = colors(ui);
    let mut height = size::NAV_ITEM_HEIGHT;
    if !detail.is_empty() {
        height += 14.0;
    }
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    r.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, title)
    });
    let painter = ui.painter_at(rect);
    let fill = if selected {
        p.accent_soft
    } else if r.is_pointer_button_down_on() {
        p.pressed
    } else if r.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    painter.rect_filled(rect, 0.0, fill);
    if selected {
        let bar = Rect::from_min_size(rect.min, vec2(BAR, rect.height()));
        painter.rect_filled(bar, 0.0, p.accent);
    }
    let color = if selected || r.hovered() {
        p.text
    } else {
        p.text_muted
    };
    let mut x = rect.left() + space::MD;
    if let Some((icon, i)) =
        icon.and_then(|i| Some((i, icons::image(ui.ctx(), i, size::SMALL_ICON)?)))
    {
        let side = Vec2::splat(size::SMALL_ICON);
        let at = pos2(x + side.x / 2.0, rect.center().y);
        let tint = match icon.is_lamp() {
            true => Color32::WHITE,
            false if selected => p.accent,
            false => color,
        };
        i.tint(tint).paint_at(ui, Rect::from_center_size(at, side));
        x += side.x + space::SM;
    }
    let row = |text: &str, y: f32, style: TextStyle, color: Color32| {
        let mut job = egui::text::LayoutJob::simple_singleline(
            text.to_string(),
            style.resolve(ui.style()),
            color,
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.right() - space::SM - x);
        let g = ui.fonts(|f| f.layout_job(job));
        painter.galley(pos2(x, y - g.size().y / 2.0), g, color);
    };
    if detail.is_empty() {
        row(title, rect.center().y, TextStyle::Body, color);
    } else {
        row(title, rect.top() + 15.0, TextStyle::Body, color);
        row(detail, rect.top() + 33.0, TextStyle::Small, p.text_muted);
    }
    if r.has_focus() {
        let ring = Stroke::new(2.0_f32, p.accent);
        painter.rect_stroke(rect, 0.0, ring, StrokeKind::Inside);
    }
    r
}

/// A line of a menu: icon, text and the shortcut that does the same.
pub fn menu_item(ui: &mut Ui, icon: Option<Icon>, text: &str, shortcut: &str) -> Response {
    let p = colors(ui);
    let enabled = ui.is_enabled();
    let size = vec2(ui.available_width(), size::CONTROL_HEIGHT);
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 0.0, p.hover);
    }
    if r.has_focus() {
        let ring = Stroke::new(2.0_f32, p.accent);
        ui.painter()
            .rect_stroke(rect, 0.0, ring, StrokeKind::Inside);
    }
    let (color, quiet) = if enabled {
        (p.text, p.text_muted)
    } else {
        (p.text_disabled, p.text_disabled)
    };
    let mut x = rect.left() + space::LG;
    if let Some(i) = icon.and_then(|i| icons::image(ui.ctx(), i, size::SMALL_ICON)) {
        let at = pos2(x + size::SMALL_ICON / 2.0, rect.center().y);
        let side = Vec2::splat(size::SMALL_ICON);
        i.tint(quiet).paint_at(ui, Rect::from_center_size(at, side));
    }
    x += size::SMALL_ICON + space::SM + 2.0;
    let painter = ui.painter_at(rect.shrink2(vec2(space::SM, 0.0)));
    let font = TextStyle::Body.resolve(ui.style());
    painter.text(
        pos2(x, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
    painter.text(
        rect.right_center() - vec2(space::LG, 0.0),
        Align2::RIGHT_CENTER,
        shortcut,
        FontId::monospace(font::LABEL),
        quiet,
    );
    r
}

/// Page selector: the chosen tab is underlined.
pub fn tab(ui: &mut Ui, selected: bool, text: &str) -> Response {
    let p = colors(ui);
    let color = if selected { p.text } else { p.text_muted };
    let font = TextStyle::Body.resolve(ui.style());
    let galley = ui.fonts(|f| f.layout_no_wrap(text.to_string(), font, color));
    let size = vec2(galley.size().x + 2.0 * space::MD, size::NAV_ITEM_HEIGHT);
    let (rect, r) = ui.allocate_exact_size(size, Sense::click());
    r.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, text)
    });
    if r.hovered() {
        ui.painter().rect_filled(rect, radius::CONTROL, p.hover);
    }
    let at = Align2::CENTER_CENTER.anchor_size(rect.center(), galley.size());
    ui.painter().galley(at.min, galley, color);
    if selected {
        let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - BAR), rect.max);
        ui.painter().rect_filled(bar, 0.0, p.accent);
    }
    focus_ring(ui, &r);
    r
}

/// Nothing to show, and what to do about it.
pub fn empty_state(ui: &mut Ui, title: &str, detail: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(space::LG);
        ui.label(RichText::new(title).color(colors(ui).text_muted));
        if !detail.is_empty() {
            hint(ui, detail);
        }
        ui.add_space(space::LG);
    });
}

// ---- toolbar ---------------------------------------------------------------------------------

/// A key of the toolbar.
pub struct ToolKey<'a> {
    pub icon: Icon,
    pub name: &'a str,
    /// "F1", or empty.
    pub shortcut: &'a str,
    pub lamp: Option<Icon>,
    /// Lit edge of a key that is switched on.
    pub lit: Option<Color32>,
    /// Only the icon, in a smaller key.
    pub compact: bool,
}

impl ToolKey<'_> {
    /// The key never takes the keyboard: it belongs to the Apple II.
    pub fn show(self, ui: &mut Ui) -> Response {
        let (key, side) = match self.compact {
            true => (size::KEY_COMPACT, size::KEY_ICON_COMPACT),
            false => (size::KEY, size::KEY_ICON),
        };
        let (rect, r) = ui.allocate_exact_size(key, Sense::CLICK);
        let enabled = ui.is_enabled();
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, self.name));
        let down = r.is_pointer_button_down_on();
        let fill = if down {
            fixed::KEY_PRESSED
        } else if r.hovered() {
            fixed::KEY_HOVER
        } else {
            fixed::KEY
        };
        let edge = Stroke::new(1.0_f32, fixed::KEY_EDGE);
        ui.painter()
            .rect(rect, radius::KEY, fill, edge, StrokeKind::Inside);
        let face = rect.translate(vec2(0.0, if down { 1.0 } else { 0.0 }));
        let middle = match self.compact {
            true => face.center(),
            false => face.center_top() + vec2(0.0, 5.0 + side / 2.0),
        };
        if let Some(i) = icons::image(ui.ctx(), self.icon, side) {
            let at = Rect::from_center_size(middle, Vec2::splat(side));
            i.tint(fixed::KEY_LEGEND).paint_at(ui, at);
        }
        if !self.compact {
            ui.painter().text(
                face.center_bottom() - vec2(0.0, 3.0),
                Align2::CENTER_BOTTOM,
                self.name,
                FontId::proportional(font::NAME),
                fixed::KEY_LEGEND,
            );
            ui.painter().text(
                face.left_top() + vec2(5.0, 3.0),
                Align2::LEFT_TOP,
                self.shortcut,
                FontId::monospace(font::KEY),
                fixed::KEY_LEGEND_DIM,
            );
        }
        if let Some(i) = self
            .lamp
            .and_then(|l| icons::image(ui.ctx(), l, size::LAMP))
        {
            let at = face.right_top() + vec2(-8.0, 8.0);
            i.paint_at(ui, Rect::from_center_size(at, Vec2::splat(size::LAMP)));
        }
        if let Some(c) = self.lit {
            let bar = Rect::from_min_max(
                pos2(rect.left() + 6.0, rect.bottom() - 3.0),
                pos2(rect.right() - 6.0, rect.bottom() - 1.0),
            );
            ui.painter().rect_filled(bar, 0.0, c);
        }
        r
    }
}

// ---- dialogs ---------------------------------------------------------------------------------

/// Colour of the icon of a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Warning,
    Danger,
}

/// How a [`Dialog`] ended this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Open,
    /// Index into the dialog's buttons.
    Button(usize),
    /// Esc or the X.
    Dismissed,
}

/// Title, scrolling body and a row of buttons. While it is up it owns the keyboard: Enter presses
/// the primary button (unless a widget has the focus) and Esc dismisses it.
pub struct Dialog<'a> {
    title: &'a str,
    /// Beside the title, quieter.
    detail: &'a str,
    buttons: &'a [(ButtonKind, &'a str)],
    /// How many of `buttons` go to the left side of the footer.
    left: usize,
    errors: &'a [String],
    icon: Option<(Icon, Tone)>,
    width: f32,
    /// Height of a body that does its own scrolling.
    fixed: Option<f32>,
    /// The body goes from edge to edge.
    flush: bool,
    /// Where a working window first shows up; the middle of the screen by default.
    near: Option<egui::Pos2>,
    modal: bool,
    /// Identity of the window where the title is translated.
    id: Option<&'static str>,
}

impl<'a> Dialog<'a> {
    /// A working window: the rest of the interface stays usable. Buttons go from left to right.
    pub fn new(title: &'a str, buttons: &'a [(ButtonKind, &'a str)]) -> Self {
        Dialog {
            title,
            detail: "",
            buttons,
            left: 0,
            errors: &[],
            icon: None,
            width: size::DIALOG_SM,
            fixed: None,
            flush: false,
            near: None,
            modal: false,
            id: None,
        }
    }

    /// Keeps the window (place, scroll) the same whatever language its title and buttons are in.
    pub fn id(mut self, id: &'static str) -> Self {
        self.id = Some(id);
        self
    }

    /// A question, warning or error that has to be answered first.
    pub fn question(
        title: &'a str,
        icon: Option<(Icon, Tone)>,
        buttons: &'a [(ButtonKind, &'a str)],
    ) -> Self {
        Dialog {
            icon,
            modal: true,
            ..Dialog::new(title, buttons)
        }
    }

    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = detail;
        self
    }

    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// The window is `size`; the body fills it and scrolls by itself.
    pub fn fixed(mut self, size: Vec2) -> Self {
        self.width = size.x;
        self.fixed = Some(size.y - TITLE_HEIGHT - FOOTER_HEIGHT);
        self
    }

    /// A menu: the body has no margin and opens at `near`.
    pub fn menu(mut self, near: Option<egui::Pos2>) -> Self {
        self.flush = true;
        self.near = near;
        self
    }

    /// The first `n` buttons stand apart, on the left.
    pub fn left(mut self, n: usize) -> Self {
        self.left = n;
        self
    }

    /// Shown above the buttons, whatever the scroll position.
    pub fn errors(mut self, errors: &'a [String]) -> Self {
        self.errors = errors;
        self
    }

    pub fn show(self, ctx: &Context, body: impl FnOnce(&mut Ui)) -> Answer {
        let id = match self.id {
            Some(id) => Id::new(("dialog", id)),
            None => {
                let labels: Vec<_> = self.buttons.iter().map(|b| b.1).collect();
                Id::new(("dialog", self.title, labels))
            }
        };
        let pass = ctx.cumulative_pass_nr();
        let opening = ctx
            .data(|d| d.get_temp::<u64>(id))
            .is_none_or(|n| n + 1 < pass);
        ctx.data_mut(|d| {
            d.insert_temp(id, pass);
            d.insert_temp(Id::new(OPEN), pass);
        });
        let typing = ctx.memory(|m| m.focused().is_some());
        let popup = ctx.memory(|m| m.any_popup_open());
        let style = ctx.style();
        let frame = Frame::window(&style).inner_margin(Margin::ZERO);
        let modal = self.modal;
        let default = self
            .buttons
            .iter()
            .position(|(k, _)| *k == ButtonKind::Primary);
        let mut answer = Answer::Open;
        let on_top = if modal {
            Modal::new(id)
                .backdrop_color(palette(&style.visuals).scrim)
                .frame(frame)
                .show(ctx, |ui| self.contents(ui, opening, body, &mut answer))
                .is_top_modal
        } else {
            let (pivot, at) = match self.near {
                Some(p) => (Align2::LEFT_TOP, p),
                None => (Align2::CENTER_CENTER, ctx.screen_rect().center()),
            };
            Area::new(id)
                .order(Order::Middle)
                .pivot(pivot)
                .default_pos(at)
                .show(ctx, |ui| {
                    frame.show(ui, |ui| self.contents(ui, opening, body, &mut answer))
                });
            ctx.memory(|m| m.top_modal_layer().is_none())
        };
        if answer == Answer::Open && on_top && !popup {
            let key = |k| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));
            if key(Key::Escape) {
                answer = Answer::Dismissed;
            } else if let Some(i) = default.filter(|_| !typing) {
                if key(Key::Enter) {
                    answer = Answer::Button(i);
                }
            }
        }
        answer
    }

    fn contents(self, ui: &mut Ui, opening: bool, body: impl FnOnce(&mut Ui), answer: &mut Answer) {
        let screen = ui.ctx().screen_rect().size() - Vec2::splat(space::LG);
        let gap = ui.spacing().item_spacing;
        ui.set_width(self.width.min(screen.x));
        // an area remembers its last height and would not let the body grow
        ui.set_max_height(screen.y);
        ui.spacing_mut().item_spacing.y = 0.0;
        let slot = RichText::new(self.detail).monospace();
        if title_bar(ui, self.icon, self.title, slot) {
            *answer = Answer::Dismissed;
        }
        let mut room = screen.y - TITLE_HEIGHT - 2.0;
        if !self.buttons.is_empty() {
            room -= FOOTER_HEIGHT;
        }
        room -= self.errors.len() as f32 * 44.0;
        if let Some(h) = self.fixed {
            let size = vec2(ui.available_width(), h.min(room));
            ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
                ui.set_min_size(size);
                ui.spacing_mut().item_spacing = gap;
                body(ui);
            });
        } else {
            ScrollArea::vertical()
                .max_height(room.max(80.0))
                .show(ui, |ui| {
                    let margin = if self.flush { 0.0 } else { space::LG };
                    Frame::new().inner_margin(margin).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = gap;
                        body(ui);
                    });
                });
        }
        for e in self.errors {
            notice(ui, Level::Error, e);
        }
        if !self.buttons.is_empty() {
            line(ui);
            self.footer(ui, opening, answer);
        }
    }

    fn footer(&self, ui: &mut Ui, opening: bool, answer: &mut Answer) {
        let size = vec2(ui.available_width(), FOOTER_HEIGHT);
        // a question about losing data starts on the way out
        let safe = self
            .buttons
            .iter()
            .any(|(k, _)| *k == ButtonKind::DestructivePrimary)
            .then(|| {
                self.buttons
                    .iter()
                    .position(|(k, _)| *k == ButtonKind::Secondary)
            })
            .flatten();
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_size(size);
            ui.add_space(space::LG);
            for (i, (kind, label)) in self.buttons.iter().enumerate() {
                if i == self.left {
                    let gap = ui.spacing().item_spacing.x;
                    let row: f32 = self.buttons[i..]
                        .iter()
                        .map(|(_, l)| button_width(ui, l) + gap)
                        .sum();
                    ui.add_space((ui.available_width() - row + gap - space::LG).max(0.0));
                }
                let r = button(ui, *kind, label);
                if opening && safe == Some(i) {
                    r.request_focus();
                }
                if r.clicked() {
                    *answer = Answer::Button(i);
                }
            }
        });
    }
}

/// The top of every window; true when its X was clicked.
pub fn title_bar(ui: &mut Ui, icon: Option<(Icon, Tone)>, title: &str, detail: RichText) -> bool {
    let size = vec2(ui.available_width(), TITLE_HEIGHT);
    let mut close = false;
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_size(size);
        ui.add_space(space::LG);
        if let Some((icon, tone)) = icon {
            let color = match tone {
                Tone::Warning => colors(ui).warn,
                Tone::Danger => colors(ui).error,
            };
            if let Some(i) = icons::image(ui.ctx(), icon, size::DIALOG_ICON) {
                ui.add(i.tint(color));
            }
        }
        ui.add(Label::new(RichText::new(title).size(font::TITLE)).truncate());
        if !detail.is_empty() {
            let muted = colors(ui).text_muted;
            ui.label(detail.color(muted));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(space::MD);
            close = close_button(ui).clicked();
        });
    });
    line(ui);
    close
}

fn close_button(ui: &mut Ui) -> Response {
    let p = colors(ui);
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size::CONTROL_HEIGHT), Sense::click());
    if r.hovered() {
        ui.painter().rect_filled(rect, radius::CONTROL, p.hover);
    }
    focus_ring(ui, &r);
    let c = Rect::from_center_size(rect.center(), Vec2::splat(9.0));
    let stroke = Stroke::new(1.5_f32, if r.hovered() { p.text } else { p.text_muted });
    ui.painter()
        .line_segment([c.left_top(), c.right_bottom()], stroke);
    ui.painter()
        .line_segment([c.right_top(), c.left_bottom()], stroke);
    r.on_hover_text(crate::lang::current().close_hint())
}

const OPEN: &str = "theme-dialog-open";

/// A [`Dialog`] was drawn in the last pass: keys go to it, not to the Apple II.
pub fn dialog_open(ctx: &Context) -> bool {
    let last = ctx.data(|d| d.get_temp::<u64>(Id::new(OPEN)));
    last.is_some_and(|n| n + 1 >= ctx.cumulative_pass_nr())
}

/// Tab belongs to the Apple II until a dialog is up or a widget has the focus: egui would move the
/// focus to the interface and take the next keys.
pub fn leave_tab_to_the_apple(ctx: &Context, input: &mut egui::RawInput) {
    if dialog_open(ctx) || ctx.memory(|m| m.focused().is_some()) {
        return;
    }
    let tab = |e: &egui::Event| matches!(e, egui::Event::Key { key: Key::Tab, .. });
    input.events.retain(|e| !tab(e));
}
