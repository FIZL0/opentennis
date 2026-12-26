//! F154c: a touch card's own controls, in one row under the character's name (the slim strip has them at its right
//! end): the costume's stepper `[< shirt 2 >]`, the hand `[Right]` and the favorite star. A tap on each is what L1 / R1,
//! Select and △ do. They stand in for the pills with key caps ([`pills`]), which a real controller's card keeps.

use super::super::Screen;
use super::fav_button::star_button;
use super::pills::shirt;
use super::touch_band::MIN_TAP;
use super::*;

/// The gap between two controls, and the least of the stepper that is its `<` (menu units).
const GAP_X: f32 = 4.0 * PX;
const ARROW: f32 = 6.4;

/// The controls' height (mockup px): the wide card's has room for more.
const ROW_H: f32 = 22.0;
const ROW_H_WIDE: f32 = 26.0;

/// The width an info block needs for the four taps `MIN_TAP` wide each, the last out over the gap right of it.
pub(super) fn info_w(gap: f32) -> f32 {
    4.0 * MIN_TAP - gap
}

/// Where the controls go: the row they are drawn in (`[x, y, w, h]`), how far right the star's tap may reach, how far
/// left the `<`'s, and the taps' top and height.
#[derive(Clone, Copy, Debug)]
pub(super) struct Row {
    pub at: [f32; 4],
    pub right: f32,
    pub left: f32,
    pub tap: [f32; 2],
}

impl Columns {
    /// The controls' row in player `p`'s top band: under the name, its taps `MIN_TAP` high over the name's and the
    /// stats' edges (neither takes taps).
    pub(super) fn control_row(&self, p: usize) -> Row {
        let at = self.parts(p);
        let [ix, iy, iw, ih] = at.info;
        let (h, mid) = if self.wide { (ROW_H_WIDE * PY, iy + (WIDE_NAME_Y + NAME_S) * PY + (ih - (WIDE_NAME_Y + NAME_S) * PY) / 2.0) } else { (ROW_H * PY, iy + (PILLS_Y + ROW_H / 2.0) * PY) };
        let right = if self.wide { at.stats[0] } else { at.card[0] + at.card[2] };
        Row { at: [ix, mid - h / 2.0, iw, h], right, left: at.card[0], tap: [mid - MIN_TAP / 2.0, MIN_TAP] }
    }
}

/// The controls' boxes in a [`Row`], and the taps of `<`, `>`, the hand and the star.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spots {
    pub stepper: [f32; 4],
    pub hand: [f32; 4],
    pub star: [f32; 4],
    pub taps: [[f32; 4]; 4],
}

/// The row's four taps side by side, `MIN_TAP` wide each. In a row too short for that, `<` keeps its width out over
/// what's left of the row (which takes no taps) and the other three share the row.
pub(super) fn spots(r: Row) -> Spots {
    let [x, y, w, h] = r.at;
    let room = r.right - x;
    let m = MIN_TAP.min((room - ARROW) / 3.0).max(1.0);
    // where `<` ends
    let b = if room >= 4.0 * m { x + m } else { r.right - 3.0 * m };
    let half = GAP_X / 2.0;
    let from = (b - MIN_TAP).max(r.left).min(x);
    let tap = |x0: f32, x1: f32| [x0, r.tap[0], x1 - x0, r.tap[1]];
    let (hand, star) = (b + m + half, b + 2.0 * m + half);
    Spots {
        stepper: [x, y, b + m - half - x, h],
        hand: [hand, y, m - GAP_X, h],
        star: [star, y, (m - GAP_X).min(x + w - star), h],
        taps: [tap(from, b), tap(b, b + m), tap(b + m, b + 2.0 * m), tap(b + 2.0 * m, b + 3.0 * m)],
    }
}

impl Menu {
    /// Whether player `p`'s card has the touch controls: played by touch, this machine's taps pick for it (`mine`), a
    /// face shown, not ready, and no real controller picking for it (its pills keep their button art).
    pub(super) fn touch_controls(&self, p: usize, mine: bool) -> bool {
        let driver = || self.seats.iter().flatten().copied().find(|&d| self.driven(d) == Some(p));
        let pad = match self.seats[p].or_else(driver) {
            Some(Dev::Pad(e)) => self.takeover_touch() != Some(e),
            _ => false,
        };
        mine && self.settings_pill_room() && !self.players[p].ready && !self.face_hidden(p) && !pad
    }
}

/// Player `p`'s controls in `row`; `m`: the menu its cursor reads from.
pub(super) fn controls(d: &mut Draw, m: &Menu, text: &Text, p: usize, row: Row) {
    let pl = m.players[p];
    let s = spots(row);
    let [_, y, _, h] = row.at;
    let grey = hex(look::GREY);
    let ts = (13.0 * PY).min(h * 0.7);
    let ty = y + (h - ts) / 2.0;

    // the costume (B800: a computer player on Random: its difficulty)
    let steps = if pl.random { m.com_on_random(p) } else { m.costumes(m.who(p)) > 1 };
    let taken = m.blocked(p) && !pl.random;
    let word = match m.random_rank_name(p) {
        Some(r) => r.to_string(),
        None if pl.random => "?".to_string(),
        None if taken => "Taken".to_string(),
        None => (pl.costume + 1).to_string(),
    };
    let [sx, _, sw, _] = s.stepper;
    look::outlined_pill(d, s.stepper, grey, 2.0);
    let (aw, edge) = (d.width("<", ts), (6.0 * PX).min(sw * 0.07));
    if steps {
        d.text("<", sx + edge, ty, ts, WHITE);
        d.text(">", sx + sw - edge - aw, ty, ts, WHITE);
    }
    let room = sw - 2.0 * (edge + aw + 2.0 * PX);
    let (icon, gap) = (14.0 * PX, 4.0 * PX);
    let ww = d.width(&word, ts);
    let ink = if taken || !steps { [70.0; 3] } else { WHITE };
    let mid = sx + sw / 2.0;
    if icon + gap + ww <= room {
        let from = mid - (icon + gap + ww) / 2.0;
        let ih = icon * 0.9 * PY / PX;
        shirt(d, [from, y + (h - ih) / 2.0, icon, ih], seat(p).ring, grey);
        d.text(&word, from + icon + gap, ty, ts, ink);
    } else {
        d.label(&word, mid, ty, ts, room, ink);
    }

    // the hand
    let hand = if pl.random { "?" } else if m.hand(text, p) < 0.0 { "Left" } else { "Right" };
    look::outlined_pill(d, s.hand, grey, 2.0);
    d.label(hand, s.hand[0] + s.hand[2] / 2.0, ty, ts, s.hand[2] - 6.0 * PX, if pl.random { [70.0; 3] } else { WHITE });

    let [prev, next, turn, star] = s.taps;
    if steps {
        d.hit(prev, pointer::press(|k| k.prev = true));
        d.hit(next, pointer::press(|k| k.next = true));
    }
    if !pl.random {
        d.hit(turn, pointer::press(|k| k.hand = true));
    }
    // (the lobby's cards are its seats: △ there is the seat's handicap)
    if !pl.random && m.screen != Screen::Lobby && let Some(cell) = m.grid_cell(p) {
        star_button(d, s.star, m.favorite(cell));
        d.hit(star, pointer::press(|k| k.card = true));
    }
}

#[cfg(test)]
#[path = "touch_controls_tests.rs"]
mod tests;
