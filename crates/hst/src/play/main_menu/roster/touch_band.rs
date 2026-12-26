//! F136: the roster on a touch screen. A player's card whose grid is scrolled down from its top folds its top band
//! (the thumbnail, the stats, the pills) into a slim strip (the character's name and style, the costume and hand
//! pills), and the grid takes the room; scrolled back to the top, the band is whole again. The costume's < and > are
//! two buttons of their own over the thumbnail's bottom corners, each taking a finger's tap (`MIN_TAP`), in place of
//! the costume pill's two halves.

use super::super::tap_area::MIN_PT;
use super::*;

/// The slim strip's height (mockup px at 720 lines): one pill's row and a little.
const STRIP: f32 = PILL + 4.0;

/// The least tap area each way in menu units: `MIN_PT` logical px on a phone at its Auto Menu Size (which gives the
/// 448 units `PHONE_SCREEN` px, so this is the same on every phone), more than that on a tablet's bigger glass.
pub(super) const MIN_TAP: f32 = MIN_PT * 448.0 / super::super::PHONE_SCREEN;

impl Columns {
    /// The columns with a card's top band folded into the slim strip, the grid grown up into the room it leaves.
    pub(super) fn slimmed(mut self) -> Self {
        if !self.slim {
            self.slim = true;
            self.grid += (band_h(self.wide) - STRIP) * PY;
        }
        self
    }

    /// B1150: the columns with a card's footer a thumb's height (`MIN_TAP`) for its Confirm button, the grid giving
    /// up the room it has past a heading and a row (a card too short for that already runs its grid under the footer).
    pub(super) fn confirming(mut self) -> Self {
        if self.foot < MIN_TAP {
            let spare = (self.grid - (HEADING * PY + self.gap[1] + self.tile[1])).max(0.0);
            self.grid -= (MIN_TAP - self.foot).min(spare);
            self.foot = MIN_TAP;
        }
        self
    }

    /// The top band's height: the whole band, or the slim strip.
    pub(super) fn top_h(&self) -> f32 {
        if self.slim { STRIP * PY } else { band_h(self.wide) * PY }
    }
}

impl Menu {
    /// Whether player `p`'s card (laid out in `c`) shows the slim strip: played by touch, a picking player's card
    /// (not a compact one), its grid scrolled down from the top, its band not unfolded by a tap (F144).
    /// F147: and, on the touch screen's own card, before a face is tapped, at any scroll ([`Self::face_hidden`]).
    pub(super) fn slim_card(&self, p: usize, c: &Columns) -> bool {
        if p >= c.n || !self.settings_pill_room() || self.compact(p) {
            return false;
        }
        if self.face_hidden(p) {
            return true;
        }
        if self.band_open[p] {
            return false;
        }
        let lines = tabs::lines(&self.sections(), c.cols);
        self.scroll[p].min(c.last_top(&lines)) > 0
    }

    /// F144: a tap on a tile of player `p`'s grid while its card shows the slim strip unfolds the band whole (the grid
    /// stays scrolled where it is) so the player sees the stats and sets the costume before confirming. Whether it did:
    /// then the tap only picks the tile, it doesn't confirm it.
    pub(in crate::play::main_menu) fn unfold_band(&mut self, p: usize) -> bool {
        if p >= 4 || !self.slim_card(p, &self.columns()) {
            return false;
        }
        self.band_open[p] = true;
        true
    }

    /// F144: a drag of player `p`'s grid folds a tapped-open band back into the slim strip (where it's scrolled).
    pub(in crate::play::main_menu) fn fold_band(&mut self, p: usize) {
        if let Some(open) = self.band_open.get_mut(p) {
            *open = false;
        }
    }

    /// F147: whether player `p` picks by tapping faces: played by touch, its card picked for by the touch screen's
    /// device (the keyboard's seat, or the computer player it adds) and still picking on the select's grid. A tap on a face shows it on the
    /// card ([`Self::show_face`]); only the card's Confirm button picks it. Pads keep their own flow.
    /// B1147: the touch screen's device is the keyboard's seat or the on-screen pad's: on a phone a press of the pad
    /// (the pause menu, the results) hands the screen's seats to it (B752), and the taps are its from then on.
    pub(in crate::play::main_menu) fn tap_first(&self, p: usize) -> bool {
        p < 4 && self.screen == super::super::Screen::Chars && self.settings_pill_room() && !self.compact(p) && !self.players[p].ready && self.screen_driven() == Some(p)
    }

    /// B1147: the pad whose button art a card draws for pad `e`'s seat: none for the on-screen pad's on a phone worked
    /// by taps alone, which is the touch screen's seat (B1084 draws no keys for it).
    pub(in crate::play::main_menu) fn art_pad(&self, e: Entity) -> Option<Entity> {
        (!(super::super::title_bar::taps_only() && self.takeover_touch() == Some(e))).then_some(e)
    }

    /// B1147: the player the touch screen's taps pick for: the keyboard's seat's, else the on-screen pad's.
    fn screen_driven(&self) -> Option<usize> {
        self.driven(Dev::Keys).or_else(|| self.takeover_touch().and_then(|t| self.driven(Dev::Pad(t))))
    }

    /// F147: player `p` picks by tapping and hasn't tapped a face yet: the card shows no character (its band folded,
    /// "Tap a player" in the strip, no cursor on the grid).
    pub(in crate::play::main_menu) fn face_hidden(&self, p: usize) -> bool {
        self.tap_first(p) && !self.players[p].shown
    }

    /// F147: a face tapped on player `p`'s card: the band shows it whole, with the Confirm button.
    pub(in crate::play::main_menu) fn show_face(&mut self, p: usize) {
        if p < 4 {
            self.players[p].shown = true;
            self.band_open[p] = true;
        }
    }

    /// F147: a real key pressed for the keyboard's card (a tablet's keyboard): it picks as off touch, so the face
    /// shows from then on.
    pub(in crate::play::main_menu) fn keys_show_face(&mut self) {
        if let Some(p) = self.driven(Dev::Keys).filter(|&p| self.face_hidden(p)) {
            self.show_face(p);
        }
    }

    /// F147: whether player `p`'s card has the Confirm button: it picks by tapping, has tapped a face, and this
    /// machine's taps pick for it (`mine`).
    pub(super) fn confirm_button(&self, p: usize, mine: bool) -> bool {
        mine && self.tap_first(p) && self.players[p].shown
    }

    /// Player `p`'s card's columns: [`Self::columns`], slimmed where its card shows the slim strip, its footer a
    /// thumb's height where it has the Confirm button (B1150).
    pub(in crate::play::main_menu) fn card_columns(&self, p: usize) -> Columns {
        let c = self.columns();
        let c = if self.slim_card(p, &c) { c.slimmed() } else { c };
        if self.confirm_button(p, true) { c.confirming() } else { c }
    }

    /// B1150: player `p`'s card's columns `c` with its footer grown for the Confirm button, when the card has it.
    pub(super) fn confirm_room(&self, p: usize, c: &Columns, mine: bool) -> Option<Columns> {
        self.confirm_button(p, mine).then(|| (*c).confirming())
    }

    /// Whether player `p`'s card has the costume's < and > buttons: played by touch, this machine's taps pick for it
    /// (`mine`), not ready, a costume to step to (a computer player on Random: its difficulty), and the band whole (the
    /// slim strip's costume pill takes the taps in its two halves, as off touch).
    pub(super) fn costume_arrows(&self, p: usize, mine: bool) -> bool {
        let pl = self.players[p];
        let steps = if pl.random { self.com_on_random(p) } else { self.costumes(self.who(p)) > 1 };
        mine && self.settings_pill_room() && !pl.ready && steps && !self.slim_card(p, &self.columns())
    }
}

/// The costume's < and > over the bottom corners of player `p`'s thumbnail `[x, y, w, h]`, when the card has them: a
/// round button each, a tap what L1 / R1 do. Each takes taps in `MIN_TAP` each way round its middle, the two kept
/// apart at the thumbnail's middle: on a thumbnail narrower than both, out past its side (over the card's edge,
/// the grades or the costume pill's end, which take no taps then). `lift`: the height of the thumbnail's play style and tier strip (F154a), which the
/// buttons stand over.
pub(super) fn costume_arrows(d: &mut Draw, m: &Menu, p: usize, [x, y, w, h]: [f32; 4], lift: f32, mine: bool) {
    if !m.costume_arrows(p, mine) {
        return;
    }
    // as big as the Favorite button over the same thumbnail, within the thumbnail's halves
    let s = (30.0 * PY).max(28.0).min(w / 2.0 - 6.0 * PX).min(h * 0.4);
    let (inset, by) = (4.0 * PX, y + h - lift - s - 4.0 * PY);
    let size = s * 0.62;
    for (next, bx) in [(false, x + inset), (true, x + w - inset - s)] {
        look::outlined_pill(d, [bx, by, s, s], hex(look::GREY), 2.0);
        let mark = if next { ">" } else { "<" };
        d.centred(mark, bx + s / 2.0, by + (s - size) / 2.0, size, WHITE);
        // the tap: `MIN_TAP` round the button's middle, inside the thumbnail where it fits, never past its middle
        let (tw, th) = (MIN_TAP, MIN_TAP.min(h));
        let mid = bx + s / 2.0 - tw / 2.0;
        // F154b: on a thumbnail narrower than both, parted right of its middle where < would leave the card
        let part = (x + w / 2.0).max(x - PAD * PX + tw);
        let tx = if next { mid.min(x + w - tw).max(part) } else { mid.max(x).min(part - tw) };
        let ty = (by + s / 2.0 - th / 2.0).min(y + h - th);
        d.hit([tx, ty, tw, th], pointer::press(move |k| if next { k.next = true } else { k.prev = true }));
    }
}

/// The slim strip in `top` (a card's top band, folded): the character's `name` and play `style` on the left, the
/// costume and hand pills on the right.
#[allow(clippy::too_many_arguments)]
pub(super) fn strip(d: &mut Draw, m: &Menu, text: &Text, bind: &Bindings, p: usize, [x, y, w, h]: [f32; 4], name: &str, style: Option<&str>, soft: [f32; 3], mine: bool) {
    let pw = (w * 0.6).min(w - 40.0 * PX).max(0.0);
    let room = w - pw - 8.0 * PX;
    let ns = (NAME_S * PY).min(h * 0.8);
    let ss = (STYLE_S * PY).min(ns);
    let sgap = 6.0 * PX;
    let sw = style.map_or(0.0, |st| d.width(st, ss) + sgap);
    let shown = ellipsis(d, name, ns, (room - sw).max(room / 2.0));
    d.text(&shown, x, y + (h - ns) / 2.0, ns, hex(look::INK));
    if let Some(st) = style {
        let sx = x + d.width(&shown, ns) + sgap;
        d.text(&ellipsis(d, st, ss, (x + room - sx).max(0.0)), sx, y + (h - ns) / 2.0 + (ns - ss) * 0.7, ss, soft);
    }
    let ph = (PILL * PY).min(h);
    let view = m.cursor_view(p);
    pills(d, view.as_ref().unwrap_or(m), text, bind, p, [x + w - pw, y + (h - ph) / 2.0, pw, ph], mine);
}

/// The folded strip in `top` before a face is tapped (F147): no character, only the prompt.
pub(super) fn tap_prompt(d: &mut Draw, [x, y, _, h]: [f32; 4], soft: [f32; 3]) {
    let ns = (STYLE_S * PY).min(h * 0.8);
    d.text(TAP_PROMPT, x, y + (h - ns) / 2.0, ns, soft);
}

/// F147: the slim strip's words before a face is tapped.
pub(super) const TAP_PROMPT: &str = "Tap a player";

/// F147: the Confirm button at the right end of player `p`'s footer `[x, y, w, h]` (where "Ready!" shows once it
/// picks), when the card has it: a tap is ✕ on the face shown. B1150: as tall as the footer, which the card grows to a
/// thumb's height for it ([`Columns::confirming`]), and `MIN_TAP` wide twice at least: the button drawn is its tap. On
/// a card too short for its band, grid and footer (a phone on its side) the button stands up no higher than the band's
/// foot, as big as the costume's buttons at least, its tap still `MIN_TAP` high (up over the stats, which take no
/// taps). The width it takes from the footer's line, with its gap.
pub(super) fn confirm(d: &mut Draw, m: &Menu, s: &Seat, p: usize, [x, y, w, h]: [f32; 4], mine: bool) -> f32 {
    if !m.confirm_button(p, mine) {
        return 0.0;
    }
    let [_, ty, _, th] = m.card_columns(p).parts(p).top;
    let bottom = y + h;
    let bh = MIN_TAP.min(bottom - ty - th).max(LEAST_BUTTON).max(h);
    let size = (18.0 * PY).min(bh * 0.6);
    let bw = (d.width(CONFIRM, size) + 28.0 * PX).max(MIN_TAP * 2.0).min(w);
    let (bx, by) = (x + w - bw, bottom - bh);
    rounded(d, [bx, by, bw, bh], 12.0, s.ring, 128.0);
    d.centred(CONFIRM, bx + bw / 2.0, by + (bh - size) / 2.0, size, s.ink);
    let tap = MIN_TAP.max(bh);
    d.hit([bx, bottom - tap, bw, tap], pointer::Act::Press(pointer::OK));
    bw + 8.0 * PX
}

/// B1150: the least height the Confirm button is drawn (menu units): the costume's < and > buttons' size.
pub(super) const LEAST_BUTTON: f32 = 28.0;

/// F147: the Confirm button's word.
pub(super) const CONFIRM: &str = "Confirm";
