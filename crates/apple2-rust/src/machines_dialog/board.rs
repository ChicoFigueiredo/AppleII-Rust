//! The motherboard of the Machines dialog: the board of the model with its cards seated, and
//! beside it what is in the chosen slot, bigger, with what it does and what can be done to it.
//! Nothing here decides what fits where: that comes from `settings::model`, as in the list.

use super::{reason, MachinesDialog, View};
use crate::boards::{self, Motherboard, Spot};
use crate::lang::Lang;
use crate::settings::model::{self, Unfit};
use crate::theme::widgets::{button, heading, hint, notice, ring, section, tab, ButtonKind, Level};
use crate::theme::{font, palette, radius, space};
use apple2_config::{CardType, Settings};
use apple2_core::Model;
use egui::{
    pos2, vec2, Align, Align2, Color32, FontId, Layout, Rect, Response, Sense, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, WidgetInfo, WidgetType,
};

/// The room the right side needs for the board to be worth drawing; with less, the list.
pub(super) const MIN_ROOM: Vec2 = Vec2::new(620.0, 480.0);
/// Column of the board: the //e's at its largest.
const BOARD_COLUMN: f32 = 350.0;
/// The slot numbers stand in a row behind the board.
const BADGE: Vec2 = Vec2::new(24.0, 20.0);
const BADGE_ROW: f32 = 28.0;
const AUX_BADGE: Vec2 = Vec2::new(38.0, 18.0);
/// Points per unit of the small drawings of the cards to add.
const THUMB: f32 = 0.085;
const THUMB_COLUMN: f32 = 68.0;

/// A card the chosen place could take.
pub(super) struct Offer {
    pub card: CardType,
    /// The machine already has one.
    pub installed: bool,
    pub why: Option<Unfit>,
}

/// The cards to name for `spot`, in the order of the catalogue, with why each one does not fit.
/// The card already there is left out.
pub(super) fn offers(draft: &Settings, spot: Spot) -> Vec<Offer> {
    let model = draft.machine.model;
    let types = model::current_types(draft);
    let aux = draft.aux.card.card_type();
    match spot {
        Spot::Slot(slot) => model::all_cards()
            .into_iter()
            .map(|card| Offer {
                card,
                installed: types.contains(&card) || aux == card,
                why: model::unfit(slot, model, &types, card),
            })
            .filter(|o| o.why.is_some() || types[slot] != o.card)
            .collect(),
        Spot::Aux => model::aux_choices(model)
            .unwrap_or_default()
            .into_iter()
            .filter(|&card| card != CardType::Empty && card != aux)
            .map(|card| Offer {
                card,
                installed: false,
                why: None,
            })
            .collect(),
    }
}

/// What `draft` has in `spot`.
pub fn card_at(draft: &Settings, spot: Spot) -> CardType {
    match spot {
        Spot::Slot(n) => draft.slots.0[n].card_type(),
        Spot::Aux => draft.aux.card.card_type(),
    }
}

pub fn spot_name(lang: Lang, spot: Spot) -> String {
    match spot {
        Spot::Slot(n) => lang.slot_name(n),
        Spot::Aux => lang.aux_slot().into(),
    }
}

/// One or two sentences on what the card does.
pub fn about(lang: Lang, ty: CardType) -> &'static str {
    match ty.name() {
        "empty" => lang.about_empty(),
        "diskii" => lang.about_diskii(),
        "hdc" => lang.about_hdc(),
        "parallel" => lang.about_parallel(),
        "mouse" => lang.about_mouse(),
        "languagecard" => lang.about_languagecard(),
        "saturn" => lang.about_saturn(),
        "ssc" => lang.about_ssc(),
        "fourplay" => lang.about_fourplay(),
        "snesmax" => lang.about_snesmax(),
        "mockingboard" => lang.about_mockingboard(),
        "phasor" => lang.about_phasor(),
        "sam" => lang.about_sam(),
        "uthernet" => lang.about_uthernet(),
        "uthernet2" => lang.about_uthernet2(),
        "vidhd" => lang.about_vidhd(),
        "z80" => lang.about_z80(),
        "std80" => lang.about_std80(),
        "ext80" => lang.about_ext80(),
        "rw3" => lang.about_rw3(),
        "languagecard-iie" => lang.about_onboard(),
        "clock" => lang.about_clock(),
        "echo" => lang.about_echo(),
        "megaaudio" => lang.about_megaaudio(),
        "sdmusic" => lang.about_sdmusic(),
        "breakpointcard" => lang.about_breakpointcard(),
        "themill" => lang.about_themill(),
        "applicard" => lang.about_applicard(),
        "ad8088" => lang.about_ad8088(),
        _ => lang.about_unknown(),
    }
}

fn card_name(lang: Lang, ty: CardType) -> &'static str {
    if ty == CardType::Empty {
        lang.empty()
    } else {
        model::card_name(ty)
    }
}

impl MachinesDialog {
    /// The place chosen in the drawing.
    pub fn spot(&self) -> Spot {
        if self.aux {
            Spot::Aux
        } else {
            Spot::Slot(self.slot)
        }
    }

    pub fn pick(&mut self, spot: Spot) {
        self.rewind = 3;
        match spot {
            Spot::Slot(n) => {
                self.slot = n;
                self.aux = false;
            }
            Spot::Aux => self.aux = true,
        }
    }

    /// Puts `card` in `spot` of the selected machine; `CardType::Empty` takes out what is there.
    pub fn put(&mut self, spot: Spot, card: CardType) {
        self.pick(spot);
        self.edit(|s| match spot {
            Spot::Slot(n) => model::set_slot_card(s, n, card),
            Spot::Aux => model::set_aux_card(s, card),
        });
    }

    /// Where `spot` was drawn in the last frame; `None` when the board is not on screen.
    pub fn spot_rect(&self, spot: Spot) -> Option<Rect> {
        self.drawn.iter().find(|d| d.0 == spot).map(|d| d.1)
    }

    /// The number of `spot` in the drawing, which is what the keyboard reaches.
    pub fn spot_badge(&self, spot: Spot) -> Option<Rect> {
        self.drawn.iter().find(|d| d.0 == spot).map(|d| d.2)
    }

    pub fn view(&self) -> View {
        self.view
    }

    pub fn set_view(&mut self, view: View) {
        self.view = view;
    }

    /// The two ways of seeing the cards, when there is room for the drawing.
    pub(super) fn view_tabs(&mut self, ui: &mut Ui, lang: Lang) {
        if !self.board_fits {
            return;
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if tab(ui, self.view == View::List, lang.view_list()).clicked() {
                self.view = View::List;
            }
            if tab(ui, self.view == View::Board, lang.view_board()).clicked() {
                self.view = View::Board;
            }
        });
    }

    /// The right side with the drawing: board on the left, the chosen slot on the right.
    pub(super) fn board_page(&mut self, ui: &mut Ui, lang: Lang) {
        let Some(entry) = self.entry(&self.selected) else {
            return;
        };
        let name = entry.name().to_string();
        let tip = entry
            .machine
            .as_ref()
            .ok()
            .and_then(|m| crate::machines::builtin_hint(lang, m.hint?));
        self.title_row(ui, lang, &name);
        let Some(draft) = self.draft() else { return };
        let mb = Motherboard::of(draft.machine.model);
        if mb.connector(self.spot()).is_none() {
            // the model changed under the choice
            self.pick(Spot::Slot(super::first_free_slot(&draft)));
        }
        let room = ui.available_size();
        let left = (room.x * 0.52).min(BOARD_COLUMN);
        ui.horizontal_top(|ui| {
            let column = Layout::top_down(Align::Center);
            ui.allocate_ui_with_layout(vec2(left, room.y), column, |ui| {
                ui.set_min_size(vec2(left, room.y));
                self.board(ui, lang, &draft);
            });
            ui.add_space(space::SM);
            let rest = vec2(ui.available_width(), room.y);
            ui.allocate_ui_with_layout(rest, Layout::top_down(Align::Min), |ui| {
                let mut area = egui::ScrollArea::vertical()
                    .id_salt(("inspector", &self.selected))
                    .auto_shrink(false);
                if self.rewind > 0 {
                    // another place, or another card in it: back to the top, where it shows;
                    // for a few frames, while a turn of the wheel may still be running out
                    self.rewind -= 1;
                    area = area.vertical_scroll_offset(0.0);
                    ui.ctx().request_repaint();
                }
                area.show(ui, |ui| {
                    ui.set_width(ui.available_width() - space::SM);
                    if let Some(tip) = tip {
                        notice(ui, Level::Info, tip);
                    }
                    self.msdos_rows(ui, lang, &draft);
                    self.memory_rows(ui, lang, &draft);
                    self.inspector(ui, lang, &draft);
                });
            });
        });
    }

    /// The motherboard with the cards of `draft`; a click on a slot, on a card or on a number
    /// chooses the place.
    fn board(&mut self, ui: &mut Ui, lang: Lang, draft: &Settings) {
        let model = draft.machine.model;
        let mb = Motherboard::of(model);
        let avail = ui.available_size();
        let units = mb.size();
        let scale = (avail.x / units.x)
            .min((avail.y - BADGE_ROW) / units.y)
            .min(boards::BOARD_SCALE);
        let cards: Vec<(Spot, CardType)> = mb
            .spots()
            .into_iter()
            .map(|s| (s, card_at(draft, s)))
            .collect();
        // the 65C02 of the Enhanced //e, told from the 6502 of the first Apple ][
        let cmos = model.cpu_variant() != Model::Apple2.cpu_variant();
        let image = boards::board(ui.ctx(), mb, &cards, cmos, scale);
        let size = image.map_or(units * scale, |i| i.1);
        let area = vec2(avail.x, size.y + BADGE_ROW);
        let (rect, whole) = ui.allocate_exact_size(area, Sense::hover());
        whole.widget_info(|| {
            let text = lang.board_of(super::model_name(model));
            WidgetInfo::labeled(WidgetType::Image, true, text)
        });
        let ppp = ui.ctx().pixels_per_point();
        let snap = |v: f32| (v * ppp).round() / ppp;
        let origin = pos2(
            snap(rect.center().x - size.x / 2.0),
            snap(rect.top() + BADGE_ROW),
        );
        let to_screen = |r: Rect| {
            let k = vec2(size.x / units.x, size.y / units.y);
            Rect::from_min_max(
                origin + vec2(r.min.x * k.x, r.min.y * k.y),
                origin + vec2(r.max.x * k.x, r.max.y * k.y),
            )
        };
        if let Some((texture, _)) = image {
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let at = Rect::from_min_size(origin, size);
            ui.painter().image(texture, at, uv, Color32::WHITE);
        }

        struct Place {
            spot: Spot,
            ty: CardType,
            /// What lights up: the card, or the connector of an empty slot.
            frame: Rect,
            /// What takes the click.
            cell: Rect,
            badge: Rect,
            tip: String,
        }
        let places: Vec<Place> = cards
            .iter()
            .filter_map(|&(spot, ty)| {
                let connector = to_screen(mb.connector(spot)?);
                let seat = mb.seat(spot, ty).map(to_screen);
                let wide = vec2(mb.pitch() * size.x / units.x, connector.height());
                let badge = match spot {
                    Spot::Slot(_) => {
                        let middle = pos2(connector.center().x, rect.top() + BADGE.y / 2.0 + 1.0);
                        // side by side even when the board had to shrink
                        Rect::from_center_size(middle, vec2(BADGE.x.min(wide.x - 2.0), BADGE.y))
                    }
                    Spot::Aux => {
                        // beside the front end of its connector, away from the card, which
                        // leans to the left
                        let min = pos2(connector.right() + 4.0, connector.bottom() - AUX_BADGE.y);
                        Rect::from_min_size(min, AUX_BADGE)
                    }
                };
                Some(Place {
                    spot,
                    ty,
                    frame: seat.unwrap_or(connector.expand(3.0)),
                    cell: seat.map_or(Rect::from_center_size(connector.center(), wide), |s| {
                        // a low card is a narrow strip: the touch gets the width of a slot
                        let left = s.left().min(s.right() - (wide.x - 2.0).min(BADGE.x));
                        Rect::from_min_max(pos2(left, s.top()), s.max)
                    }),
                    badge,
                    tip: format!("{}: {}", spot_name(lang, spot), card_name(lang, ty)),
                })
            })
            .collect();

        // every card first and every number after: a number is never under a card
        let id = ui.id().with("spot");
        let over: Vec<Response> = places
            .iter()
            .map(|p| ui.interact(p.cell, id.with(("card", p.spot)), Sense::CLICK))
            .collect();
        let chosen = self.spot();
        let mut picked = None;
        self.drawn.clear();
        let p = palette(ui.visuals());
        let mut on_top = Vec::new();
        for (place, over) in places.iter().zip(over) {
            let tag = ui.interact(place.badge, id.with(place.spot), Sense::click());
            let selected = place.spot == chosen;
            tag.widget_info(|| {
                WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, &place.tip)
            });
            let hovered = over.hovered() || tag.hovered();
            let focused = tag.has_focus();
            if over.clicked() || tag.clicked() {
                picked = Some(place.spot);
            }
            over.on_hover_text(place.tip.as_str());
            tag.on_hover_text(place.tip.as_str());
            self.drawn.push((place.spot, place.cell, place.badge));

            let painter = ui.painter();
            let occupied = place.ty != CardType::Empty;
            let (fill, edge, ink) = if selected {
                (p.accent, p.accent, p.on_accent)
            } else if hovered {
                (p.hover, p.text, p.text)
            } else if occupied {
                (p.field, p.border_strong, p.text)
            } else {
                (p.window, p.border_strong, p.text_muted)
            };
            painter.rect(
                place.badge,
                radius::BADGE,
                fill,
                Stroke::new(1.0_f32, edge),
                StrokeKind::Inside,
            );
            let label = match place.spot {
                Spot::Slot(n) => n.to_string(),
                Spot::Aux => lang.aux_badge().to_string(),
            };
            let at = place.badge.center() - vec2(0.0, if occupied { 1.0 } else { 0.0 });
            let mono = FontId::monospace(font::LABEL + 1.0);
            painter.text(at, Align2::CENTER_CENTER, label, mono, ink);
            if occupied {
                // a card is in: not told by the colour alone
                let bar = vec2(place.badge.width() - 10.0, 2.0);
                let at = pos2(place.badge.center().x, place.badge.bottom() - 3.5);
                painter.rect_filled(Rect::from_center_size(at, bar), 0.0, ink);
            }
            if selected {
                if let Spot::Slot(_) = place.spot {
                    let tip = pos2(place.badge.center().x, place.badge.bottom() + 6.0);
                    let wing = vec2(5.0, -6.0);
                    let arrow = vec![tip, tip + wing, tip + vec2(-wing.x, wing.y)];
                    painter.add(egui::Shape::convex_polygon(arrow, p.accent, Stroke::NONE));
                }
                on_top.push((place.frame, Stroke::new(2.0_f32, p.accent)));
            } else if hovered {
                on_top.push((place.frame, Stroke::new(1.0_f32, p.text)));
            }
            if focused {
                ring(ui, place.badge.expand(2.0));
                ring(ui, place.frame.expand(2.0));
            }
        }
        for (frame, stroke) in on_top {
            ui.painter()
                .rect_stroke(frame, radius::BADGE, stroke, StrokeKind::Outside);
        }
        if let Some(spot) = picked {
            self.pick(spot);
        }
    }

    /// What is in the chosen place, and what could be.
    fn inspector(&mut self, ui: &mut Ui, lang: Lang, draft: &Settings) {
        let model = draft.machine.model;
        let spot = self.spot();
        let ty = card_at(draft, spot);
        let types = model::current_types(draft);
        let fixed =
            matches!(spot, Spot::Slot(n) if model::slot_choices(n, model, &types).is_none());
        section(ui, &spot_name(lang, spot), |ui| {
            heading(ui, card_name(lang, ty));
            card_picture(ui, ty);
            ui.add(egui::Label::new(about(lang, ty)).wrap());
            if fixed {
                hint(ui, lang.about_fixed());
            } else if ty != CardType::Empty
                && button(ui, ButtonKind::Secondary, lang.remove_card()).clicked()
            {
                self.put(spot, CardType::Empty);
            }
            if let Spot::Slot(n) = spot {
                self.disk_rows(ui, lang, n, &draft.slots.0[n]);
            }
        });
        let (fit, unfit): (Vec<Offer>, Vec<Offer>) = offers(draft, spot)
            .into_iter()
            .partition(|o| o.why.is_none());
        let mut picked = None;
        let title = if ty == CardType::Empty {
            lang.put_a_card()
        } else {
            lang.swap_for()
        };
        if !fit.is_empty() && !fixed {
            section(ui, title, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for o in &fit {
                    if card_row(ui, lang, o.card, None).clicked() {
                        picked = Some(o.card);
                    }
                }
            });
        }
        if !unfit.is_empty() {
            section(ui, lang.cards_unfit(), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for o in &unfit {
                    let why = o.why.map(|u| reason(lang, u));
                    card_row(ui, lang, o.card, why.as_deref());
                }
            });
        }
        if let Some(card) = picked {
            self.put(spot, card);
        }
        hint(ui, lang.card_options_elsewhere());
    }
}

/// The card on its own, as big as the column lets; all cards at the same scale, so a short one
/// looks short.
fn card_picture(ui: &mut Ui, ty: CardType) {
    const LONGEST: f32 = 766.0;
    let width = ui.available_width();
    let scale = (width / LONGEST).min(boards::CARD_SCALE);
    let Some((texture, size)) = boards::card(ui.ctx(), ty, scale) else {
        return;
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, size.y), Sense::hover());
    let ppp = ui.ctx().pixels_per_point();
    let snap = |v: f32| (v * ppp).round() / ppp;
    let min = pos2(snap(rect.left()), snap(rect.top()));
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter()
        .image(texture, Rect::from_min_size(min, size), uv, Color32::WHITE);
}

/// A card to add: its small drawing and its name; the whole row is the button. With `why` it
/// does not fit: it stays in sight, dimmed, with the reason under the name.
fn card_row(ui: &mut Ui, lang: Lang, ty: CardType, why: Option<&str>) -> Response {
    let p = palette(ui.visuals());
    let name = model::card_name(ty);
    let fits = why.is_none();
    let height = if fits { 36.0 } else { 44.0 };
    let sense = if fits { Sense::click() } else { Sense::hover() };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), height), sense);
    r.widget_info(|| {
        let text = format!("{}: {name}", lang.add_card());
        WidgetInfo::labeled(WidgetType::Button, fits, text)
    });
    let painter = ui.painter_at(rect);
    if fits && r.is_pointer_button_down_on() {
        painter.rect_filled(rect, radius::CONTROL, p.pressed);
    } else if fits && r.hovered() {
        painter.rect_filled(rect, radius::CONTROL, p.hover);
    }
    if let Some((texture, size)) = boards::card(ui.ctx(), ty, THUMB) {
        let middle = pos2(
            rect.left() + space::XS + THUMB_COLUMN / 2.0,
            rect.center().y,
        );
        let ppp = ui.ctx().pixels_per_point();
        let min = middle - size / 2.0;
        let min = pos2((min.x * ppp).round() / ppp, (min.y * ppp).round() / ppp);
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let tint = if fits {
            Color32::WHITE
        } else {
            Color32::from_white_alpha(110)
        };
        painter.image(texture, Rect::from_min_size(min, size), uv, tint);
    }
    let x = rect.left() + space::XS + THUMB_COLUMN + space::SM;
    let mut right = rect.right() - space::SM;
    if fits {
        let font = TextStyle::Small.resolve(ui.style());
        let add = painter.layout_no_wrap(lang.add_card().to_string(), font, p.accent);
        right -= add.size().x;
        let at = pos2(right, rect.center().y - add.size().y / 2.0);
        painter.galley(at, add, p.accent);
        right -= space::SM;
    }
    let line = |text: &str, y: f32, style: TextStyle, color: Color32| {
        let font = style.resolve(ui.style());
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(right - x);
        let galley = ui.fonts(|f| f.layout_job(job));
        painter.galley(pos2(x, y - galley.size().y / 2.0), galley, color);
    };
    match why {
        None => line(name, rect.center().y, TextStyle::Body, p.text),
        Some(why) => {
            line(name, rect.top() + 14.0, TextStyle::Body, p.text_disabled);
            line(why, rect.top() + 31.0, TextStyle::Small, p.text_muted);
        }
    }
    if r.has_focus() {
        let stroke = Stroke::new(2.0_f32, p.accent);
        painter.rect_stroke(rect, radius::CONTROL, stroke, StrokeKind::Inside);
    }
    match why {
        Some(why) => r.on_hover_text(format!("{name}: {why}")),
        None => r,
    }
}
