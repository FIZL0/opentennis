//! F47 (concept K12, option C): the move between a Clubhouse tile and the page it opens. Opening, the tile shrinks
//! and morphs into the page's title tab on a spring while the title bar wipes across from the left, the tile's name
//! flies up into the tab, the home screen slides out to the left as it fades, and the page's panels slide in from the
//! right top to bottom. Back plays it in reverse into the same tile. The page's title band and tab wear the tile's
//! colour (`recolour`), so the colour carries straight through.
//!
//! Like the plain slide it works on the frame's quads, not the layout: the page's wall, title band, title tab and
//! panels are told apart by where they sit (`split`), so no screen's layout knows about it.
//!
//! B809: Back (or the tile again) while it plays turns it round where it is (`turn`), so it never snaps; the morph
//! starts from the tile's box as it breathes; the moving band and tab carry on past the safe area to the window's
//! edges as the drawn ones do (`Bleed` walls: `Anchor::Span` flat quads), and they follow the view's top left this
//! frame (`origin`, the menu's view: a portrait window, a phone's insets, the Menu Size the page lays out at).
//!
//! B813: one continuous morph. The page's tab reads the tile's name (`Slide::label`), and the morph is that tab: each
//! of its layers (rims, fill, stripes, words) drawn where the page draws it, morphed from the tile's on a spring that
//! lands on 1 exactly, so the last frame of the morph is the page's tab as drawn and the first the tile as drawn. The
//! name never swaps: the tab's own words fly from the tile's name at its size.

use super::super::super::widescreen::Anchor;
use super::super::title_bar::{self, EDGE, RING, SLANT, Trap};
use super::super::{Quad, Tex};

/// A home tile a page opens from: what the zoom needs of it. Rects are on the centred 4:3 screen (`Anchor::Centre`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Tile {
    /// The tile's box as drawn chosen (grown, and breathing).
    pub rect: [f32; 4],
    pub hue: [f32; 3],
    /// Where its name's words start, and their size.
    pub name: [f32; 2],
    pub size: f32,
    /// B813: its name, which the page it opens wears on its title tab (`title_bar::labelled`).
    pub label: &'static str,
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
/// Where a `Span` quad's right edge stops being its own (`widescreen::place`: one reaching 640 runs to the window's
/// right edge), less a hair.
const SPAN_RIGHT: f32 = 639.99;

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
    /// B809: where on its own clock it starts, and whether it plays backwards from there (turned round mid-way).
    pub start: f32,
    pub turned: bool,
    /// B841: whether its tile is still the chosen one (drawn in its gold border); the cursor can leave it while the
    /// zoom heads home.
    pub lit: bool,
}

impl Zoom {
    /// A zoom from its start: out of `tile`, or `back` into it.
    pub(in super::super) fn new(tile: Tile, back: bool) -> Self {
        Zoom { tile, back, start: 0.0, turned: false, lit: true }
    }

    /// Frames it takes, played whole.
    fn whole(&self) -> f32 {
        if self.back { close::MORPH.max(close::IN.0 + close::IN.1) } else { open::MORPH.max(open::IN.0 + open::IN.1 + open::IN.2) }
    }

    /// Frames it takes from where it starts.
    pub(in super::super) fn len(&self) -> f32 {
        if self.turned { self.start } else { self.whole() - self.start }
    }

    /// Its own clock `t` frames after it started.
    fn clock(&self, t: f32) -> f32 {
        if self.turned { self.start - t } else { self.start + t }
    }

    /// B809: the same zoom turned round `t` frames in, playing back from the frame on screen.
    pub(in super::super) fn turn(&self, t: f32) -> Zoom {
        Zoom { start: self.clock(t).clamp(0.0, self.whole()), turned: !self.turned, ..self.clone() }
    }

    /// The frame `t` frames in: `old` the screen being left as last drawn, `new` the one coming; `origin` the view's
    /// top left on the centred screen this frame (where a title band, `Anchor::Span`, starts). Turned round, the
    /// screen it's going to is the one it came from.
    pub(in super::super) fn frame(&self, t: f32, old: &[Quad], new: Vec<Quad>, origin: [f32; 2]) -> Vec<Quad> {
        let c = self.clock(t);
        match (self.back, self.turned) {
            (false, false) => self.opening(c, old, new, origin),
            (false, true) => self.opening(c, &new, old.to_vec(), origin),
            (true, false) => self.closing(c, old, new, origin),
            (true, true) => self.closing(c, &new, old.to_vec(), origin),
        }
    }

    fn opening(&self, t: f32, old: &[Quad], new: Vec<Quad>, origin: [f32; 2]) -> Vec<Quad> {
        let tile = &self.tile;
        let (tab, parts) = split(&new);
        let landed = t >= open::MORPH || tab.is_none();
        let mut out: Vec<Quad> = parts.iter().filter(|(p, _)| *p == Part::Back).map(|(_, q)| *q).collect();
        // the home screen slides out to the left as it fades, its tile gone (the morph is it)
        let e = ease_in(t / open::OUT);
        if e < 1.0 {
            out.extend(old.iter().filter(|q| !on_tile(q, tile)).map(|q| moved(*q, -TRAVEL * e, 1.0 - e)));
        }
        let window = 640.0 - 2.0 * origin[0];
        let wipe = ease_out((t - open::WIPE.0) / open::WIPE.1);
        let (from, by, len) = open::IN;
        // B813: the tile is the tab: the page's own tab, layer by layer where the page draws it, morphed from the tile
        let p = t / open::MORPH;
        let morph = tab.filter(|_| !landed).map(|tab| Morph::new(tile, self.lit, centred(tab, origin), spring(p.min(1.0), OPEN_SPRING), p, old, origin));
        let mut title = Title::new(&parts, morph.as_ref());
        for &(part, q) in &parts {
            match part {
                Part::Back => {}
                Part::Band => out.extend(wiped(q, origin, window, wipe)),
                Part::Tab => title.tab(q, &mut out),
                // the page's panels slide in from the right, top to bottom
                Part::Rest => {
                    let e = ease_out((t - from - by * (q.dst[1] / 448.0).clamp(0.0, 1.0)) / len);
                    out.push(moved(q, TRAVEL * (1.0 - e), e));
                }
            }
        }
        title.rest(&mut out);
        out
    }

    fn closing(&self, t: f32, old: &[Quad], new: Vec<Quad>, origin: [f32; 2]) -> Vec<Quad> {
        let tile = &self.tile;
        let (tab, parts) = split(old);
        let landed = t >= close::MORPH;
        let mut out = Vec::new();
        // the page's panels leave to the right, the bottom one first; its tab is the morph now (B813: from the page's
        // own tab, back into the tile as the home screen draws it)
        let (by, len) = close::OUT;
        let window = 640.0 - 2.0 * origin[0];
        let wipe = 1.0 - ease_in(t / close::WIPE);
        let p = t / close::MORPH;
        let morph = tab.filter(|_| !landed).map(|tab| Morph::new(tile, self.lit, centred(tab, origin), 1.0 - spring(p.min(1.0), CLOSE_SPRING), 1.0 - p, &new, origin));
        let mut title = Title::new(&parts, morph.as_ref());
        let mut bar = Vec::new();
        for &(part, q) in &parts {
            match part {
                Part::Back => out.push(q),
                Part::Band if wipe > 0.0 => bar.extend(wiped(q, origin, window, wipe)),
                Part::Band => {}
                Part::Tab if morph.is_some() => title.tab(q, &mut bar),
                Part::Tab => {}
                Part::Rest => {
                    let e = ease_in((t - by * (1.0 - (q.dst[1] / 448.0).clamp(0.0, 1.0))) / len);
                    if e < 1.0 {
                        out.push(moved(q, TRAVEL * e, 1.0 - e));
                    }
                }
            }
        }
        title.rest(&mut bar);
        // the home screen comes back from the left, its tile waiting for the morph to land
        let e = ease_out((t - close::IN.0) / close::IN.1);
        out.extend(new.iter().filter(|q| landed || !on_tile(q, tile)).map(|q| moved(*q, -TRAVEL * (1.0 - e), e)));
        out.extend(bar);
        out
    }

    /// The new screen's x shift once its motion has started (the 3D cards ride it; `previews.rs`).
    pub(in super::super) fn incoming(&self, t: f32) -> Option<f32> {
        let t = self.clock(t);
        if self.turned {
            // turned round, the screen coming is the one the zoom left: where it is on the way out, once it's at least
            // half there (its 3D cards don't fade)
            let (by, len) = close::OUT;
            let e = if self.back { ease_in((t - by / 2.0) / len) } else { ease_in(t / open::OUT) };
            return (e < 0.5).then(|| if self.back { TRAVEL * e } else { -TRAVEL * e });
        }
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
        let c = self.clock(t);
        match (self.back, self.turned) {
            (false, false) => ease_in(c / open::OUT) < 0.5,
            // B809: a zoom back in turned round to go out again: the home leaves the way it came
            (true, true) => ease_out((c - close::IN.0) / close::IN.1) >= 0.5,
            _ => false,
        }
    }

    /// B809: whether it ends on the home screen (back into the tile, or out of it turned round): its tile then follows
    /// the live one, breathing.
    pub(in super::super) fn homeward(&self) -> bool {
        self.back != self.turned
    }

    /// B809: a zoom heading home lands on its tile as it breathes now (`now` the home's chosen tile this frame,
    /// `home` its quads). B841: once the cursor has moved off that tile mid-zoom, on the tile as the home now draws it,
    /// not chosen: its plain box (no breathing, a white ring, no gold), never on the tile the cursor moved to.
    pub(in super::super) fn follow(&mut self, now: Option<Tile>, home: &[Quad]) {
        if let Some(now) = now.filter(|now| now.label == self.tile.label) {
            (self.tile, self.lit) = (Tile { hue: self.tile.hue, ..now }, true);
            return;
        }
        self.lit = false;
        // the plain tile's outer band is its box (`pill::box_layers`' first)
        if let Some(q) = home.iter().find(|q| q.tex == Tex::Solid && q.rgb == INK && q.round != [0.0; 4] && on_tile(q, &self.tile)) {
            self.tile.rect = q.dst;
        }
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

/// B911: the title tab's box the zoom finds on a page's frame (window units), if it has one: without it the zoom has
/// no tab to morph the tile into and the page snaps in.
#[cfg(test)]
pub(in super::super) fn tab_of(quads: &[Quad]) -> Option<[f32; 4]> {
    split(quads).0
}

/// A screen's title band and tab in the tile's colour: its `Span` quads along the top filled the band's colour.
pub(in super::super) fn recolour(quads: &mut [Quad], hue: [f32; 3]) {
    // B1116: a band dropped under the touch pad's shoulder row (`title_bar::dropped`) reaches that much further down
    let is_band = |q: &Quad| q.anchor == Anchor::Span && q.tex == Tex::Solid && q.dst[..3] == [0.0, 0.0, 640.0] && (title_bar::BAND_FILL..title_bar::BAND_FILL + 100.0).contains(&q.dst[3]);
    let Some((band, drop)) = quads.iter().find(|q| is_band(q)).map(|q| (q.rgb, q.dst[3] - title_bar::BAND_FILL)) else { return };
    for q in quads.iter_mut().filter(|q| q.anchor == Anchor::Span && q.rgb == band && q.dst[1] < TAB_FOOT + drop && q.dst[3] < 448.0) {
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

/// B813: a title tab quad's layer, as `Draw::title_bar` draws them: the dark rim, the white ring, the fill, the
/// stripes, the words (and a Back arrow before them).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layer {
    Dark,
    Ring,
    Fill,
    Rows,
    Words,
}

const LAYERS: [Layer; 5] = [Layer::Dark, Layer::Ring, Layer::Fill, Layer::Rows, Layer::Words];

fn layer(q: &Quad) -> Layer {
    if q.tex == Tex::Font {
        Layer::Words
    } else if q.alpha < 128.0 {
        Layer::Rows
    } else if q.rgb == INK {
        Layer::Dark
    } else if q.rgb == WHITE {
        Layer::Ring
    } else {
        Layer::Fill
    }
}

/// B813: the page's title tab while the morph plays: each of its layers, at the first of its quads in the page's
/// order, swapped for the morph's (so the tab sits among the band's rims and stripes as it will once landed);
/// landed, its quads as drawn.
struct Title<'a> {
    morph: Option<&'a Morph<'a>>,
    quads: Vec<Quad>,
    done: [bool; 5],
}

impl<'a> Title<'a> {
    fn new(parts: &[(Part, Quad)], morph: Option<&'a Morph<'a>>) -> Self {
        Title { morph, quads: parts.iter().filter(|(p, _)| *p == Part::Tab).map(|(_, q)| *q).collect(), done: [false; 5] }
    }

    fn tab(&mut self, q: Quad, out: &mut Vec<Quad>) {
        let Some(m) = self.morph else { return out.push(q) };
        let l = layer(&q);
        if !std::mem::replace(&mut self.done[l as usize], true) {
            out.extend(m.layer(l, &self.quads));
        }
    }

    /// The morph's layers the page's tab had no quads for.
    fn rest(&mut self, out: &mut Vec<Quad>) {
        let Some(m) = self.morph else { return };
        for l in LAYERS {
            if !std::mem::replace(&mut self.done[l as usize], true) {
                out.extend(m.layer(l, &self.quads));
            }
        }
    }
}

/// B813: the box between the tile and the page's title tab, `s` (a spring: past 1 as it overshoots) of the way from
/// one to the other, `p` the share of the morph's time (fades follow it). At 0 it is the tile as drawn: its box, its
/// name (the tab's own words, the tile's label, at the tile's size; their shadow and a Back arrow not yet there); at 1
/// exactly the tab as the page draws it. The tile's other quads (its gold rim, its line) ride the box and fade.
struct Morph<'a> {
    tile: &'a Tile,
    /// B841: the tile end chosen (its ring gold), else plain (white).
    lit: bool,
    /// The tab's box on the centred screen.
    tab: [f32; 4],
    s: f32,
    p: f32,
    origin: [f32; 2],
    /// The tile's quads under its box and over it, but its box and name.
    under: Vec<Quad>,
    over: Vec<Quad>,
}

impl<'a> Morph<'a> {
    fn new(tile: &'a Tile, lit: bool, tab: [f32; 4], s: f32, p: f32, home: &[Quad], origin: [f32; 2]) -> Self {
        let mine: Vec<&Quad> = home.iter().filter(|q| on_tile(q, tile)).collect();
        let boxed = |q: &Quad| q.tex == Tex::Solid && q.alpha >= 128.0 && q.round != [0.0; 4];
        let first = mine.iter().position(|q| boxed(q)).unwrap_or(0);
        let keep = |q: &&&Quad| !boxed(q) && !named(q, tile);
        let under = mine[..first].iter().filter(keep).map(|q| **q).collect();
        let over = mine[first..].iter().filter(keep).map(|q| **q).collect();
        Morph { tile, lit, tab, s, p: p.clamp(0.0, 1.0), origin, under, over }
    }

    fn rect(&self) -> [f32; 4] {
        lerp4(self.tile.rect, self.tab, self.s)
    }

    /// Its outline: its sides lean out to the tab's slant late, so the turned side quads' tops stay small while the
    /// box's top still shows; and its corners' rounding, the tile's squaring up.
    fn shape(&self) -> (Trap, f32) {
        let (rect, s) = (self.rect(), self.s.clamp(0.0, 1.0));
        let round = crate::play::pill::box_layers(rect, TILE_R)[2].radius * (1.0 - s);
        (Trap::from_outer(rect, SLANT * s * s * s), round)
    }

    fn layer(&self, l: Layer, page: &[Quad]) -> Vec<Quad> {
        let (shape, round) = self.shape();
        let a = 1.0 - ease((self.p / 0.35).min(1.0));
        let follow = |qs: &[Quad]| qs.iter().map(|q| follow(*q, self.tile.rect, self.rect(), a)).collect::<Vec<_>>();
        match l {
            Layer::Dark => follow(&self.under).into_iter().chain(shape.quads(EDGE, round, INK, Anchor::Centre)).collect(),
            Layer::Ring => shape.quads(RING, round, lerp3(if self.lit { GOLD } else { WHITE }, WHITE, self.s.clamp(0.0, 1.0)), Anchor::Centre),
            Layer::Fill => shape.quads(0.0, round, self.tile.hue, Anchor::Centre),
            Layer::Rows => self.rows(page, shape, round),
            Layer::Words => self.words(page).into_iter().chain(follow(&self.over)).collect(),
        }
    }

    /// The tab's stripes kept at their share of its height up from the foot, across the morph between its sides (in
    /// from its rounded corners), fading in.
    fn rows(&self, page: &[Quad], to: Trap, round: f32) -> Vec<Quad> {
        let from = Trap::from_outer(self.tab, SLANT);
        let ky = (to.foot - to.top) / (from.foot - from.top);
        let a = ease(self.p);
        page.iter()
            .filter(|q| layer(q) == Layer::Rows)
            .filter_map(|q| {
                let h = q.dst[3] * ky;
                let y = to.foot - (from.foot - (q.dst[1] + self.origin[1])) * ky;
                let mid = y + h / 2.0;
                let (mut l, mut r) = to.sides(mid);
                let corner = (mid - (to.foot - round)).max((to.top + round) - mid);
                if round > 0.0 && corner > 0.0 {
                    let i = round - (round * round - corner.min(round).powi(2)).sqrt();
                    (l, r) = (l + i, r - i);
                }
                (y >= to.top && y + h <= to.foot && r > l).then_some(Quad { anchor: Anchor::Centre, dst: [l, y, r - l, h], alpha: q.alpha * a, ..*q })
            })
            .collect()
    }

    /// The tab's words flown from the tile's name to their place, from the tile's size to theirs; their shadow and a
    /// Back arrow before them fade in on the way.
    fn words(&self, page: &[Quad]) -> Vec<Quad> {
        let (s, tile) = (self.s, self.tile);
        // F135: the tab further right on touch, room for its Back button
        let to = [self.origin[0] + TAB_WORDS[0] + title_bar::lead(), self.origin[1] + TAB_WORDS[1]];
        let at = [tile.name[0] + (to[0] - tile.name[0]) * s, tile.name[1] + (to[1] - tile.name[1]) * s];
        let k = tile.size / TAB_SIZE + (1.0 - tile.size / TAB_SIZE) * s;
        let a = ease(self.p);
        page.iter()
            .filter(|q| q.tex == Tex::Font)
            .map(|q| {
                let [x, y] = [q.dst[0] + self.origin[0], q.dst[1] + self.origin[1]];
                // a letter's cell starts its pad (a sixth of its height) before the letter
                let arrow = q.dst[0] + q.dst[3] / 6.0 < (title_bar::ARROW + TAB_WORDS[0]) / 2.0 + title_bar::lead();
                let shadow = q.rgb == [0.0; 3];
                let alpha = if arrow || shadow { q.alpha * a } else { q.alpha };
                Quad { anchor: Anchor::Centre, dst: [at[0] + (x - to[0]) * k, at[1] + (y - to[1]) * k, q.dst[2] * k, q.dst[3] * k], alpha, ..*q }
            })
            .collect()
    }
}

/// Whether `q` is the tile's name: its words, on the line they start.
fn named(q: &Quad, tile: &Tile) -> bool {
    let [x, _, w, _] = tile.rect;
    let [_, ny] = tile.name;
    let (cx, cy) = (q.dst[0] + q.dst[2] / 2.0, q.dst[1] + q.dst[3] / 2.0);
    q.tex == Tex::Font && q.anchor == Anchor::Centre && cx >= x && cx <= x + w && cy >= ny && cy <= ny + tile.size
}

/// `q`, on the box `from`, kept at its place on the box `to`, faded to `a` of its alpha.
fn follow(mut q: Quad, from: [f32; 4], to: [f32; 4], a: f32) -> Quad {
    let (kx, ky) = (to[2] / from[2], to[3] / from[3]);
    q.dst = [to[0] + (q.dst[0] - from[0]) * kx, to[1] + (q.dst[1] - from[1]) * ky, q.dst[2] * kx, q.dst[3] * ky];
    q.alpha *= a;
    q
}

/// A title band quad wiped `s` across the window (`window` units wide) from its left. B809: still a `Span` flat quad,
/// so it carries on past the safe area at its left and top as the band does; past where a `Span` quad's right edge is
/// its own (`SPAN_RIGHT`), the rest on the centred screen, where it can end anywhere.
fn wiped(q: Quad, origin: [f32; 2], window: f32, s: f32) -> Vec<Quad> {
    if s >= 1.0 {
        return vec![q];
    }
    let [x, y, _, h] = q.dst;
    let right = x + (window - x) * s.max(0.0);
    let mut out = vec![Quad { dst: [x, y, right.min(SPAN_RIGHT) - x, h], ..q }];
    if right > SPAN_RIGHT {
        let tail = Quad { anchor: Anchor::Centre, dst: [origin[0] + SPAN_RIGHT, origin[1] + y, right - SPAN_RIGHT, h], ..q };
        out.push(bled(tail, origin, window));
    }
    out
}

/// B813a: a wiped band's part on the centred screen carried on past the view's top and right edges as a `Span` wall is
/// when drawn (`widescreen::bleed_out`: an edge within half a percent of the view's moves out to the window's), so the
/// band's top stripes don't step up on the frame the wipe lands and the band is drawn as a wall again.
fn bled(mut q: Quad, origin: [f32; 2], window: f32) -> Quad {
    const ON: f32 = 0.5;
    if q.round != [0.0; 4] || q.angle != 0.0 || q.rim != 0.0 {
        return q;
    }
    // the view's height over the 448-unit screen's, and its width in units (`origin` is its top left)
    let vshare = 224.0 / (224.0 - origin[1]);
    let [x, y, w, h] = q.dst;
    if (y - origin[1]) / 4.48 * vshare <= ON {
        let top = origin[1] - 448.0;
        q.dst[1] = top;
        q.dst[3] = y + h - top;
    }
    if (x + w - origin[0]) / window * 100.0 >= 100.0 - ON {
        q.dst[2] += 640.0;
    }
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

/// A spring's position `p` (0–1) of the way through: duration `d` ms, `bounce` (ω = 2π / d, ζ = 1 − bounce). B813: what
/// it still lacks of 1 at its end is eased in over the way, so it lands on 1 exactly, at rest, with no jump on the last
/// frame.
fn spring(p: f32, (d, bounce): (f32, f32)) -> f32 {
    if p >= 1.0 {
        return 1.0;
    }
    let (z, w) = (1.0 - bounce, std::f32::consts::TAU / d);
    let wd = w * (1.0 - z * z).sqrt();
    let raw = |t: f32| 1.0 - (-z * w * t).exp() * ((wd * t).cos() + z * w / wd * (wd * t).sin());
    let p = p.max(0.0);
    raw(p * d) + (1.0 - raw(d)) * ease(p)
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
        Tile { rect: [20.0, 100.0, 178.0, 68.0], hue: HUE, name: [32.0, 110.0], size: 22.0, label: "Play" }
    }

    /// The view's top left in the tests: a wide window, 100 units past the 4:3 screen on each side.
    const AT: [f32; 2] = [-100.0, 0.0];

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
        let z = Zoom::new(tile(), false);
        let first = z.frame(0.0, &home(), page(), AT);
        // the morph starts as the tile's box, in its colour, and the name is at the tile's
        assert!(first.iter().any(|q| boxy(q) && q.rgb == HUE && q.anchor == Anchor::Centre));
        // B798: the layers are inset whole quads, so the outer rim is the one at the tile's edge
        let rim: Vec<&Quad> = first.iter().filter(|q| boxy(q) && q.rgb == INK && q.anchor == Anchor::Centre).collect();
        let l = rim.iter().map(|q| q.dst[0]).fold(f32::MAX, f32::min);
        assert!((l - 20.0).abs() < 0.01, "{l}");
        // B813: the page's own words, at the tile's name and its size (no tile name of its own)
        let k = 22.0 / TAB_SIZE;
        let want = [32.0 + (38.0 - TAB_WORDS[0]) * k, 110.0 + (3.0 - TAB_WORDS[1]) * k];
        let words: Vec<&Quad> = first.iter().filter(|q| q.tex == Tex::Font).collect();
        assert_eq!(words.len(), 1);
        assert!(words[0].dst[..2].iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4), "{:?}", words[0].dst);
        // the page's tab waits for it; the band hasn't started across
        assert!(!first.iter().any(|q| q.anchor == Anchor::Span && boxy(q)));
        let mid = z.frame(open::MORPH / 2.0, &home(), page(), AT);
        // B809: the band wipes across as a `Span` flat quad from the view's left (so it bleeds past the safe area)
        let band: Vec<&Quad> = mid.iter().filter(|q| q.dst[3] == 14.0).collect();
        assert!(band[0].anchor == Anchor::Span && band[0].dst[0] == 0.0);
        let across: f32 = band.iter().map(|q| q.dst[2]).sum();
        assert!(across > 0.0 && across < 840.0, "{across}");
        // the home's backdrop sliding left
        let early = z.frame(open::OUT / 2.0, &home(), page(), AT);
        assert!(early.iter().any(|q| q.dst[3] == 448.0 && q.anchor == Anchor::Centre && q.dst[0] < -100.0));
        let end = z.frame(z.len(), &home(), page(), AT);
        assert_eq!(end, page());
    }

    #[test]
    fn closes_back_into_the_tile() {
        let z = Zoom::new(tile(), true);
        let first = z.frame(0.0, &page(), home(), AT);
        // the page's tab is gone at once, the morph in its place; the home's tile waits
        assert!(!first.iter().any(|q| q.anchor == Anchor::Span && boxy(q)));
        assert!(!first.iter().any(|q| q.anchor == Anchor::Centre && boxy(q) && q.dst == [20.0, 100.0, 178.0, 68.0]));
        let end = z.frame(z.len(), &page(), home(), AT);
        // the page's wall stays under the home's backdrop until the next frame drops the old screen
        assert_eq!(&end[1..], home().as_slice());
    }

    /// B809: Back mid-way turns the zoom round from the frame on screen: the first frame after is the last one before,
    /// a frame back, and it plays back to its start, the home screen as drawn.
    #[test]
    fn back_mid_zoom_turns_round_where_it_is() {
        let z = Zoom::new(tile(), false);
        let t = open::MORPH * 0.6;
        let shown = z.frame(t, &home(), page(), AT);
        let back = z.turn(t);
        assert_eq!(back.len(), t);
        // the screens swap roles: home is coming now, the page leaving
        assert_eq!(back.frame(0.0, &page(), home(), AT), shown);
        assert_eq!(back.frame(1.0, &page(), home(), AT), z.frame(t - 1.0, &home(), page(), AT));
        assert_eq!(back.frame(t, &page(), home(), AT), z.frame(0.0, &home(), page(), AT));
        // the home's 3D card waits until the home is half back, then rides it
        assert_eq!(back.incoming(0.0), None);
        assert_eq!(back.incoming(t), Some(0.0));
        assert!(!back.leaving(t) && back.homeward() && !back.turn(1.0).homeward());
        // and turned again, forward from there
        let again = back.turn(2.0);
        assert_eq!(again.len(), z.len() - (t - 2.0));
        assert_eq!(again.frame(0.0, &home(), page(), AT), z.frame(t - 2.0, &home(), page(), AT));
        // the same for a zoom back into the tile
        let z = Zoom::new(tile(), true);
        let out = z.turn(5.0);
        assert_eq!(out.frame(0.0, &home(), page(), AT), z.frame(5.0, &page(), home(), AT));
    }

    /// B809: the band and the tab line up with the drawn ones on any window: a portrait one (the view starting above
    /// the 4:3 screen), a wide one, a big Menu Size (the view inside the 4:3 screen): the view's top left on the centred
    /// screen is where `Span` quads start, and the wipe's two parts meet.
    #[test]
    fn band_and_tab_line_up_on_any_window() {
        use crate::play::widescreen::{menu_shares, place, vplace_in};
        for aspect in [9.0 / 19.5, 0.75, 4.0 / 3.0, 19.5 / 9.0] {
            for k in [1.0, 1.6] {
                let view = super::super::super::Grid::fit_at(aspect, k).view;
                let origin = [view[0], view[1]];
                let (share, vshare) = menu_shares(aspect, k);
                let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
                // a tab box placed on the centred screen sits where the page's `Span` one does
                assert!(near(place(origin[0] - 30.0, 200.0, share, Anchor::Centre), place(-30.0, 200.0, share, Anchor::Span)), "{aspect} {k}");
                assert!(near(vplace_in(origin[1] - 30.0, 70.0, vshare, Anchor::Centre), vplace_in(-30.0, 70.0, vshare, Anchor::Span)), "{aspect} {k}");
                // the wipe: a `Span` part from the view's left, then the rest on the centred screen, meeting it
                let window = 640.0 - 2.0 * origin[0];
                let band = quad(Tex::Solid, Anchor::Span, [0.0, 0.0, 640.0, 14.0], BAND);
                for s in [0.1, 0.5, 0.9, 0.99] {
                    let parts = wiped(band, origin, window, s);
                    let (l, w) = place(parts[0].dst[0], parts[0].dst[2], share, Anchor::Span);
                    let right = parts.get(1).map_or(l + w, |q| {
                        let (l2, w2) = place(q.dst[0], q.dst[2], share, q.anchor);
                        assert!((l2 - (l + w)).abs() < 1e-3, "{aspect} {k} {s}");
                        l2 + w2
                    });
                    assert!((right - 100.0 * s).abs() < 1e-2, "{aspect} {k} {s}: {right}");
                }
                assert_eq!(wiped(band, origin, window, 1.0), vec![band]);
            }
        }
    }

    /// B813: a page with the title bar as `Draw::title_bar` draws it: rims, fills, stripes, words (shadow, ring,
    /// letters), and a Back arrow after its panel.
    fn titled_page(hue: [f32; 3]) -> Vec<Quad> {
        use title_bar::BAND_FILL;
        let tab = Trap::tab(70.0);
        let mut out = vec![quad(Tex::Sheet(0), Anchor::Span, [0.0, 0.0, 640.0, 448.0], WHITE)];
        for (g, rgb) in [(EDGE, INK), (RING, WHITE)] {
            out.push(quad(Tex::Solid, Anchor::Span, [0.0, BAND_FILL, 640.0, g], rgb));
            out.extend(tab.quads(g, 0.0, rgb, Anchor::Span));
        }
        out.push(quad(Tex::Solid, Anchor::Span, [0.0, 0.0, 640.0, BAND_FILL], hue));
        out.extend(tab.quads(0.0, 0.0, hue, Anchor::Span));
        let mut y = 1.0;
        while y + 0.75 <= tab.foot {
            let (l, r) = if y < BAND_FILL { (0.0, 640.0) } else { tab.sides(y + 0.375) };
            out.push(Quad { alpha: 16.0, ..quad(Tex::Solid, Anchor::Span, [l, y, r - l, 0.75], [0.0; 3]) });
            y += 2.0;
        }
        let cell = |x: f32, i: f32| [x + 15.0 * i - 7.5, TAB_WORDS[1] - 7.5, 25.0, 45.0];
        for i in 0..2 {
            let mut d = cell(TAB_WORDS[0] + 2.0, i as f32);
            d[1] += 2.0;
            out.push(Quad { alpha: 40.0, ..quad(Tex::Font, Anchor::Span, d, [0.0; 3]) });
        }
        for rgb in [WHITE, WHITE] {
            out.extend((0..2).map(|i| quad(Tex::Font, Anchor::Span, cell(TAB_WORDS[0], i as f32), rgb)));
        }
        out.push(quad(Tex::Solid, Anchor::Centre, [100.0, 200.0, 200.0, 100.0], [90.0; 3]));
        out.push(quad(Tex::Font, Anchor::Span, cell(title_bar::ARROW, 0.0), WHITE));
        out
    }

    /// A frame's title tab: the box round its dark rim's quads, and its words' first letter, on the centred screen.
    fn tab_of(frame: &[Quad]) -> ([f32; 4], [f32; 4], f32) {
        // (not the band's rims, wiped across)
        let on = |q: &&Quad| q.dst[3] < 448.0 && q.dst[2] < 600.0 && q.dst[0] < 300.0;
        let place = |q: &Quad| if q.anchor == Anchor::Span { centred(q.dst, AT) } else { q.dst };
        let dark: Vec<[f32; 4]> = frame.iter().filter(on).filter(|q| q.tex == Tex::Solid && q.rgb == INK && q.angle == 0.0).map(place).filter(|d| d[0] > AT[0]).collect();
        let l = dark.iter().map(|d| d[0]).fold(f32::MAX, f32::min);
        let r = dark.iter().map(|d| d[0] + d[2]).fold(f32::MIN, f32::max);
        let t = dark.iter().map(|d| d[1]).fold(f32::MAX, f32::min);
        let b = dark.iter().map(|d| d[1] + d[3]).fold(f32::MIN, f32::max);
        // the words' last letter (a Back arrow is before them)
        let word = frame.iter().filter(|q| q.tex == Tex::Font && q.rgb == WHITE).map(place).fold([f32::MIN; 4], |a, d| if d[0] > a[0] { d } else { a });
        let shadow = frame.iter().filter(|q| q.tex == Tex::Font && q.rgb == [0.0; 3]).map(|q| q.alpha).fold(0.0, f32::max);
        ([l, t, r - l, b - t], word, shadow)
    }

    fn dist(a: [f32; 4], b: [f32; 4]) -> f32 {
        a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
    }

    /// B813: the tab moves in small steps all the way, and its last step onto the page's tab as drawn is as small: no
    /// jump as it lands, on the way in and back out, on any window.
    #[test]
    fn the_tab_lands_without_a_jump() {
        let page = titled_page(HUE);
        for back in [false, true] {
            let z = Zoom::new(tile(), back);
            let shown = |t: f32| if back { z.frame(t, &page, home(), AT) } else { z.frame(t, &home(), page.clone(), AT) };
            let morph = if back { close::MORPH } else { open::MORPH };
            // a 60 Hz frame at a tenth of the speed (HST_SLIDE_SLOW=10)
            let steps = (morph * 10.0) as usize;
            // back, the morph ends as the home's tile, which has no tab
            let last = if back { Vec::new() } else { vec![tab_of(&shown(morph))] };
            let tabs: Vec<_> = (0..steps).map(|i| tab_of(&shown(i as f32 / 10.0))).chain(last).collect();
            let biggest = tabs.windows(2).map(|w| dist(w[0].0, w[1].0).max(dist(w[0].1, w[1].1))).fold(0.0, f32::max);
            let at = tabs.windows(2).position(|w| dist(w[0].0, w[1].0).max(dist(w[0].1, w[1].1)) == biggest);
            assert!(biggest < 8.0, "{back}: {biggest} at {at:?}: {:?}", at.map(|i| (tabs[i], tabs[i + 1])));
            // the frame either side of landing
            let (a, b) = if back { (tab_of(&shown(0.0)), tab_of(&shown(0.1))) } else { (tab_of(&shown(morph - 0.1)), tab_of(&shown(morph))) };
            assert!(dist(a.0, b.0) < 0.05 && dist(a.1, b.1) < 0.05 && (a.2 - b.2).abs() < 1.0, "{back}: {a:?} {b:?}");
        }
    }

    /// B813: at the morph's end its quads are the page's tab's, layer for layer where the page draws them.
    #[test]
    fn the_morph_ends_as_the_drawn_tab() {
        let page = titled_page(HUE);
        let z = Zoom::new(tile(), false);
        let before = z.frame(open::MORPH - 1e-3, &home(), page.clone(), AT);
        assert_eq!(z.frame(z.len(), &home(), page.clone(), AT), page);
        // same count of each layer's quads (the arrow drawn with the words before landing), each in place
        let (_, parts) = split(&page);
        let tab: Vec<Quad> = parts.iter().filter(|p| p.0 == Part::Tab).map(|p| p.1).collect();
        let near: Vec<Quad> = before.iter().filter(|q| q.anchor == Anchor::Centre && q.dst[1] < TAB_FOOT + 4.0).copied().collect();
        for l in LAYERS {
            let want: Vec<[f32; 4]> = tab.iter().filter(|q| layer(q) == l).map(|q| centred(q.dst, AT)).collect();
            let got: Vec<[f32; 4]> = near.iter().filter(|q| layer(q) == l).map(|q| q.dst).collect();
            assert_eq!(want.len(), got.len(), "{l:?}");
            for w in &want {
                assert!(got.iter().any(|g| dist(*g, *w) < 0.05), "{l:?} {w:?}");
            }
        }
    }

    /// B813: the spring lands on 1 at rest: nothing left to jump on its last frame.
    #[test]
    fn spring_lands_exactly() {
        for sp in [OPEN_SPRING, CLOSE_SPRING] {
            assert!((spring(1.0 - 1e-4, sp) - 1.0).abs() < 1e-4);
            let last = spring(1.0, sp) - spring(1.0 - 1.0 / 26.0, sp);
            assert!(last.abs() < 0.01, "{last}");
        }
    }

    /// B813a: a frame's quads placed as `render.rs` places them on a `size` window (percent of it, no safe area), each
    /// part as the box round its quads: the title tab's flat quads, its stripes, and the band's quads and its stripes
    /// over the window's right tenth (past the 4:3 screen, where the wipe's last part is on the centred screen).
    fn placed(frame: &[Quad], size: bevy::math::Vec2, share: (f32, f32), origin: [f32; 2]) -> [[f32; 4]; 4] {
        use crate::play::widescreen::{bleed_out, place, vplace_in};
        let mut boxes = [[f32::MAX, f32::MAX, f32::MIN, f32::MIN]; 4];
        for q in frame.iter().filter(|q| q.tex == Tex::Solid && q.angle == 0.0) {
            // on the centred screen, to tell the parts apart whatever the anchor; along the top (a part carried on up
            // past the view's top too)
            let c = if q.anchor == Anchor::Span { centred(q.dst, origin) } else { q.dst };
            if c[1] + c[3] > origin[1] + TAB_FOOT + 1.0 {
                continue;
            }
            let band = c[2] > 300.0 || c[0] > origin[0] + 400.0;
            let (l, w) = place(q.dst[0], q.dst[2], share.0, q.anchor);
            let (t, h) = vplace_in(q.dst[1], q.dst[3], share.1, q.anchor);
            let wall = q.anchor == Anchor::Span && q.round == [0.0; 4];
            let [l, t, w, h] = if wall { bleed_out([l, t, w, h], size) } else { [l, t, w, h] };
            // what shows in the window
            let (t, h) = (t.max(0.0), (t + h).min(100.0) - t.max(0.0));
            let (l, w) = if band { (l.max(90.0), (l + w).min(100.0) - l.max(90.0)) } else { (l, w) };
            if band && w <= 0.0 {
                continue;
            }
            let i = usize::from(q.alpha < 128.0) + if band { 2 } else { 0 };
            let b = &mut boxes[i];
            *b = [b[0].min(l), b[1].min(t), b[2].max(l + w), b[3].max(t + h)];
        }
        boxes
    }

    /// B813a: on a very wide window (2560×800, the morph's layers on the centred screen, the landed tab's and band's
    /// `Span`, walls bleeding to the window's edges) the tab, its stripes and the band don't jump on the frame it lands
    /// (a 60 Hz frame at HST_SLIDE_SLOW=10), on the way in and back out, at any Menu Size.
    #[test]
    fn lands_without_a_jump_on_a_wide_window() {
        let page = titled_page(HUE);
        for (w, h) in [(2560.0, 800.0), (1600.0, 600.0)] {
            let size = bevy::math::Vec2::new(w, h);
            let aspect = w / h;
            for k in [1.0, 1.6] {
                let view = super::super::super::Grid::fit_at(aspect, k).view;
                let origin = [view[0], view[1]];
                let share = crate::play::widescreen::menu_shares(aspect, k);
                let open = Zoom::new(tile(), false);
                let a = placed(&open.frame(open::MORPH - 0.1, &home(), page.clone(), origin), size, share, origin);
                let b = placed(&open.frame(open::MORPH, &home(), page.clone(), origin), size, share, origin);
                let back = Zoom::new(tile(), true);
                let c = placed(&back.frame(0.0, &page, home(), origin), size, share, origin);
                let d = placed(&back.frame(0.1, &page, home(), origin), size, share, origin);
                for (what, x, y) in [("in", a, b), ("out", c, d)] {
                    for (part, (x, y)) in ["tab", "tab stripes", "band", "band stripes"].iter().zip(x.iter().zip(y)) {
                        // half a pixel on the 2560-wide window (the spring's last creep; a bleed would be whole percent)
                        assert!(dist(*x, y) < 0.02, "{w}x{h} {k} {what} {part}: {x:?} {y:?}");
                    }
                }
            }
        }
    }

    /// B813a: a page whose own title bar is in another colour than the tile's wears the tile's from the first frame of
    /// the zoom through landing and after: the tab's fill and the band never show the page's own colour, so nothing
    /// changes colour as it lands; and back into the tile the same.
    #[test]
    fn no_colour_jump_when_the_page_hue_differs() {
        use super::super::{Page, Slide};
        const OWN: [f32; 3] = [120.0, 30.0, 30.0];
        let page = titled_page(OWN);
        let home_page = Page { screen: super::super::super::Screen::Main, saved: false };
        let mode = Page { screen: super::super::super::Screen::Mode, saved: false };
        // the tab's fill and the band's: opaque fills along the top, but rims (the ring gold to white as it morphs) and
        // the home's backdrop and panels
        let ring = |c: [f32; 3]| c[0] == GOLD[0] && c[1] >= GOLD[1] && c[2] >= GOLD[2];
        let fills = |frame: &[Quad]| -> Vec<[f32; 3]> {
            frame.iter().filter(|q| q.tex == Tex::Solid && q.alpha >= 128.0 && q.rgb != INK && !ring(q.rgb) && q.dst[3] < 448.0 && q.dst[1] + q.dst[3] / 2.0 < TAB_FOOT).map(|q| q.rgb).collect()
        };
        let mut s = Slide::default();
        s.set_view([AT[0], AT[1], 640.0 - 2.0 * AT[0], 448.0]);
        s.flow(home_page, Some(tile()), home(), 1.0);
        let mut seen = 0;
        for _ in 0..(open::MORPH * 10.0) as usize + 20 {
            let out = s.flow(mode, None, page.clone(), 0.1);
            let f = fills(&out);
            assert!(f.iter().all(|c| *c == HUE), "{f:?}");
            seen += f.len();
        }
        assert!(seen > 0);
        assert_eq!(s.label(mode), Some("Play"));
        for _ in 0..(close::MORPH * 10.0) as usize + 20 {
            let out = s.flow(home_page, Some(tile()), home(), 0.1);
            assert!(fills(&out).iter().all(|c| *c == HUE));
        }
    }
}
