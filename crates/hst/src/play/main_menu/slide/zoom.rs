//! F47 (concept K12, option C): the move between a Clubhouse tile and the page it opens. Opening, the tile shrinks
//! and morphs into the page's title tab on a spring while the title bar wipes across from the left, the tile's name
//! flies up into the tab, the home screen slides out to the left as it fades, and the page's panels slide in from the
//! right top to bottom. Back plays it in reverse into the same tile. The page's title band and tab wear the tile's
//! colour (`recolour`), so the colour carries straight through.
//!
//! Like the plain slide it works on the frame's quads, not the layout: the page's wall, title band, title tab and
//! panels are told apart by where they sit (`split`), so no screen's layout knows about it.

use super::super::super::widescreen::Anchor;
use super::super::title_bar::{self, EDGE, RING, SLANT, Trap};
use super::super::{Quad, Tex};

/// A home tile a page opens from: what the zoom needs of it. Rects are on the centred 4:3 screen (`Anchor::Centre`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Tile {
    /// The tile's box as drawn chosen (grown).
    pub rect: [f32; 4],
    pub hue: [f32; 3],
    /// Where its name's words start, and their size.
    pub name: [f32; 2],
    pub size: f32,
    /// The window's top left on the centred screen (the menu view's left and top): where a title band (`Anchor::Span`)
    /// starts.
    pub origin: [f32; 2],
}

/// The tile's corner.
const TILE_R: f32 = 14.0;
/// The title tab's foot and its words' place and size (`Draw::title_bar`), window units from its top left.
const TAB_FOOT: f32 = title_bar::FOOT;
const TAB_WORDS: [f32; 2] = title_bar::WORDS;
const TAB_SIZE: f32 = title_bar::SIZE;
const INK: [f32; 3] = [15.0; 3];
const WHITE: [f32; 3] = [128.0; 3];
const GOLD: [f32; 3] = [128.0, 112.0, 30.0];
/// How far panels travel as they slide (8 % of the 640-unit screen).
const TRAVEL: f32 = 51.2;

/// Frames (60 Hz) of each part, from the press (the tile's squash, `clubhouse::PRESS`, has already played).
mod open {
    /// The tile's morph into the tab.
    pub const MORPH: f32 = 26.4;
    /// The bar's wipe across: from, for.
    pub const WIPE: (f32, f32) = (7.2, 19.2);
    /// The home screen sliding out.
    pub const OUT: f32 = 13.2;
    /// The page's panels: the top one from, the bottom one later by, each for.
    pub const IN: (f32, f32, f32) = (9.6, 6.6, 20.4);
}
mod close {
    pub const MORPH: f32 = 25.2;
    pub const WIPE: f32 = 15.6;
    /// The page's panels leaving: the bottom one first, the top one later by, each for.
    pub const OUT: (f32, f32) = (3.0, 10.8);
    /// The home screen coming back: from, for.
    pub const IN: (f32, f32) = (7.2, 18.0);
}

/// Springs as SwiftUI defines them: a duration (ms) and a bounce.
const OPEN_SPRING: (f32, f32) = (420.0, 0.2);
const CLOSE_SPRING: (f32, f32) = (400.0, 0.12);

/// A zoom under way.
#[derive(Clone, Debug)]
pub(in super::super) struct Zoom {
    pub tile: Tile,
    /// Back to the home screen (the tab into the tile), not out of it.
    pub back: bool,
}

impl Zoom {
    /// Frames it takes.
    pub(in super::super) fn len(&self) -> f32 {
        if self.back { close::MORPH.max(close::IN.0 + close::IN.1) } else { open::MORPH.max(open::IN.0 + open::IN.1 + open::IN.2) }
    }

    /// The frame `t` frames in: `old` the screen being left as last drawn, `new` the one coming.
    pub(in super::super) fn frame(&self, t: f32, old: &[Quad], new: Vec<Quad>) -> Vec<Quad> {
        if self.back { self.closing(t, old, new) } else { self.opening(t, old, new) }
    }

    fn opening(&self, t: f32, old: &[Quad], new: Vec<Quad>) -> Vec<Quad> {
        let tile = &self.tile;
        let (tab, parts) = split(&new);
        let landed = t >= open::MORPH || tab.is_none();
        let mut out: Vec<Quad> = parts.iter().filter(|(p, _)| *p == Part::Back).map(|(_, q)| *q).collect();
        // the home screen slides out to the left as it fades, its tile gone (the morph is it)
        let e = ease_in(t / open::OUT);
        if e < 1.0 {
            out.extend(old.iter().filter(|q| !on_tile(q, tile)).map(|q| moved(*q, -TRAVEL * e, 1.0 - e)));
        }
        let window = 640.0 - 2.0 * tile.origin[0];
        let wipe = ease_out((t - open::WIPE.0) / open::WIPE.1);
        let (from, by, len) = open::IN;
        let mut words = Vec::new();
        for (part, q) in parts {
            match part {
                Part::Back => {}
                Part::Band => out.push(wiped(q, tile.origin, window, wipe)),
                Part::Tab if !landed && q.tex == Tex::Font => words.push(q),
                Part::Tab if !landed => {}
                Part::Tab => out.push(q),
                // the page's panels slide in from the right, top to bottom
                Part::Rest => {
                    let e = ease_out((t - from - by * (q.dst[1] / 448.0).clamp(0.0, 1.0)) / len);
                    out.push(moved(q, TRAVEL * (1.0 - e), e));
                }
            }
        }
        if let Some(tab) = tab.filter(|_| !landed) {
            let s = spring((t / open::MORPH).min(1.0), OPEN_SPRING);
            let tab = centred(tab, tile.origin);
            out.extend(morph(lerp4(tile.rect, tab, s), s, lerp3(GOLD, WHITE, s), tile.hue));
            // the tile's name hands over to the page's title as it lands
            let f = handover(t / open::MORPH);
            out.extend(flown(old, tile, s).into_iter().map(|q| moved(q, 0.0, 1.0 - f)));
            out.extend(words.into_iter().map(|q| moved(q, 0.0, f)));
        }
        out
    }

    fn closing(&self, t: f32, old: &[Quad], new: Vec<Quad>) -> Vec<Quad> {
        let tile = &self.tile;
        let (tab, parts) = split(old);
        let landed = t >= close::MORPH;
        let mut out = Vec::new();
        // the page's panels leave to the right, the bottom one first; its tab is the morph now
        let (by, len) = close::OUT;
        let mut band = Vec::new();
        let mut words = Vec::new();
        let window = 640.0 - 2.0 * tile.origin[0];
        let wipe = 1.0 - ease_in(t / close::WIPE);
        for (part, q) in parts {
            match part {
                Part::Back => out.push(q),
                Part::Band if wipe > 0.0 => band.push(wiped(q, tile.origin, window, wipe)),
                Part::Tab if q.tex == Tex::Font => words.push(q),
                Part::Band | Part::Tab => {}
                Part::Rest => {
                    let e = ease_in((t - by * (1.0 - (q.dst[1] / 448.0).clamp(0.0, 1.0))) / len);
                    if e < 1.0 {
                        out.push(moved(q, TRAVEL * e, 1.0 - e));
                    }
                }
            }
        }
        // the home screen comes back from the left, its tile waiting for the morph to land
        let e = ease_out((t - close::IN.0) / close::IN.1);
        out.extend(new.iter().filter(|q| landed || !on_tile(q, tile)).map(|q| moved(*q, -TRAVEL * (1.0 - e), e)));
        out.extend(band);
        if let Some(tab) = tab.filter(|_| !landed) {
            let s = spring((t / close::MORPH).min(1.0), CLOSE_SPRING);
            let tab = centred(tab, tile.origin);
            out.extend(morph(lerp4(tab, tile.rect, s), 1.0 - s, lerp3(WHITE, GOLD, s), tile.hue));
            // the page's title hands over to the tile's name as it leaves the tab
            let f = handover(1.0 - t / close::MORPH);
            out.extend(words.into_iter().map(|q| moved(q, 0.0, f)));
            out.extend(flown(&new, tile, 1.0 - s).into_iter().map(|q| moved(q, 0.0, 1.0 - f)));
        }
        out
    }

    /// The new screen's x shift once its motion has started (the 3D cards ride it; `previews.rs`).
    pub(in super::super) fn incoming(&self, t: f32) -> Option<f32> {
        if self.back {
            (t >= close::IN.0).then(|| -TRAVEL * (1.0 - ease_out((t - close::IN.0) / close::IN.1)))
        } else {
            let (from, by, len) = open::IN;
            (t >= from).then(|| TRAVEL * (1.0 - ease_out((t - from - by / 2.0) / len)))
        }
    }

    /// Whether the leaving home screen is still mostly there (its 3D card rides it at full opacity until the screen
    /// has half faded).
    pub(in super::super) fn leaving(&self, t: f32) -> bool {
        !self.back && ease_in(t / open::OUT) < 0.5
    }
}

/// A page's quad's part: a wall (a full-height `Span` quad), the title band along the top, the title tab (its words
/// too), or the rest.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Back,
    Band,
    Tab,
    Rest,
}

/// A page's quads, in their order, each with its part; and the title tab's box (window units), if it has one.
fn split(quads: &[Quad]) -> (Option<[f32; 4]>, Vec<(Part, Quad)>) {
    // along the top: its middle above the tab's foot, and no taller than the tab (words' cells reach past it a little)
    let title = |q: &Quad| q.anchor == Anchor::Span && q.dst[1] + q.dst[3] / 2.0 < TAB_FOOT && q.dst[3] <= 2.0 * TAB_FOOT;
    // the tab's box: what hangs from above the window's top (its slices and its bleed strips past the safe area)
    // (its middles: B810's turned side quads lean out past them)
    let hung: Vec<&Quad> = quads.iter().filter(|q| title(q) && q.dst[1] < 0.0 && q.tex != Tex::Font && q.angle == 0.0).collect();
    let tab = (!hung.is_empty()).then(|| {
        let l = hung.iter().map(|q| q.dst[0]).fold(f32::MAX, f32::min);
        let r = hung.iter().map(|q| q.dst[0] + q.dst[2]).fold(f32::MIN, f32::max);
        let t = hung.iter().map(|q| q.dst[1]).fold(f32::MAX, f32::min);
        [l, t, r - l, TAB_FOOT - t]
    });
    let part = |q: &Quad| {
        if q.anchor == Anchor::Span && q.dst[1] <= 0.0 && q.dst[3] >= 448.0 {
            Part::Back
        } else if title(q) && q.dst[0] <= 0.0 && q.dst[0] + q.dst[2] >= 640.0 && q.dst[1] >= 0.0 {
            Part::Band
        } else if title(q) && tab.is_some_and(|[l, _, w, _]| q.dst[0] < l + w) {
            Part::Tab
        } else {
            Part::Rest
        }
    };
    (tab, quads.iter().map(|q| (part(q), *q)).collect())
}

/// A screen's title band and tab in the tile's colour: its `Span` quads along the top filled the band's colour.
pub(in super::super) fn recolour(quads: &mut [Quad], hue: [f32; 3]) {
    let Some(band) = quads.iter().find(|q| q.anchor == Anchor::Span && q.tex == Tex::Solid && q.dst == [0.0, 0.0, 640.0, title_bar::BAND_FILL]).map(|q| q.rgb) else { return };
    for q in quads.iter_mut().filter(|q| q.anchor == Anchor::Span && q.rgb == band && q.dst[1] < TAB_FOOT && q.dst[3] < 448.0) {
        q.rgb = hue;
    }
}

/// Whether `q` is part of the tile (its box, rim, words): on the centred screen and inside the tile's box with room
/// for its rim and breathing.
fn on_tile(q: &Quad, tile: &Tile) -> bool {
    let [x, y, w, h] = tile.rect;
    let m = 14.0;
    q.anchor == Anchor::Centre && q.dst[0] >= x - m && q.dst[1] >= y - m && q.dst[0] + q.dst[2] <= x + w + m && q.dst[1] + q.dst[3] <= y + h + m
}

/// The tile's name in `quads` flown `s` of the way from the tile to the tab's words, growing to their size.
fn flown(quads: &[Quad], tile: &Tile, s: f32) -> Vec<Quad> {
    let [x, _, w, _] = tile.rect;
    let [nx, ny] = tile.name;
    let to = [tile.origin[0] + TAB_WORDS[0], tile.origin[1] + TAB_WORDS[1]];
    let at = [nx + (to[0] - nx) * s, ny + (to[1] - ny) * s];
    let k = 1.0 + (TAB_SIZE / tile.size - 1.0) * s;
    quads
        .iter()
        .filter(|q| q.tex == Tex::Font && q.anchor == Anchor::Centre)
        .filter(|q| {
            let (cx, cy) = (q.dst[0] + q.dst[2] / 2.0, q.dst[1] + q.dst[3] / 2.0);
            cx >= x && cx <= x + w && cy >= ny && cy <= ny + tile.size
        })
        .map(|q| {
            let mut q = *q;
            q.dst = [at[0] + (q.dst[0] - nx) * k, at[1] + (q.dst[1] - ny) * k, q.dst[2] * k, q.dst[3] * k];
            q
        })
        .collect()
}

/// The box between the tile and the tab, its outline at `rect`, `s` of the way to the tab's shape: the dark rim, the
/// ring and the fill, each grown over the next (B810: `title_bar::Trap`). At 0 it is the tile as drawn (`Draw::box3`,
/// its rounded corners); its sides lean out to the tab's slant and its corners square up as it goes (the lean late,
/// so the turned side quads' tops stay small while the box's top still shows).
fn morph(rect: [f32; 4], s: f32, ring: [f32; 3], fill: [f32; 3]) -> Vec<Quad> {
    let s = s.clamp(0.0, 1.0);
    let round = crate::play::pill::box_layers(rect, TILE_R)[2].radius * (1.0 - s);
    let shape = Trap::from_outer(rect, SLANT * s * s * s);
    [(EDGE, INK), (RING, ring), (0.0, fill)].into_iter().flat_map(|(g, rgb)| shape.quads(g, round, rgb, Anchor::Centre)).collect()
}

/// A title band quad wiped `s` across the window from its left, on the centred screen (where it can be any width).
fn wiped(mut q: Quad, origin: [f32; 2], window: f32, s: f32) -> Quad {
    if s >= 1.0 {
        return q;
    }
    q.anchor = Anchor::Centre;
    q.dst = [origin[0], origin[1] + q.dst[1], window * s.max(0.0), q.dst[3]];
    q
}

/// A tab's box in window units on the centred screen.
fn centred([x, y, w, h]: [f32; 4], origin: [f32; 2]) -> [f32; 4] {
    [origin[0] + x, origin[1] + y, w, h]
}

/// `q` moved `dx` across (unless a wall or bar) and faded to `a` of its alpha.
fn moved(mut q: Quad, dx: f32, a: f32) -> Quad {
    if q.anchor != Anchor::Span {
        q.dst[0] += dx;
    }
    q.alpha *= a.clamp(0.0, 1.0);
    q
}

/// How far the flying name has handed over to the tab's own words, `p` (0–1) of the way through the morph: over its
/// last 30 %.
fn handover(p: f32) -> f32 {
    ease(((p - 0.7) / 0.3).clamp(0.0, 1.0))
}

fn ease(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn ease_in(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x
}

fn ease_out(x: f32) -> f32 {
    let x = 1.0 - x.clamp(0.0, 1.0);
    1.0 - x * x * x
}

/// A spring's position `p` (0–1) of the way through: duration `d` ms, `bounce` (ω = 2π / d, ζ = 1 − bounce).
fn spring(p: f32, (d, bounce): (f32, f32)) -> f32 {
    if p >= 1.0 {
        return 1.0;
    }
    let t = p.max(0.0) * d;
    let (z, w) = (1.0 - bounce, std::f32::consts::TAU / d);
    let wd = w * (1.0 - z * z).sqrt();
    1.0 - (-z * w * t).exp() * ((wd * t).cos() + z * w / wd * (wd * t).sin())
}

fn lerp3(a: [f32; 3], b: [f32; 3], s: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * s)
}

fn lerp4(a: [f32; 4], b: [f32; 4], s: f32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(tex: Tex, anchor: Anchor, dst: [f32; 4], rgb: [f32; 3]) -> Quad {
        Quad { tex, src: [0.0; 4], dst, rgb, alpha: 128.0, tile: false, anchor, angle: 0.0, round: [0.0; 4], rim: 0.0 }
    }

    /// A rounded box layer (B798: boxes are whole rounded quads).
    fn rounded(anchor: Anchor, dst: [f32; 4], rgb: [f32; 3]) -> Quad {
        Quad { round: [16.0; 4], ..quad(Tex::Solid, anchor, dst, rgb) }
    }

    fn boxy(q: &Quad) -> bool {
        q.tex == Tex::Solid && q.round != [0.0; 4]
    }

    const BAND: [f32; 3] = [40.0, 70.0, 105.0];
    const HUE: [f32; 3] = [60.0, 100.0, 50.0];

    /// A page: wall, band, tab (box and words), one panel.
    fn page() -> Vec<Quad> {
        vec![
            quad(Tex::Sheet(0), Anchor::Span, [0.0, 0.0, 640.0, 448.0], WHITE),
            quad(Tex::Solid, Anchor::Span, [0.0, 0.0, 640.0, 14.0], BAND),
            rounded(Anchor::Span, [-30.0, -30.0, 200.0, 70.0], BAND),
            quad(Tex::Font, Anchor::Span, [38.0, 3.0, 22.0, 38.0], WHITE),
            quad(Tex::Solid, Anchor::Centre, [100.0, 200.0, 200.0, 100.0], [90.0; 3]),
        ]
    }

    fn tile() -> Tile {
        Tile { rect: [20.0, 100.0, 178.0, 68.0], hue: HUE, name: [32.0, 110.0], size: 22.0, origin: [-100.0, 0.0] }
    }

    /// The home screen: a backdrop, the tile and its name.
    fn home() -> Vec<Quad> {
        vec![
            quad(Tex::Solid, Anchor::Centre, [-100.0, 0.0, 840.0, 448.0], [30.0; 3]),
            rounded(Anchor::Centre, [20.0, 100.0, 178.0, 68.0], HUE),
            quad(Tex::Font, Anchor::Centre, [32.0, 110.0, 15.0, 22.0], WHITE),
        ]
    }

    #[test]
    fn splits_a_page() {
        let (tab, parts) = split(&page());
        assert_eq!(parts.iter().map(|p| p.0).collect::<Vec<_>>(), [Part::Back, Part::Band, Part::Tab, Part::Tab, Part::Rest]);
        assert_eq!(tab, Some([-30.0, -30.0, 200.0, 70.0]));
    }

    #[test]
    fn recolours_band_and_tab_only() {
        let mut q = page();
        recolour(&mut q, HUE);
        assert_eq!(q.iter().map(|q| q.rgb == HUE).collect::<Vec<_>>(), [false, true, true, false, false]);
    }

    #[test]
    fn spring_settles_with_a_little_overshoot() {
        assert_eq!(spring(0.0, OPEN_SPRING), 0.0);
        assert_eq!(spring(1.0, OPEN_SPRING), 1.0);
        let peak = (0..100).map(|i| spring(i as f32 / 100.0, OPEN_SPRING)).fold(0.0, f32::max);
        assert!(peak > 1.0 && peak < 1.05, "{peak}");
    }

    /// Opening: the tile's box morphs into the tab, the name flies, the home slides out; once landed the page is as
    /// drawn.
    #[test]
    fn opens_from_the_tile_into_the_tab() {
        let z = Zoom { tile: tile(), back: false };
        let first = z.frame(0.0, &home(), page());
        // the morph starts as the tile's box, in its colour, and the name is at the tile's
        assert!(first.iter().any(|q| boxy(q) && q.rgb == HUE && q.anchor == Anchor::Centre));
        // B798: the layers are inset whole quads, so the outer rim is the one at the tile's edge
        let rim: Vec<&Quad> = first.iter().filter(|q| boxy(q) && q.rgb == INK && q.anchor == Anchor::Centre).collect();
        let l = rim.iter().map(|q| q.dst[0]).fold(f32::MAX, f32::min);
        assert!((l - 20.0).abs() < 0.01, "{l}");
        assert!(first.iter().any(|q| q.tex == Tex::Font && q.dst[..2] == [32.0, 110.0]));
        // the page's tab waits for it; the band hasn't started across
        assert!(!first.iter().any(|q| q.anchor == Anchor::Span && boxy(q)));
        let mid = z.frame(open::MORPH / 2.0, &home(), page());
        let band = mid.iter().find(|q| q.dst[3] == 14.0).unwrap();
        assert!(band.dst[0] == -100.0 && band.dst[2] > 0.0 && band.dst[2] < 840.0);
        // the home's backdrop sliding left
        let early = z.frame(open::OUT / 2.0, &home(), page());
        assert!(early.iter().any(|q| q.dst[3] == 448.0 && q.anchor == Anchor::Centre && q.dst[0] < -100.0));
        let end = z.frame(z.len(), &home(), page());
        assert_eq!(end, page());
    }

    #[test]
    fn closes_back_into_the_tile() {
        let z = Zoom { tile: tile(), back: true };
        let first = z.frame(0.0, &page(), home());
        // the page's tab is gone at once, the morph in its place; the home's tile waits
        assert!(!first.iter().any(|q| q.anchor == Anchor::Span && boxy(q)));
        assert!(!first.iter().any(|q| q.anchor == Anchor::Centre && boxy(q) && q.dst == [20.0, 100.0, 178.0, 68.0]));
        let end = z.frame(z.len(), &page(), home());
        // the page's wall stays under the home's backdrop until the next frame drops the old screen
        assert_eq!(&end[1..], home().as_slice());
    }
}
