//! B841: back out of a page, then move the cursor a frame later, before the slide (or the zoom back into the tile)
//! has finished: the move never breaks it. The zoom still lands in the tile the page came from, the cursor's new tile
//! shows chosen from the home's first visible frame, and it all settles on the home as drawn.

use super::super::{Bindings, Dev, GOLD, Menu, Press, Quad, Screen, Tex, clubhouse, drawn, home::Row};
use super::{Page, Slide};

/// The menu's quads this frame, as the draw system makes them.
fn quads(m: &Menu) -> Vec<Quad> {
    let text = super::super::pointer::tests::text_with_mods(0);
    drawn(m, &text, &Bindings::default(), &[], 0, 0.0).out
}

/// One frame on screen: the menu's quads through the slide (one 60 Hz frame).
fn frame(m: &Menu, slide: &mut Slide) -> Vec<Quad> {
    slide.flow(Page::of(m), clubhouse::chosen_tile(m), quads(m), 1.0)
}

/// A step as the live menu takes it: the press, then the frame's `club_return`.
fn step(m: &mut Menu, f: impl FnOnce(&mut Press)) {
    let mut k = Press::default();
    f(&mut k);
    m.step(Dev::Keys, k);
    m.club_return();
}

fn signed_in(m: Menu) -> Menu {
    Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..m }
}

/// The chosen tile's gold border in the home's quads: where it is.
fn border(home: &[Quad], m: &Menu) -> usize {
    let [x, y, w, h] = clubhouse::chosen_tile(m).expect("a chosen tile").rect;
    home.iter()
        .position(|q| q.tex == Tex::Solid && q.rgb == GOLD && (q.dst[0] - x).abs() < 14.0 && (q.dst[1] - y).abs() < 14.0 && (q.dst[2] - w).abs() < 20.0 && (q.dst[3] - h).abs() < 20.0)
        .expect("the chosen tile's border")
}

/// From home on row `r`: ✕, the page settled, Back, and a frame later → (← on the last tile; the slide still under
/// way): the cursor on the next tile; then the frames until it settles. Returns the menu, those frames (from the move
/// on) and each one's zoom under way (its tile's name, whether it's chosen, its box).
#[allow(clippy::type_complexity)]
fn back_then_move(m: Menu, r: Row) -> (Menu, Vec<Vec<Quad>>, Vec<Option<(&'static str, bool, [f32; 4])>>) {
    let mut m = signed_in(m);
    m.sel = m.main_at(r);
    let mut s = Slide::default();
    for _ in 0..5 {
        frame(&m, &mut s);
    }
    step(&mut m, |k| k.ok = true);
    assert!(m.screen != Screen::Main || m.saved.open, "{r:?} opened a page");
    for _ in 0..60 {
        frame(&m, &mut s);
    }
    step(&mut m, |k| k.back = true);
    assert_eq!((m.screen, m.saved.open, m.main_rows()[m.sel]), (Screen::Main, false, r), "back home on {r:?}");
    frame(&m, &mut s);
    let was = m.sel;
    step(&mut m, |k| k.right = true);
    if m.sel == was {
        // the last tile (Continue's): ← to the one before it
        step(&mut m, |k| k.left = true);
    }
    assert_ne!(m.sel, was, "{r:?}: the cursor moved");
    let mut zooms = Vec::new();
    let frames = (0..60)
        .map(|_| {
            let out = frame(&m, &mut s);
            zooms.push(s.zoom.as_ref().map(|z| (z.tile.label, z.lit, z.tile.rect)));
            out
        })
        .collect();
    (m, frames, zooms)
}

/// The zoom back into a tile (Match's page; Continue's page over home; M209: Mods' page): it keeps heading for the tile it left, drawn
/// as that tile now is (not chosen), never the one the cursor moved to; the new tile's gold border shows with the
/// home from its first visible frame; it settles on the home as drawn.
#[test]
fn back_then_move_mid_zoom() {
    for (m, r) in [(Menu::default(), Row::Local), (super::super::continue_screen::tests::with_saves(2), Row::Continue), (Menu::default(), Row::Mods)] {
        let (m, frames, zooms) = back_then_move(m, r);
        let home = quads(&m);
        let k = border(&home, &m);
        let left = clubhouse::chosen_tile(&signed_in(Menu { sel: m.main_at(r), ..m.clone() })).expect("the tile left");
        let now = clubhouse::chosen_tile(&m).expect("the tile moved to");
        assert_ne!(left.label, now.label);
        // the zoom under way still heads for the tile left, as a plain tile, inside where it breathed
        let under_way = zooms.iter().take_while(|z| z.is_some()).count();
        assert!(under_way > 10, "{r:?}: the zoom carried on after the move ({under_way} frames)");
        for &(label, lit, [x, y, w, h]) in zooms.iter().flatten() {
            assert_eq!(label, left.label, "{r:?}: the zoom's tile");
            let [lx, ly, lw, lh] = left.rect;
            assert!(x >= lx - 4.0 && y >= ly - 4.0 && x + w <= lx + lw + 4.0 && y + h <= ly + lh + 4.0, "{r:?}: lands in its own box");
            assert!(!lit, "{r:?}: as a tile not chosen");
        }
        assert!(zooms.last().unwrap().is_none(), "{r:?}: the zoom ended");
        // every frame the home shows in: the new tile's border, at its place as the home moves (same box)
        let mut seen = 0;
        for out in &frames {
            if let Some(q) = out.iter().find(|q| q.tex == Tex::Solid && q.rgb == GOLD && q.dst[1..] == home[k].dst[1..] && q.alpha > 0.0) {
                assert!((q.dst[0] - home[k].dst[0]).abs() <= super::TRAVEL, "{r:?}: the border rides the home");
                seen += 1;
            }
        }
        assert!(seen > 30, "{r:?}: the new tile chosen while the home comes in ({seen} frames)");
        assert_eq!(frames.last().unwrap(), &home, "{r:?}: settled on the home as drawn");
    }
}

/// A plain slide back (Settings' pill opened its page; Extras' too): → a frame after Back: the page leaves, then the
/// home (the cursor where it moved) comes in and stays, never the page again; it settles on the home as drawn.
#[test]
fn back_then_move_mid_slide() {
    for r in [Row::Settings, Row::Extras] {
        let (m, frames, _) = back_then_move(Menu::default(), r);
        let home = quads(&m);
        let is_home = |out: &Vec<Quad>| out.len() == home.len() && out.iter().zip(&home).all(|(a, b)| a.tex == b.tex && a.rgb == b.rgb && a.dst[1..] == b.dst[1..]);
        let from = frames.iter().position(is_home).expect("the home comes in");
        assert!(from <= super::HALF as usize, "{r:?}: the home from the slide's midpoint ({from})");
        assert!(frames[from..].iter().all(is_home), "{r:?}: the home stays once in");
        assert_eq!(frames.last().unwrap(), &home, "{r:?}: settled on the home as drawn");
    }
}

/// Repeated fast: in and out of Match's page and a cursor move every few frames, never letting a slide finish; once
/// the presses stop it settles on the page shown, as drawn.
#[test]
fn back_and_move_repeated_fast() {
    let mut m = signed_in(Menu::default());
    let mut s = Slide::default();
    frame(&m, &mut s);
    for i in 0..24 {
        if m.screen == Screen::Main {
            if i % 3 == 2 {
                step(&mut m, |k| k.right = true);
            } else {
                step(&mut m, |k| k.ok = true);
            }
        } else {
            step(&mut m, |k| k.back = true);
        }
        for _ in 0..1 + i % 4 {
            frame(&m, &mut s);
        }
    }
    // where the presses stopped, then home
    for _ in 0..2 {
        let frames: Vec<_> = (0..60).map(|_| frame(&m, &mut s)).collect();
        assert_eq!(frames.last().unwrap(), &quads(&m), "settled on {:?} as drawn", m.screen);
        while m.screen != Screen::Main {
            step(&mut m, |k| k.back = true);
        }
    }
}
