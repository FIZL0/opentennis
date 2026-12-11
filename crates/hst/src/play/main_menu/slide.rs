//! The slide between menu screens (B40e2): the last screen's panels slide off and fade, then the new screen's slide
//! in from the other side. Ours, not the original's (menus need not be 1:1, user 2026-10-12): the wall and title bar
//! (`Anchor::Span`) switch at the midpoint without moving; a forward step (a later `Screen`) moves left, back moves right.
//! Between two Settings tabs nothing slides: the page switches at once (user 2026-10-21).
//! F47: out of a Clubhouse tile, and back into it, the zoom instead (`zoom.rs`); Continue, a page over the main
//! screen rather than a screen of its own, moves as one too.

mod zoom;
#[cfg(test)]
mod tests_splash;
#[cfg(test)]
mod tests_cursor;
#[cfg(test)]
mod tests_continue;
#[cfg(test)]
mod tests_entry;
#[cfg(test)]
mod tests_submenu;
// B1127: the touch Back button stays put through a slide between two pages that both show it
mod back_still;

use bevy::prelude::*;

use super::super::widescreen::Anchor;
use super::{Quad, Screen};
pub(super) use zoom::Tile;
#[cfg(test)]
pub(super) use zoom::tab_of;
use zoom::Zoom;

/// F47: what the menu shows: its screen, and on the main screen whether Continue's saved games are up over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Page {
    pub screen: Screen,
    pub saved: bool,
}

impl Page {
    /// The page the menu shows (the select's confirm strip is the select itself; Continue's page over the main screen
    /// a page of its own).
    pub(super) fn of(menu: &super::Menu) -> Self {
        let screen = if menu.screen == Screen::Confirm && !menu.online() { Screen::Chars } else { menu.screen };
        // F88: the name keys opened from home's Profile pop-up are over home, unmoved: no slide in or out
        let screen = if screen == Screen::Code && menu.names.from_home { Screen::Main } else { screen };
        Page { screen, saved: screen == Screen::Main && menu.saved.open }
    }

    /// The Clubhouse's home: the main screen with nothing over it.
    fn home(self) -> bool {
        self.screen == Screen::Main && !self.saved
    }

    /// The same page for the zoom: the Settings tabs are one.
    fn same(self, other: Page) -> bool {
        self == other || (settings(self.screen) && settings(other.screen))
    }
}

/// Frames (60 Hz) for each half: out, then in.
const HALF: f32 = 8.0;
/// How far the panels travel (640×448 units) while fading.
const TRAVEL: f32 = 160.0;

#[derive(Resource)]
pub(super) struct Slide {
    on: Option<Page>,
    /// The last frame's quads, and those of the screen being left.
    last: Vec<Quad>,
    old: Vec<Quad>,
    /// Frames since the screen changed.
    t: f32,
    /// +1 forward, −1 back.
    dir: f32,
    /// F47: the zoom under way instead of the slide.
    zoom: Option<Zoom>,
    /// F47: the home screen's chosen tile, as last shown.
    tile: Option<Tile>,
    /// F47: the page a tile opened, and the tile: it wears the tile's colour, and Back from it zooms into the tile.
    opened: Option<(Page, Tile)>,
    /// F47: the zoom's last frame up to its last 3D card (`Tex::Preview`): where the cards were drawn, in draw order.
    cards: Vec<Quad>,
    /// B809: the page left at the last change (going back to it mid-zoom turns the zoom round), and the menu's view's
    /// top left on the centred screen this frame (`set_view`).
    left: Option<Page>,
    origin: [f32; 2],
    /// B1115: the tile the menu left home by this frame, as the menu has it (`chose`): `Some(None)` for a pill.
    chose: Option<Option<Tile>>,
}

impl Default for Slide {
    fn default() -> Self {
        Slide { on: None, last: Vec::new(), old: Vec::new(), t: 2.0 * HALF, dir: 1.0, zoom: None, tile: None, opened: None, cards: Vec::new(), left: None, origin: [0.0; 2], chose: None }
    }
}

impl Slide {
    /// Feeds this frame's screen and quads (`dt` in 60 Hz frames); returns what to draw.
    #[cfg(test)]
    pub(super) fn step(&mut self, screen: Screen, quads: Vec<Quad>, dt: f32) -> Vec<Quad> {
        self.flow(Page { screen, saved: false }, None, quads, dt)
    }

    /// F47: feeds this frame's page, the home screen's chosen tile while the Clubhouse shows one, and the quads (`dt`
    /// in 60 Hz frames); returns what to draw.
    pub(super) fn flow(&mut self, page: Page, tile: Option<Tile>, mut quads: Vec<Quad>, dt: f32) -> Vec<Quad> {
        if let Some((_, t)) = self.opened.filter(|(p, _)| p.same(page)) {
            zoom::recolour(&mut quads, t.hue);
        }
        let turned = self.turn(page, &mut quads);
        if let Some(from) = self.on.filter(|&s| s != page && !turned) {
            self.left = Some(from);
            let screen = page.screen;
            let from_screen = from.screen;
            // no slide into a match (the window hides) or out of one (back to the menus)
            // M121: nor between the online select and the lobby, one screen with the cursor moving; nor between
            // Settings tabs
            let still = matches!(screen, Screen::Playing) || matches!(from_screen, Screen::Playing) || matches!((from_screen, screen), (Screen::Chars, Screen::Lobby) | (Screen::Lobby, Screen::Chars)) || (settings(from_screen) && settings(screen));
            self.t = if still { 2.0 * HALF } else { 0.0 };
            self.dir = if screen as u8 > from_screen as u8 || (screen == from_screen && page.saved) { 1.0 } else { -1.0 };
            self.old = std::mem::take(&mut self.last);
            self.zoom = None;
            if !still && !splash_trip(from, page) {
                if let Some(t) = self.out_of().filter(|_| from.home()) {
                    // out of the chosen tile
                    self.zoom = Some(Zoom::new(t, false));
                    self.opened = Some((page, t));
                    zoom::recolour(&mut quads, t.hue);
                } else if let Some((_, t)) = self.opened.filter(|(p, _)| p.same(from) && page.home()) {
                    // back into the tile it came from, where it is now (`Zoom::follow`, below; B841: the cursor may be
                    // on another tile already)
                    self.zoom = Some(Zoom::new(t, true));
                } else if let Some((_, t)) = self.opened.filter(|(p, _)| p.saved && p.same(from) && page.screen == Screen::Lobby) {
                    // B933: the lobby a saved online match hosts from Continue's page is the Continue tile's page too
                    // (its colour and name; Back from it zooms into the tile)
                    self.opened = Some((page, t));
                    zoom::recolour(&mut quads, t.hue);
                } else if let Some(t) = self.chose.flatten().filter(|_| submenu(from, page)) {
                    // B1116: a tile's page and the select it leads to (and back) are one screen's submenus: the page
                    // coming wears the tile's name and colour too, so the band and tab don't change under the slide
                    self.opened = Some((page, t));
                    zoom::recolour(&mut quads, t.hue);
                }
            }
            if page.home() {
                self.opened = None;
            }
        } else {
            self.t += dt / slow();
        }
        if page.home() {
            self.tile = tile;
            // B809: a zoom ending on the home lands on its tile as it breathes now; B841: the tile it left, not the
            // one the cursor moved to mid-zoom
            if let Some(z) = self.zoom.as_mut().filter(|z| z.homeward()) {
                z.follow(tile, &quads);
            }
        }
        self.on = Some(page);
        self.last = quads.clone();
        if let Some(z) = &self.zoom {
            if self.t < z.len() {
                let out = z.frame(self.t, &self.old, quads, self.origin);
                let n = out.iter().rposition(|q| matches!(q.tex, super::Tex::Preview(_))).map_or(0, |i| i + 1);
                self.cards = out[..n].to_vec();
                return out;
            }
            self.zoom = None;
            // B809: a turned zoom can end early: no plain slide's tail after it
            self.t = self.t.max(2.0 * HALF);
        }
        match self.incoming() {
            Some((dx, a)) => back_still::shift(quads, &self.old, dx, a),
            None => {
                let e = ease(self.t / HALF);
                back_still::shift(self.old.clone(), &self.last, -self.dir * TRAVEL * e, 1.0 - e)
            }
        }
    }

    /// B809: going back to the page the zoom under way left (Back mid-zoom, or the tile again while it zooms back
    /// in): the zoom turns round from the frame on screen instead of starting over; `quads` the page coming, in the
    /// tile's colour if it's the tile's page. Whether it turned.
    fn turn(&mut self, page: Page, quads: &mut [Quad]) -> bool {
        let Some(from) = self.on.filter(|&s| s != page && self.left == Some(page)) else { return false };
        let Some(z) = self.zoom.as_ref().filter(|z| self.t < z.len()) else { return false };
        let z = z.turn(self.t);
        if page.home() {
            self.opened = None;
        } else {
            self.opened = Some((page, z.tile));
            zoom::recolour(quads, z.tile.hue);
        }
        self.zoom = Some(z);
        self.t = 0.0;
        self.old = std::mem::take(&mut self.last);
        self.left = Some(from);
        true
    }

    /// B813: the words `page`'s title tab reads this frame: the name of the tile it opened from (or opens from now, the
    /// zoom starting this frame), else its own.
    pub(super) fn label(&self, page: Page) -> Option<&'static str> {
        if page.home() {
            return None;
        }
        match self.opened {
            Some((p, t)) if p.same(page) => Some(t.label),
            _ => self.on.filter(|on| on.home() && *on != page).and(self.out_of()).map(|t| t.label),
        }
    }

    /// B1115: the home row the menu left home by, as `clubhouse::opener_tile` has it this frame (before `label` and
    /// `flow`): a tap opens the row it touched, wherever the cursor was, so the zoom (and the page's title tab) comes
    /// out of that tile, and a pill's page slides in plainly under its own title.
    pub(super) fn chose(&mut self, tile: Option<Option<Tile>>) {
        self.chose = tile;
    }

    /// B1115: the tile a page left home by comes out of: the one the menu chose (`chose`), else home's chosen tile as
    /// last shown.
    fn out_of(&self) -> Option<Tile> {
        self.chose.unwrap_or(self.tile)
    }

    /// B809: the menu's view's top left on the centred screen this frame (`Grid::view`'s): where the zoom's title band
    /// and tab start, at the Menu Size the page lays out at.
    pub(super) fn set_view(&mut self, view: [f32; 4]) {
        self.origin = [view[0], view[1]];
    }

    /// F47: while a zoom out of a tile still shows the leaving home screen's 3D card, the frame up to it (the card
    /// moved with the home screen, at its place in the draw order: `previews.rs` finds it as `Tex::Preview`), else
    /// nothing.
    pub(super) fn leaving(&self) -> Vec<Quad> {
        if self.zoom.as_ref().is_some_and(|z| z.leaving(self.t)) { self.cards.clone() } else { Vec::new() }
    }

    /// B814: while a zoom opens a page from a tile, its frame up to the coming page's last 3D card (`Tex::Preview`): each
    /// card where and as faded as the zoom draws it this frame (its panel slides in late and staggered, not with
    /// [`Self::incoming`]'s shift), in draw order; `None` with no zoom opening a page.
    pub(super) fn zoom_cards(&self) -> Option<&[Quad]> {
        self.zoom.as_ref().filter(|z| self.t < z.len() && !z.homeward()).map(|_| self.cards.as_slice())
    }

    /// The new screen's x shift and alpha factor, or `None` while the old one is still leaving.
    pub(super) fn incoming(&self) -> Option<(f32, f32)> {
        if let Some(z) = &self.zoom {
            return z.incoming(self.t).map(|dx| (dx, 1.0));
        }
        (self.t >= HALF).then(|| {
            let e = ease((self.t - HALF) / HALF);
            (self.dir * TRAVEL * (1.0 - e), e)
        })
    }
}

/// B1116: a step between a Clubhouse tile's page (Match's Singles / Doubles, Gauntlet, Challenge, the Tournament,
/// the Daily challenge's online page) and the character select it leads to, either way: submenus of one screen.
fn submenu(from: Page, to: Page) -> bool {
    let parent = |p: Page| !p.saved && matches!(p.screen, Screen::Mode | Screen::Gauntlet | Screen::Challenge | Screen::Tournament | Screen::Online);
    (parent(from) && to.screen == Screen::Chars) || (from.screen == Screen::Chars && parent(to))
}

/// B843: to or from the title screen (the splash) the menus slide, no zoom: the splash has no title tab for the
/// chosen tile to morph into (or out of), so the zoom would take the tile off the main menu while it moves.
fn splash_trip(from: Page, to: Page) -> bool {
    from.screen == Screen::Press || to.screen == Screen::Press
}

/// F47: `HST_SLIDE_SLOW=8` plays the slides and zooms 8 times slower (for shots of them mid-way).
fn slow() -> f32 {
    static SLOW: std::sync::LazyLock<f32> = std::sync::LazyLock::new(|| std::env::var("HST_SLIDE_SLOW").ok().and_then(|s| s.parse().ok()).filter(|&s: &f32| s > 0.0).unwrap_or(1.0));
    *SLOW
}

/// The Settings tabs' pages (`Display..=Gameplay`).
pub(super) fn settings(s: Screen) -> bool {
    (Screen::Display as u8..=Screen::Gameplay as u8).contains(&(s as u8))
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn shift(mut quads: Vec<Quad>, dx: f32, a: f32) -> Vec<Quad> {
    for q in quads.iter_mut().filter(|q| q.anchor != Anchor::Span) {
        q.dst[0] += dx;
        q.alpha *= a;
    }
    quads
}

#[cfg(test)]
mod tests {
    use super::super::Tex;
    use super::*;

    fn quad(anchor: Anchor) -> Quad {
        Quad { tex: Tex::Solid, src: [0.0; 4], dst: [100.0, 0.0, 10.0, 10.0], rgb: [128.0; 3], alpha: 128.0, tile: false, anchor, angle: 0.0, round: [0.0; 4], rim: 0.0 }
    }

    /// Settings tabs switch at once, the new page's from the first frame.
    #[test]
    fn tabs_switch_at_once() {
        let mut s = Slide::default();
        let card = quad(Anchor::Centre);
        s.step(Screen::Display, vec![card], 1.0);
        let mut new_card = card;
        new_card.rgb = [0.0; 3];
        assert_eq!(s.step(Screen::Sound, vec![new_card], 1.0), vec![new_card]);
        // other screens still slide
        assert_ne!(s.step(Screen::Main, vec![card], 1.0), vec![card]);
    }

    #[test]
    fn slides_out_then_in() {
        let mut s = Slide::default();
        let main = vec![quad(Anchor::Centre), quad(Anchor::Span)];
        let mut mode = vec![quad(Anchor::Centre)];
        mode[0].dst[1] = 50.0;
        // first frame: nothing to slide from
        assert_eq!(s.step(Screen::Main, main.clone(), 1.0), main);
        // forward: Main's panel leaves to the left, fading; its wall stays
        let out = s.step(Screen::Mode, mode.clone(), 1.0);
        assert_eq!((out[0].dst[1], out[1].dst[0], out[1].alpha), (0.0, 100.0, 128.0));
        let mid = (1..=8).map(|_| s.step(Screen::Mode, mode.clone(), 1.0)).last().unwrap();
        assert!(mid[0].dst[1] == 50.0 && mid[0].dst[0] == 100.0 + TRAVEL && mid[0].alpha == 0.0);
        let half = (0..4).map(|_| s.step(Screen::Mode, mode.clone(), 1.0)).last().unwrap();
        assert!(half[0].dst[0] > 100.0 && half[0].dst[0] < 100.0 + TRAVEL);
        let done = (0..4).map(|_| s.step(Screen::Mode, mode.clone(), 1.0)).last().unwrap();
        assert_eq!(done, mode);
        // back: Mode's panel leaves to the right
        s.step(Screen::Main, main.clone(), 1.0);
        assert!(s.step(Screen::Main, main.clone(), 4.0)[0].dst[0] > 100.0);
        // into a match: no slide
        assert_eq!(s.step(Screen::Playing, main.clone(), 1.0), main);
    }

    /// B813: a page opened from a tile reads the tile's name, from the frame the zoom starts on, and while it's up.
    #[test]
    fn a_tiles_page_reads_its_name() {
        let mut s = Slide::default();
        let tile = Tile { rect: [20.0, 100.0, 178.0, 68.0], hue: [60.0; 3], name: [32.0, 110.0], size: 22.0, label: "Play" };
        let home = Page { screen: Screen::Main, saved: false };
        let mode = Page { screen: Screen::Mode, saved: false };
        s.flow(home, Some(tile), vec![quad(Anchor::Centre)], 1.0);
        assert_eq!(s.label(home), None);
        assert_eq!(s.label(mode), Some("Play"));
        s.flow(mode, None, vec![quad(Anchor::Centre)], 1.0);
        assert_eq!(s.label(mode), Some("Play"));
        // not the next page on from it
        s.flow(Page { screen: Screen::Chars, saved: false }, None, vec![quad(Anchor::Centre)], 1.0);
        assert_eq!(s.label(Page { screen: Screen::Chars, saved: false }), None);
        assert_eq!(s.label(mode), Some("Play"));
        s.flow(home, Some(tile), vec![quad(Anchor::Centre)], 1.0);
        s.flow(home, Some(Tile { label: "Online", ..tile }), vec![quad(Anchor::Centre)], 1.0);
        assert_eq!(s.label(mode), Some("Online"));
    }

    /// B813a: Continue's saved games, a page over the home screen, open only from the Continue tile, so its tab reads
    /// "Continue" (the tile's name, its own), back from a match too; shown first thing, with no tile, its own words.
    #[test]
    fn continues_page_reads_its_own_name() {
        let tile = Tile { rect: [20.0, 100.0, 178.0, 68.0], hue: [60.0; 3], name: [32.0, 110.0], size: 22.0, label: "Continue" };
        let home = Page { screen: Screen::Main, saved: false };
        let saved = Page { screen: Screen::Main, saved: true };
        let mut s = Slide::default();
        s.flow(home, Some(tile), vec![quad(Anchor::Centre)], 1.0);
        // the frame it opens (drawn before `flow` sees it) and after
        assert_eq!(s.label(saved), Some("Continue"));
        s.flow(saved, None, vec![quad(Anchor::Centre)], 1.0);
        assert_eq!(s.label(saved), Some("Continue"));
        // into a match from it and back to it: still the Continue tile's page (its colour, its name)
        let playing = Page { screen: Screen::Playing, saved: false };
        s.flow(playing, None, Vec::new(), 1.0);
        s.flow(saved, None, vec![quad(Anchor::Centre)], 1.0);
        assert_eq!(s.label(saved), Some("Continue"));
        // and shown first thing
        assert_eq!(Slide::default().label(saved), None);
        // any page left from home: the frame it opens reads what `flow` then settles on (the zoom's tile, the one
        // stored, whichever tile Continue is), and a match (no zoom, no title) reads nothing after
        for (page, to) in [(saved, Some("Play")), (Page { screen: Screen::Mode, saved: false }, Some("Play")), (playing, None)] {
            let mut s = Slide::default();
            s.flow(home, Some(Tile { label: "Play", ..tile }), vec![quad(Anchor::Centre)], 1.0);
            let first = s.label(page);
            s.flow(page, None, vec![quad(Anchor::Centre)], 1.0);
            assert_eq!(s.label(page), to, "{page:?}");
            if to.is_some() {
                assert_eq!(first, to, "{page:?}");
            }
        }
    }
}
