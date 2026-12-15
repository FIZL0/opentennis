//! B1115: every way into a page from home lands on that page's own title bar and panels: a tap on a pill or on a tile
//! the cursor isn't on (a finger moves no cursor first) opens what it touched, never the cursor's tile's zoom, name or
//! colour. Checked after the slide's midpoint and at its end.

use super::super::pointer::{Act, OK};
use super::super::super::widescreen::Anchor;
use super::super::{Bindings, Dev, Menu, Press, Quad, Screen, clubhouse, drawn, home::Row};
use super::{Page, Slide};

/// The page's quads as the draw system makes them: with its title tab's label and who's-playing chip.
fn drawn_page(m: &Menu, label: Option<&'static str>) -> Vec<Quad> {
    let text = super::super::pointer::tests::text_with_mods(0);
    let chip = m.page_chip(label);
    super::super::title_bar::labelled(label, || super::super::title_bar::chipped(chip, || drawn(m, &text, &Bindings::default(), &[], 0, 0.0))).out
}

/// One frame as `render.rs` draws it: the row left home by, the title tab's label, the quads through the slide.
fn frame(m: &Menu, s: &mut Slide) -> (Option<&'static str>, Vec<Quad>) {
    s.chose(clubhouse::opener_tile(m));
    let page = Page::of(m);
    let label = s.label(page);
    (label, s.flow(page, clubhouse::chosen_tile(m), drawn_page(m, label), 1.0))
}

fn home_on(r: Row) -> Menu {
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
    m.sel = m.main_at(r);
    m
}

/// A finger's tap on home row `r` (the cursor elsewhere), as the live menu takes it: the act, then `club_return`.
fn tap(m: &mut Menu, r: Row) {
    let i = m.main_at(r);
    m.point(Dev::Keys, Act::Row(i, OK), true);
    m.club_return();
}

/// A press as the live menu takes it: the step, then `club_return`.
fn press(m: &mut Menu, f: impl FnOnce(&mut Press)) {
    let mut k = Press::default();
    f(&mut k);
    m.step(Dev::Keys, k);
    m.club_return();
}

/// 60 frames after a change: each one's label and quads.
fn after(m: &Menu, s: &mut Slide) -> Vec<(Option<&'static str>, Vec<Quad>)> {
    (0..60).map(|_| frame(m, s)).collect()
}

/// From the slide's midpoint on, every frame shows the page `m` is on, wearing `label`: the title bar (`Anchor::Span`,
/// which never moves) as the page draws it, and the page's own quads (moved and faded in, no other screen's); the
/// last frame is the page as drawn.
fn lands(m: &Menu, s: &Slide, frames: &[(Option<&'static str>, Vec<Quad>)], label: Option<&'static str>, what: &str) {
    lands_from(m, s, frames, label, super::HALF as usize, what)
}

/// [`lands`] with the new page's own quads checked from frame `from` on (a zoom's frames before it morph the tile).
fn lands_from(m: &Menu, s: &Slide, frames: &[(Option<&'static str>, Vec<Quad>)], label: Option<&'static str>, from: usize, what: &str) {
    let mut own = drawn_page(m, label);
    if let Some((_, t)) = s.opened.filter(|(p, _)| p.same(Page::of(m))) {
        super::zoom::recolour(&mut own, t.hue);
    }
    let span = |q: &[Quad]| q.iter().filter(|q| q.anchor == Anchor::Span).copied().collect::<Vec<_>>();
    for (i, (l, out)) in frames.iter().enumerate() {
        assert_eq!(*l, label, "{what}: frame {i}'s title tab");
        if i >= from {
            assert_eq!(out.len(), own.len(), "{what}: frame {i} draws only the new page");
            assert_eq!(span(out), span(&own), "{what}: frame {i}'s title bar is the new page's");
        }
    }
    assert_eq!(frames.last().unwrap().1, own, "{what}: settled on the page as drawn");
}

/// The user's report: on a phone, home's Settings pill tapped with the cursor on Match: the Settings page under
/// Match's title tab and its "Local" chip. A pill (Settings; Extras too) opens its page with a plain slide and its own
/// title.
#[test]
fn settings_pill_tapped_from_match() {
    for r in [Row::Settings, Row::Extras] {
        let mut m = home_on(Row::Local);
        let mut s = Slide::default();
        after(&m, &mut s);
        tap(&mut m, r);
        assert!(m.screen != Screen::Main, "{r:?} opened its page");
        let frames = after(&m, &mut s);
        assert!(s.zoom.is_none() && s.opened.is_none(), "{r:?}: no zoom out of a tile");
        lands(&m, &s, &frames, None, &format!("{r:?} pill tapped"));
        assert_eq!(m.page_chip(None), None, "{r:?}: no who's-playing chip");
    }
}

/// The same pill reached with the cursor (↑ / → onto it, then ✕): its own title too.
#[test]
fn settings_pill_pressed() {
    let mut m = home_on(Row::Settings);
    let mut s = Slide::default();
    after(&m, &mut s);
    press(&mut m, |k| k.ok = true);
    assert_eq!(m.screen, Screen::Display);
    let frames = after(&m, &mut s);
    lands(&m, &s, &frames, None, "Settings pill pressed");
}

/// Start on home (N, a pad's Start) opens Settings wherever the cursor is, Back coming home to that tile: with the
/// cursor on Match, Settings still slides in under its own title, not out of the Match tile.
#[test]
fn start_from_match() {
    let mut m = home_on(Row::Local);
    let mut s = Slide::default();
    after(&m, &mut s);
    press(&mut m, |k| k.name = true);
    assert_eq!(m.screen, Screen::Display);
    let frames = after(&m, &mut s);
    assert!(s.opened.is_none(), "not Match's page");
    lands(&m, &s, &frames, None, "Start from Match");
    press(&mut m, |k| k.back = true);
    assert_eq!((m.screen, m.main_rows()[m.sel]), (Screen::Main, Row::Local), "back on Match");
}

/// A tap on a tile the cursor isn't on zooms out of the tapped tile and its page wears that tile's name, not the
/// cursor's tile's.
#[test]
fn other_tile_tapped() {
    for r in [Row::Gauntlet, Row::Challenge, Row::Mods] {
        let mut m = home_on(Row::Local);
        let mut s = Slide::default();
        after(&m, &mut s);
        let want = clubhouse::chosen_tile(&home_on(r)).expect("a tile").label;
        tap(&mut m, r);
        assert!(m.screen != Screen::Main, "{r:?} opened a page");
        let mut frames = Vec::new();
        let mut zoomed = 0;
        for _ in 0..60 {
            frames.push(frame(&m, &mut s));
            if let Some(z) = &s.zoom {
                assert_eq!(z.tile.label, want, "{r:?}: the zoom comes out of the tapped tile");
                zoomed = frames.len();
            }
        }
        assert!(zoomed > 0, "{r:?}: zoomed");
        // the zoom morphs the tile into the page's title bar, so the page is whole from its end on
        lands_from(&m, &s, &frames, Some(want), zoomed, &format!("{r:?} tapped"));
    }
}

/// Match's page (its select, opened from the Match tile), then the Settings key (O, R3; the select's Settings pill on
/// a touch screen): a plain slide to Settings under its own title; Back slides back to the select, which wears Match's
/// title again.
#[test]
fn settings_from_the_select_and_back() {
    let mut m = home_on(Row::Local);
    let mut s = Slide::default();
    after(&m, &mut s);
    press(&mut m, |k| k.ok = true);
    let mut guard = 0;
    while m.screen != Screen::Chars && guard < 4 {
        after(&m, &mut s);
        press(&mut m, |k| k.ok = true);
        guard += 1;
    }
    assert_eq!(m.screen, Screen::Chars, "Match's select");
    let select = after(&m, &mut s).last().unwrap().0;
    press(&mut m, |k| k.settings = true);
    assert_eq!(m.screen, Screen::Display);
    let frames = after(&m, &mut s);
    lands(&m, &s, &frames, None, "Settings from the select");
    press(&mut m, |k| k.back = true);
    assert_eq!(m.screen, Screen::Chars);
    let frames = after(&m, &mut s);
    lands(&m, &s, &frames, select, "back to the select");
}

/// Back and forth quickly, taps mid-slide: Settings' pill, Back a few frames in, Match's tile, Back, the pill again;
/// whatever was cut short, Settings ends under its own title and Match's page under Match's.
#[test]
fn quick_back_and_forth() {
    let mut m = home_on(Row::Local);
    let mut s = Slide::default();
    after(&m, &mut s);
    for n in [1, 3, 5, 9, 12] {
        tap(&mut m, Row::Settings);
        let own = drawn_page(&m, None);
        for i in 0..n {
            let (l, out) = frame(&m, &mut s);
            assert_eq!(l, None, "Settings' own title {n} frames in");
            if i >= super::HALF as usize {
                assert_eq!(out.len(), own.len(), "only Settings' quads past the midpoint ({n}, frame {i})");
            }
        }
        press(&mut m, |k| k.back = true);
        assert_eq!(m.screen, Screen::Main);
        for _ in 0..n {
            frame(&m, &mut s);
        }
        tap(&mut m, Row::Local);
        for _ in 0..n {
            assert_eq!(frame(&m, &mut s).0, Some("Match"), "Match's page {n} frames in");
        }
        press(&mut m, |k| k.back = true);
        for _ in 0..n {
            frame(&m, &mut s);
        }
    }
    tap(&mut m, Row::Settings);
    let frames = after(&m, &mut s);
    lands(&m, &s, &frames, None, "Settings at last");
}
