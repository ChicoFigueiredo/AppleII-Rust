//! The AppleMouse card's pointer: what the card's "crosshairs" and "restrict to window" options
//! do. Pure logic and geometry; [`crate::app`] owns the window (WinFrame.cpp
//! `UpdateMouseInAppleViewport`, `DrawCrosshairsMouse`).

use crate::backend::MouseStatus;
use apple2_config::{Settings, SlotCardSpec};
use egui::{pos2, vec2, Pos2, Rect};

/// How far outside the screen the pointer is put when it leaves.
const GAP: f32 = 2.0;
/// Side of a crosshair mark.
pub const MARK: f32 = 5.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub crosshair: bool,
    pub restrict: bool,
}

/// The options of the mouse card (both off without one).
pub fn options(settings: &Settings) -> Options {
    settings
        .slots
        .0
        .iter()
        .find_map(|c| match *c {
            SlotCardSpec::MouseInterface {
                show_crosshair,
                restrict_to_window,
            } => Some(Options {
                crosshair: show_crosshair,
                restrict: restrict_to_window,
            }),
            _ => None,
        })
        .unwrap_or_default()
}

/// The capture of a card not restricted to the window: after the first click the pointer leaves
/// by the edges and coming back captures it again (AppleWin's `m_bEnabled`).
#[derive(Debug, Default)]
pub struct Follow {
    enabled: bool,
    /// The free pointer has been seen off the screen, so being over it is coming back. Without
    /// this a refused pointer warp would capture and release for ever.
    outside: bool,
    /// Pushes past the limit already dealt with.
    seen: u64,
}

impl Follow {
    pub fn captured(&mut self, mouse: &MouseStatus) {
        self.enabled = true;
        self.outside = false;
        self.seen = mouse.out_count;
    }

    /// Ctrl/Shift+click or focus lost: only a click captures again.
    pub fn disable(&mut self) {
        self.enabled = false;
    }

    /// While captured: the side to leave by, once per push past the limit of an active card.
    pub fn edge(&mut self, mouse: &MouseStatus) -> Option<(i32, i32)> {
        let new = mouse.out_count != self.seen;
        self.seen = mouse.out_count;
        (new && self.enabled && mouse.active && mouse.out != (0, 0)).then_some(mouse.out)
    }

    /// The free pointer moved; `inside`: over the screen. True: capture it again.
    pub fn pointer(&mut self, inside: bool) -> bool {
        if !inside {
            self.outside = true;
            return false;
        }
        std::mem::take(&mut self.outside) && self.enabled
    }
}

/// Where the card's position falls between its limits, 0 to 1 on each axis.
fn fraction(mouse: &MouseStatus) -> (f32, f32) {
    let f = |v: i32, (min, max): (i32, i32)| {
        if max > min {
            ((v - min) as f32 / (max - min) as f32).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    (
        f(mouse.position.0, mouse.clamp.0),
        f(mouse.position.1, mouse.clamp.1),
    )
}

/// Just outside the side `out` of the screen, level with the card's position.
pub fn exit_point(screen: Rect, mouse: &MouseStatus, out: (i32, i32)) -> Pos2 {
    let f = fraction(mouse);
    let axis = |side: i32, f: f32, min: f32, max: f32| match side {
        -1 => min - GAP,
        1 => max + GAP,
        _ => min + f * (max - min - 1.0),
    };
    pos2(
        axis(out.0, f.0, screen.left(), screen.right()),
        axis(out.1, f.1, screen.top(), screen.bottom()),
    )
}

/// The card position for a pointer entering the screen at `at`.
pub fn entry_position(screen: Rect, at: Pos2, mouse: &MouseStatus) -> (i32, i32) {
    let f = |v: f32, size: f32, (min, max): (i32, i32)| {
        min + ((v / size).clamp(0.0, 1.0) * (max - min) as f32).round() as i32
    };
    (
        f(at.x - screen.left(), screen.width(), mouse.clamp.0),
        f(at.y - screen.top(), screen.height(), mouse.clamp.1),
    )
}

/// The four marks (top, bottom, left, right) in the frame around the screen, or just inside the
/// edge on a side where `avail` leaves no frame.
pub fn crosshair(screen: Rect, avail: Rect, mouse: &MouseStatus) -> [Rect; 4] {
    let f = fraction(mouse);
    let x = screen.left() + f.0 * screen.width();
    let y = screen.top() + f.1 * screen.height();
    // centre of a mark on the edge at `edge`, `outwards` being the direction away from the screen
    let across = |edge: f32, room: f32, outwards: f32| {
        let side = if room >= MARK { outwards } else { -outwards };
        edge + side * MARK / 2.0
    };
    let mark = |x, y| Rect::from_center_size(pos2(x, y), vec2(MARK, MARK));
    [
        mark(x, across(screen.top(), screen.top() - avail.top(), -1.0)),
        mark(
            x,
            across(screen.bottom(), avail.bottom() - screen.bottom(), 1.0),
        ),
        mark(across(screen.left(), screen.left() - avail.left(), -1.0), y),
        mark(
            across(screen.right(), avail.right() - screen.right(), 1.0),
            y,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mouse(position: (i32, i32), out: (i32, i32), out_count: u64) -> MouseStatus {
        MouseStatus {
            position,
            clamp: ((0, 1023), (0, 1023)),
            active: true,
            out,
            out_count,
        }
    }

    #[test]
    fn a_push_past_the_limit_releases_once_and_only_an_active_card() {
        let mut f = Follow::default();
        f.captured(&mouse((0, 0), (1, 0), 3));
        assert_eq!(f.edge(&mouse((5, 5), (1, 0), 3)), None, "old push");
        let pushed = mouse((1023, 5), (1, 0), 4);
        assert_eq!(f.edge(&pushed), Some((1, 0)));
        assert_eq!(f.edge(&pushed), None);
        let off = MouseStatus {
            active: false,
            ..mouse((0, 5), (-1, 0), 5)
        };
        assert_eq!(f.edge(&off), None);
    }

    #[test]
    fn coming_back_captures_until_disabled_and_never_without_leaving() {
        let mut f = Follow::default();
        assert!(!f.pointer(false));
        assert!(!f.pointer(true), "no click yet");
        f.captured(&mouse((0, 0), (0, 0), 0));
        // released at the edge, but the pointer never got out (refused warp)
        assert!(!f.pointer(true));
        assert!(!f.pointer(false));
        assert!(f.pointer(true));
        assert!(!f.pointer(true));
        f.captured(&mouse((0, 0), (0, 0), 0));
        f.disable();
        f.pointer(false);
        assert!(!f.pointer(true));
    }

    #[test]
    fn exit_and_entry_points_scale_with_the_clamp() {
        let screen = Rect::from_min_size(pos2(100.0, 50.0), vec2(560.0, 384.0));
        let m = mouse((1023, 0), (1, 0), 1);
        let p = exit_point(screen, &m, (1, 0));
        assert!(p.x > screen.right() && p.y == screen.top());
        let p = exit_point(screen, &mouse((0, 1023), (-1, 1), 1), (-1, 1));
        assert!(p.x < screen.left() && p.y > screen.bottom());
        assert_eq!(entry_position(screen, screen.center(), &m), (512, 512));
        assert_eq!(entry_position(screen, pos2(0.0, 900.0), &m), (0, 1023));
    }

    #[test]
    fn crosshair_marks_sit_in_the_frame_or_inside_without_one() {
        let screen = Rect::from_min_size(pos2(100.0, 0.0), vec2(560.0, 384.0));
        let avail = Rect::from_min_max(pos2(0.0, 0.0), pos2(760.0, 384.0));
        let [top, bottom, left, right] = crosshair(screen, avail, &mouse((0, 1023), (0, 0), 0));
        assert_eq!(top.center(), pos2(100.0, 2.5));
        assert_eq!(bottom.center(), pos2(100.0, 381.5));
        assert_eq!(left.center(), pos2(97.5, 384.0));
        assert_eq!(right.center(), pos2(662.5, 384.0));
    }

    #[test]
    fn options_come_from_the_card() {
        let mut s = Settings::default();
        s.slots.0[4] = SlotCardSpec::Empty;
        assert_eq!(options(&s), Options::default());
        s.slots.0[4] = SlotCardSpec::MouseInterface {
            show_crosshair: true,
            restrict_to_window: false,
        };
        assert!(options(&s).crosshair && !options(&s).restrict);
    }
}
