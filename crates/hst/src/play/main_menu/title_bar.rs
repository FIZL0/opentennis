//! B810: a menu page's title bar, in the original's shape: a thick band in the page's colour along the top with fine
//! horizontal stripes across the whole width, and the title tab hanging from it set in from the left edge, both its
//! sides slanted, with a white rim over a dark rule along the lower edge of band and tab. The tab is a [`Trap`]
//! (a straight middle and a turned quad along each slant), which the Clubhouse's zoom (`slide::zoom`) also morphs a
//! tile into.

use super::super::widescreen::Anchor;
use super::{Draw, Quad, Tex, WHITE, pointer};

/// The band's fill, then its white rim and the dark rule under that (the tab's edges too), window units.
pub(super) const BAND_FILL: f32 = 14.0;
pub(super) const RING: f32 = 1.75;
pub(super) const RIM: f32 = 1.75;
/// Both edges together: how far a tab's outline reaches past its fill.
pub(super) const EDGE: f32 = RING + RIM;
/// The tab's outer foot (under its dark rule).
pub(super) const FOOT: f32 = 40.0;
/// The tab's sides: across per unit down.
pub(super) const SLANT: f32 = 1.4;
/// The tab's fill at its foot starts this far in; its words, their size; a screen's Back arrow on it.
const FOOT_LEFT: f32 = 44.0;
pub(super) const WORDS: [f32; 2] = [66.0, 5.0];
pub(super) const SIZE: f32 = 30.0;
pub(super) const ARROW: f32 = 42.0;
/// Room right of the words at the foot.
const PAD_RIGHT: f32 = 18.0;
/// The foot corners' patch (`Trap::quads`): how far it reaches out past the foot's corner, in over the middle and up,
/// and its corners (enough to stay inside the slant at any lean up to [`SLANT`]).
const CORNER_OUT: f32 = 1.0;
const CORNER_IN: f32 = 2.0;
const CORNER_UP: f32 = 4.0;
const CORNER_R: f32 = 1.5;
/// The tab's box hangs from above the window's top (its top edge never shows).
const HUNG: f32 = -30.0;
const DARK: [f32; 3] = [15.0; 3];
/// The fine stripes: one this thick every `PITCH` units, black at this alpha.
const PITCH: f32 = 2.0;
const STRIPE: f32 = 0.75;
const STRIPE_ALPHA: f32 = 16.0;

thread_local! {
    /// B813: the words this frame's title tab reads instead of the page's own (`labelled`).
    static LABEL: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    /// F53: the who's-playing chip this frame's title bar shows right of its tab (`chipped`).
    static CHIP: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    /// B952: how far down this frame's title bar is drawn (`dropped`).
    static DROP: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
    /// F135: whether this thread's menus work by taps alone, for the tests (`with_taps`); None: as the
    /// page is played (`step_sys::touch_page`).
    static BACK: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// F135: the touch Back button pinned top-left, before the title tab: its box (window units, pinned to the window's
/// left as the tab is), the arrow's and the words' sizes, and how far the tab moves right to make room for it (its
/// left slant clear of the button's right end by a few units).
const BACK_BOX: [f32; 4] = [8.0, 16.0, 70.0, 24.0];
const BACK_ARROW: f32 = 19.0;
const BACK_WORDS: f32 = 15.0;
const BACK_ROOM: f32 = 74.0;
/// F135: a pop-up panel's Back pill: width, height (its header's).
const PANEL_BACK: [f32; 2] = [56.0, 19.0];

/// F135: whether the menus work by taps alone: a page played by touch, the on-screen pad's face buttons put away
/// (`touch_pad::tucked`). The title bar shows its Back button then, and an open seat says "Tap to join".
pub(super) fn taps_only() -> bool {
    BACK.get().unwrap_or_else(super::step_sys::touch_page)
}

/// F135: runs `f` with the menus worked by taps alone or not (`taps_only`), whatever plays the page: the tests.
#[cfg(test)]
pub(super) fn with_taps<R>(on: bool, f: impl FnOnce() -> R) -> R {
    let was = BACK.replace(Some(on));
    let out = f();
    BACK.set(was);
    out
}

/// F135: how far right the title tab (its words, its Back arrow) sits to make room for the touch Back button; 0 without
/// it.
pub(super) fn lead() -> f32 {
    if taps_only() { BACK_ROOM } else { 0.0 }
}

/// B952: runs `f` (a frame's drawing) with the title bar's foot `dy` window units further down, its band that much
/// taller (reaching up to the window's top) and the tab hung from it as ever: the online lobby's header under the
/// touch pad's shoulder row on a phone on its side.
pub(super) fn dropped<R>(dy: f32, f: impl FnOnce() -> R) -> R {
    let was = DROP.replace(dy.max(0.0));
    let out = f();
    DROP.set(was);
    out
}

/// B1116: where the who's-playing chip's row is under a tab dropped `drop` (`chipped`), if one shows: the tab's side
/// there (`Trap::sides`) is past the chip, as its side lower down isn't (the chip starts at the slant).
pub(super) fn chip_y(drop: f32) -> Option<f32> {
    CHIP.get().map(|_| CHIP_Y + drop)
}

/// B1127: whether `q` is part of the touch Back button (`Draw::back_button`: its pill, arrow and word), wherever a
/// dropped band (`dropped`) moved it down: the slide between two pages that both show it leaves it where it is.
pub(super) fn back_button_quad(q: &super::Quad) -> bool {
    let [x, y, w, h] = BACK_BOX;
    let [qx, qy, qw, qh] = q.dst;
    q.anchor == Anchor::Sides && qx >= x - 2.0 && qx + qw <= x + w + 4.0 && qy >= y - 4.0 && qy + qh <= y + h + 8.0 + BACK_DROP_MAX
}

/// B1127: the most a dropped band (`dropped`) moves the touch Back button down: past the touch pad's shoulder row.
const BACK_DROP_MAX: f32 = 90.0;

/// F53: runs `f` (a frame's drawing) with the title bar showing `chip` (Just me / Friends here / Online) in a white
/// pill right of its tab: a page opened from a Clubhouse mode tile says who's playing.
pub(super) fn chipped<R>(chip: Option<&'static str>, f: impl FnOnce() -> R) -> R {
    let was = CHIP.replace(chip);
    let out = f();
    CHIP.set(was);
    out
}

/// The chip's words' size, its height and top, and the room either side of its words and before it.
const CHIP_SIZE: f32 = 14.0;
const CHIP_H: f32 = 19.0;
const CHIP_Y: f32 = 19.0;
const CHIP_PAD: f32 = 10.0;
const CHIP_GAP: f32 = 6.0;

/// B813: runs `f` (a frame's drawing) with the title tab reading `label` if given: a page opened from a Clubhouse tile
/// wears the tile's name, so the zoom's tab keeps its words from tile to tab.
pub(super) fn labelled<R>(label: Option<&'static str>, f: impl FnOnce() -> R) -> R {
    let was = LABEL.replace(label);
    let out = f();
    LABEL.set(was);
    out
}

/// A box with slanted sides: its fill's top and foot, the fill's left and right at the foot, and how far the sides
/// lean out per unit up (0: a plain box).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Trap {
    pub top: f32,
    pub foot: f32,
    pub left: f32,
    pub right: f32,
    pub slant: f32,
}

impl Trap {
    /// The title tab round words `w` wide.
    pub(super) fn tab(w: f32) -> Self {
        let x = lead();
        Trap { top: HUNG + EDGE, foot: FOOT - EDGE, left: FOOT_LEFT + x, right: WORDS[0] + x + w + PAD_RIGHT, slant: SLANT }
    }

    /// The trap whose outline's bounding box at the foot is `[x, y, w, h]` (the fill inset by [`EDGE`]).
    pub(super) fn from_outer([x, y, w, h]: [f32; 4], slant: f32) -> Self {
        Trap { top: y + EDGE, foot: y + h - EDGE, left: x + EDGE, right: x + w - EDGE, slant }
    }

    /// The fill's left and right at height `y`.
    pub(super) fn sides(&self, y: f32) -> (f32, f32) {
        let d = (self.foot - y).max(0.0) * self.slant;
        (self.left - d, self.right + d)
    }

    /// The shape grown by `grow` all round (a rim layer under the fill), its middle's corners rounded `round + grow`,
    /// in `rgb`: the straight middle and, once the sides lean, a turned quad along each.
    pub(super) fn quads(&self, grow: f32, round: f32, rgb: [f32; 3], anchor: Anchor) -> Vec<Quad> {
        let q = |dst: [f32; 4], angle: f32, round: f32| Quad { tex: Tex::Solid, src: [0.0; 4], dst, rgb, alpha: 128.0, tile: false, anchor, angle, round: [round; 4], rim: 0.0 };
        let (h, g) = (self.foot - self.top, grow);
        let mut out = vec![q([self.left - g, self.top - g, self.right - self.left + 2.0 * g, h + 2.0 * g], 0.0, round + g)];
        let dx = self.slant * h;
        if dx < 0.01 || h <= 0.0 {
            return out;
        }
        let len = dx.hypot(h);
        // inward, a side's quad reaches the corner over its foot; outward, the grown rim
        let deep = dx * h / len;
        let along = (len - 2.0 * round).max(0.0);
        for side in [-1.0f32, 1.0] {
            // the side's top and its unit vectors: down along it, and in across it
            let x0 = if side < 0.0 { self.left - dx } else { self.right + dx };
            let u = [-side * dx / len, h / len];
            let n = [-side * h / len, -dx / len];
            let mid = (deep - g) / 2.0;
            let c = [x0 + u[0] * len / 2.0 + n[0] * mid, self.top + u[1] * len / 2.0 + n[1] * mid];
            let thick = deep + g;
            out.push(q([c[0] - along / 2.0, c[1] - thick / 2.0, along, thick], u[1].atan2(u[0]), 0.0));
            // the foot's corner: a side quad's square end meets the middle there, and its smoothed edge would let the
            // rim under it through in a sliver; a small rounded patch reaching a little out under the slant covers it
            // (rounded so it stays inside the slant; as far out as the lean, none on a plain box)
            let out_by = CORNER_OUT * (self.slant / SLANT).min(1.0);
            let x = if side < 0.0 { self.left - out_by - g } else { self.right - CORNER_IN };
            out.push(q([x, self.foot - CORNER_UP, out_by + g + CORNER_IN, CORNER_UP + g], 0.0, CORNER_R + g));
        }
        out
    }
}

impl Draw<'_> {
    /// B810: the title bar: the band in `band` across the window, the tab hanging from it with `words` outlined white
    /// (a tap on it is Back), both striped. Returns the tab. Span-anchored, as the band is.
    pub(super) fn title_bar(&mut self, words: &str, band: [f32; 3]) -> Trap {
        let anchor = self.anchor;
        self.anchor = Anchor::Span;
        let words = LABEL.get().unwrap_or(words);
        let w = self.width(words, SIZE);
        let drop = DROP.get();
        let (quads, hits) = (self.out.len(), self.hits.len());
        let mut tab = Trap::tab(w);
        // the outlines first, each as one shape with the band's edge (dark under white), then the fills over them
        for (grow, rgb) in [(EDGE, DARK), (RING, WHITE)] {
            self.q(Tex::Solid, [0.0; 4], [0.0, BAND_FILL, 640.0, grow], rgb, 128.0);
            self.out.extend(tab.quads(grow, 0.0, rgb, Anchor::Span));
        }
        // B952: dropped, the band reaches up to the window's top behind what's over it, the tab hung from inside it
        self.q(Tex::Solid, [0.0; 4], [0.0, -drop, 640.0, BAND_FILL + drop], band, 128.0);
        self.out.extend(tab.quads(0.0, 0.0, band, Anchor::Span));
        // the stripes: across the band, then each row of the tab between its sides
        let mut y = 1.0 - drop;
        while y + STRIPE <= tab.foot {
            let (l, r) = if y < BAND_FILL { (0.0, 640.0) } else { tab.sides(y + STRIPE / 2.0) };
            self.q(Tex::Solid, [0.0; 4], [l, y, r - l, STRIPE], [0.0; 3], STRIPE_ALPHA);
            y += PITCH;
        }
        let start = self.out.len();
        let x = WORDS[0] + lead();
        self.text(words, x + 2.0, WORDS[1] + 2.0, SIZE, [0.0; 3]);
        self.out[start..].iter_mut().for_each(|q| q.alpha = 40.0);
        self.outlined(|d| d.text(words, x, WORDS[1], SIZE, WHITE));
        // B221: the tab is Back for the pointer
        let (_, right) = tab.sides(BAND_FILL);
        self.hit([-30.0, -30.0, right + 30.0, FOOT + 30.0], pointer::press(|k| k.back = true));
        // F135: on touch, a clear Back button before it
        if taps_only() {
            self.back_button();
        }
        // F53: who's playing, right of the tab under the band; what sits right of the tab (`look::top`'s pills) moves
        // along past it
        if let Some(chip) = CHIP.get() {
            let w = self.width(chip, CHIP_SIZE) + 2.0 * CHIP_PAD;
            let x = tab.sides(CHIP_Y).1 + CHIP_GAP;
            self.pill_at([x, CHIP_Y, w, CHIP_H], [DARK, WHITE, WHITE], 128.0);
            self.label(chip, x + w / 2.0, CHIP_Y + (CHIP_H - CHIP_SIZE) / 2.0, CHIP_SIZE, w - 8.0, DARK);
            tab.right += w + CHIP_GAP;
        }
        if drop > 0.0 {
            self.out[quads..].iter_mut().for_each(|q| q.dst[1] += drop);
            self.hits[hits..].iter_mut().for_each(|h| h.rect[1] += drop);
            (tab.top, tab.foot) = (tab.top + drop, tab.foot + drop);
        }
        self.anchor = anchor;
        tab
    }

    /// F56: the who's-playing chip (`chipped`) on a page whose title is plain words on its top bar (the select, the
    /// confirm): right of words ending at `x`, centred on `mid`, at scale `k` (the page's units per window unit
    /// down). Drawn only where it ends before `room` (the top bar's next pill's left), so it never crowds one off a
    /// narrow view. Whether it was drawn.
    pub(super) fn title_chip(&mut self, x: f32, mid: f32, room: f32, k: f32) -> bool {
        let Some(chip) = CHIP.get() else { return false };
        let (size, h, gap) = (CHIP_SIZE * k, CHIP_H * k, CHIP_GAP * k);
        let w = self.width(chip, size) + 2.0 * CHIP_PAD * k;
        let x = x + 2.0 * gap;
        if x + w + gap > room {
            return false;
        }
        let y = mid - h / 2.0;
        self.pill_at([x, y, w, h], [DARK, WHITE, WHITE], 128.0);
        self.label(chip, x + w / 2.0, y + (h - size) / 2.0, size, w - 8.0 * k, DARK);
        true
    }

    /// The Back arrow some screens show on their title tab, before the words. F135: not with the touch Back button,
    /// which says it.
    pub(super) fn title_arrow(&mut self) {
        if taps_only() {
            return;
        }
        let anchor = self.anchor;
        self.anchor = Anchor::Span;
        // B1116: on the tab where the band is dropped (`dropped`)
        self.outlined(|d| d.text("<", ARROW, WORDS[1] + DROP.get(), SIZE, WHITE));
        self.anchor = anchor;
    }

    /// F135: the touch Back button: "< Back" in a yellow pill with a dark rim (the lobby screens' back pill's look,
    /// `frame::back_pill`), pinned top-left under the band before the title tab; a tap on it (or near it, out to the
    /// window's corner) is Back, as ○ was. Pinned to the window's side, not part of the tab: the Clubhouse's zoom
    /// leaves it with the page.
    fn back_button(&mut self) {
        let anchor = self.anchor;
        self.anchor = Anchor::Sides;
        let r @ [x, y, w, h] = BACK_BOX;
        self.back_pill_in(r);
        // (a hit's box is left, top, width, height: from 30 past the window's corner to a little past the pill)
        self.hit([-30.0, -30.0, x + w + 34.0, y + h + 38.0], pointer::press(|k| k.back = true));
        self.anchor = anchor;
    }

    /// The Back pill's look in box `r` (its arrow and word scaled to its height).
    fn back_pill_in(&mut self, r: [f32; 4]) {
        let [x, y, w, h] = r;
        let s = h / BACK_BOX[3];
        self.pill_at(r, [DARK, WHITE, [128.0, 110.0, 20.0]], 128.0);
        self.text("<", x + 7.0 * s, y + (h - BACK_ARROW * s) / 2.0, BACK_ARROW * s, DARK);
        self.label(super::frame::BACK_WORDS, x + w / 2.0 + 6.0 * s, y + (h - BACK_WORDS * s) / 2.0, BACK_WORDS * s, w - 26.0 * s, DARK);
    }

    /// F135: on touch, a pop-up panel's own Back at its header's left (`x`, `y` its top-left, as the court and umpire
    /// pickers, which cover the screen's Back): a tap is ○. Returns how far right the panel's title starts past `x`
    /// (0 off touch, no pill).
    pub(super) fn panel_back(&mut self, x: f32, y: f32) -> f32 {
        if !taps_only() {
            return 0.0;
        }
        let r @ [_, _, w, h] = [x, y, PANEL_BACK[0], PANEL_BACK[1]];
        self.back_pill_in(r);
        self.hit([x - 8.0, y - 8.0, w + 14.0, h + 12.0], pointer::press(|k| k.back = true));
        w + 8.0
    }
}

#[cfg(test)]
#[path = "touch_back_tests.rs"]
mod touch_back_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a turned quad's corners land on the screen (turned clockwise about its centre, y down).
    fn corners(q: &Quad) -> [[f32; 2]; 4] {
        let [x, y, w, h] = q.dst;
        let (c, s) = (q.angle.cos(), q.angle.sin());
        let (cx, cy) = (x + w / 2.0, y + h / 2.0);
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[a, b]| {
            let (px, py) = (a * w / 2.0, b * h / 2.0);
            [cx + px * c - py * s, cy + px * s + py * c]
        })
    }

    /// Whether `p` is inside the trap grown by `g` (within `eps`).
    fn inside(t: &Trap, g: f32, [x, y]: [f32; 2], eps: f32) -> bool {
        if y > t.foot + g + eps || y < t.top - g - eps * 50.0 {
            return false;
        }
        let (l, r) = t.sides(y.min(t.foot));
        // grown along the slant's normal: g / cos across
        let k = (1.0 + t.slant * t.slant).sqrt();
        x >= l - g * k - eps && x <= r + g * k + eps
    }

    #[test]
    fn side_quads_stay_inside_the_shape() {
        let t = Trap::tab(120.0);
        for g in [0.0, RING, EDGE] {
            let qs = t.quads(g, 0.0, WHITE, Anchor::Span);
            assert_eq!(qs.len(), 5);
            for q in qs[1..].iter().filter(|q| q.angle != 0.0) {
                for p in corners(q) {
                    // a side quad pokes out only above the tab's top (off the window, under the band)
                    assert!(p[1] < t.top + 0.01 || inside(&t, g, p, 0.05), "{g} {p:?} {q:?}");
                }
            }
        }
    }

    /// The foot corners' patches, rounded, stay inside the slanted sides at any lean and rim.
    #[test]
    fn corner_patches_stay_inside_the_slant() {
        for lean in [0.2, 0.7, 1.0] {
            let t = Trap { slant: SLANT * lean, ..Trap::tab(120.0) };
            for g in [0.0, RING, EDGE] {
                let qs = t.quads(g, 0.0, WHITE, Anchor::Span);
                let len = t.slant.hypot(1.0);
                for q in qs[1..].iter().filter(|q| q.angle == 0.0) {
                    let [x, y, w, h] = q.dst;
                    let r = q.round[0];
                    // the outer bottom corner's circle, its distance in from the (grown) slant through the foot corner
                    let left = x < t.left;
                    let c = if left { [x + r, y + h - r] } else { [x + w - r, y + h - r] };
                    let d = if left { ((c[0] - t.left) + t.slant * (t.foot - c[1])) / len } else { ((t.right - c[0]) + t.slant * (t.foot - c[1])) / len };
                    assert!(d + g >= r - 0.01, "{lean} {g} {q:?} {d}");
                    assert!(y + h <= t.foot + g + 0.001);
                }
            }
        }
    }

    #[test]
    fn side_quads_cover_the_slanted_corners() {
        let t = Trap::tab(120.0);
        let qs = t.quads(0.0, 0.0, WHITE, Anchor::Span);
        // points just inside each slant, between the top and the foot, are under a side quad
        for y in [0.0, 10.0, 20.0, 30.0, 36.0] {
            let (l, r) = t.sides(y);
            for x in [l + 0.3, r - 0.3] {
                let covered = qs.iter().any(|q| {
                    let c = corners(q);
                    // inside a convex quad: on the same side of all four edges
                    (0..4).all(|i| {
                        let (a, b) = (c[i], c[(i + 1) % 4]);
                        (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) >= -1e-3
                    })
                });
                assert!(covered, "{x} {y}");
            }
        }
    }

    #[test]
    fn a_plain_box_has_no_side_quads() {
        let t = Trap::from_outer([10.0, 100.0, 178.0, 68.0], 0.0);
        let qs = t.quads(EDGE, 9.0, WHITE, Anchor::Centre);
        assert_eq!(qs.len(), 1);
        assert_eq!(qs[0].dst, [10.0, 100.0, 178.0, 68.0]);
    }

    #[test]
    fn the_tab_is_set_in_from_the_left() {
        let t = Trap::tab(100.0);
        let (l, r) = t.sides(BAND_FILL);
        assert!(l > 8.0 && l < t.left && r > t.right, "{l} {r}");
        // the words sit inside the tab at its foot, the Back arrow before them, well in from the slant at its middle
        assert!(WORDS[0] > t.left && ARROW > t.sides(WORDS[1] + SIZE / 2.0).0 + 10.0 && ARROW < WORDS[0]);
    }
}
