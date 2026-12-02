//! B843: the main menu's chosen tile across the title screen (splash): drawn, breathing, from the first main-menu
//! frame after the splash, and still there while the main menu leaves for the splash.

use super::super::{Bindings, Dev, GOLD, Menu, Quad, Screen, Tex, clubhouse, drawn};
use super::{HALF, Page, Slide};

/// The menu's quads this frame, as the draw system makes them.
fn quads(m: &Menu) -> Vec<Quad> {
    let text = super::super::pointer::tests::text_with_mods(0);
    drawn(m, &text, &Bindings::default(), &[], 0, 0.0).out
}

/// One frame on screen: the menu's quads through the slide (one 60 Hz frame).
fn frame(m: &Menu, slide: &mut Slide) -> Vec<Quad> {
    slide.flow(Page::of(m), clubhouse::chosen_tile(m), quads(m), 1.0)
}

/// The main menu's quads, the place in them of the chosen tile's gold border (the gold quad round its box), and of
/// its name (the tile's other words stay put, F25).
fn home(m: &Menu) -> (Vec<Quad>, usize) {
    let main = quads(m);
    let [x, y, w, h] = clubhouse::chosen_tile(m).expect("a chosen tile").rect;
    let k = main
        .iter()
        .position(|q| q.tex == Tex::Solid && q.rgb == GOLD && (q.dst[0] - x).abs() < 14.0 && (q.dst[1] - y).abs() < 14.0 && (q.dst[2] - w).abs() < 20.0 && (q.dst[3] - h).abs() < 20.0)
        .expect("the chosen tile's border");
    (main, k)
}

/// Each frame of `frames` that shows the main menu (its quads, moved and faded together by the slide): the chosen
/// tile's border is there, faded and moved with the rest of the menu; how many frames showed it, and how many of
/// them with it seen (alpha above 0).
fn tile_with_menu(frames: &[Vec<Quad>], main: &[Quad], k: usize) -> (usize, usize) {
    // a quad of the menu that moves and fades with it (centred, fully opaque on the menu): its share of full
    let r = main.iter().position(|q| q.anchor == super::Anchor::Centre && q.alpha == 128.0 && q.tex == Tex::Font).expect("centred words");
    let mut shown = (0, 0);
    for out in frames.iter().filter(|out| out.len() == main.len() && out.iter().zip(main).all(|(a, b)| a.tex == b.tex)) {
        let (rim, at) = (out[k], out[r]);
        assert_eq!((rim.tex, rim.rgb), (Tex::Solid, GOLD), "the chosen tile's border in its place");
        // seen exactly when the menu is: from its first visible frame, never later
        assert_eq!(rim.alpha > 0.0, at.alpha > 0.0, "the tile shows with the menu");
        let a = at.alpha / main[r].alpha;
        assert!((rim.alpha - main[k].alpha * a).abs() < 1e-3, "faded as the menu: {} vs {}", rim.alpha, main[k].alpha * a);
        let dx = at.dst[0] - main[r].dst[0];
        assert!((rim.dst[0] - main[k].dst[0] - dx).abs() < 1e-3, "moved with the menu");
        assert_eq!(rim.dst[1..], main[k].dst[1..], "same box");
        shown.0 += 1;
        shown.1 += (rim.alpha > 0.0) as usize;
    }
    shown
}

fn signed_in() -> Menu {
    Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..Default::default() }
}

/// Fresh start: the splash, its press, then the main menu (as the splash's `tick` turns to it): from the first frame
/// the main menu shows, its chosen tile shows with it, never left out until the cursor moves.
#[test]
fn chosen_tile_shows_from_the_first_frame_after_the_splash() {
    let mut m = Menu { screen: Screen::Press, ..Default::default() };
    let mut slide = Slide::default();
    for _ in 0..10 {
        frame(&m, &mut slide);
    }
    assert!(m.splash_step(Dev::Keys, true));
    for _ in 0..10 {
        frame(&m, &mut slide);
    }
    (m.screen, m.sel) = (Screen::Main, 0);
    let (main, k) = home(&m);
    let frames: Vec<_> = (0..40).map(|_| frame(&m, &mut slide)).collect();
    let (menu, seen) = tile_with_menu(&frames, &main, k);
    // the splash leaves for half the slide, then the menu comes in over the other half and stays
    assert_eq!(menu, 40 - HALF as usize, "the main menu from the slide's midpoint on");
    assert_eq!(seen, menu - 1, "the tile from the menu's first visible frame (the midpoint's is fully faded)");
    assert_eq!(frames.last().unwrap(), &main, "landed: the main menu as drawn");
}

/// Back from the main menu to the splash: the chosen tile stays on the leaving menu, faded and moved with it, for
/// every frame it shows; and coming back to the main menu from there (the second time round) it shows again from
/// the first frame.
#[test]
fn chosen_tile_stays_while_the_main_menu_leaves_for_the_splash() {
    let mut m = signed_in();
    m.sel = 2;
    let mut slide = Slide::default();
    for _ in 0..10 {
        frame(&m, &mut slide);
    }
    let (main, k) = home(&m);
    m.splash_back();
    assert_eq!(m.screen, Screen::Press);
    let frames: Vec<_> = (0..40).map(|_| frame(&m, &mut slide)).collect();
    let (menu, seen) = tile_with_menu(&frames, &main, k);
    assert_eq!((menu, seen), (HALF as usize, HALF as usize), "the leaving menu with its tile for the slide's first half");
    // the splash, then the main menu again
    assert!(m.splash_step(Dev::Keys, true));
    (m.screen, m.sel) = (Screen::Main, 0);
    let (main, k) = home(&m);
    let frames: Vec<_> = (0..40).map(|_| frame(&m, &mut slide)).collect();
    let (menu, seen) = tile_with_menu(&frames, &main, k);
    assert_eq!((menu, seen), (40 - HALF as usize, 40 - HALF as usize - 1), "back on the main menu");
}

/// B844: a true fresh start answered by `answer` (the splash's press as that device sends it), then the main menu as
/// the splash's `tick` turns to it: the press took 1P for `dev` and left the menu on the splash, and from the first
/// frame the main menu shows, its chosen tile shows with it.
fn fresh_start(dev: Dev, answer: impl FnOnce(&mut Menu)) {
    let mut m = Menu { screen: Screen::Press, ..Default::default() };
    let mut slide = Slide::default();
    for _ in 0..10 {
        frame(&m, &mut slide);
    }
    answer(&mut m);
    assert_eq!((m.screen, m.p1), (Screen::Press, Some(dev)), "the press takes 1P and stays on the splash");
    for _ in 0..10 {
        frame(&m, &mut slide);
    }
    (m.screen, m.sel) = (Screen::Main, 0);
    let (main, k) = home(&m);
    let frames: Vec<_> = (0..40).map(|_| frame(&m, &mut slide)).collect();
    let (menu, seen) = tile_with_menu(&frames, &main, k);
    assert_eq!(menu, 40 - HALF as usize, "the main menu from the slide's midpoint on");
    assert_eq!(seen, menu - 1, "the tile from the menu's first visible frame");
    assert_eq!(frames.last().unwrap(), &main, "landed: the main menu as drawn");
}

/// B844: a gamepad's Start on the splash (✕ and Start at once, as `step_sys` reads it): the tile from the first frame.
#[test]
fn chosen_tile_after_a_pads_start_on_the_splash() {
    let pad = Dev::Pad(bevy::prelude::Entity::from_raw_u32(3).unwrap());
    fresh_start(pad, |m| {
        m.step(pad, super::super::Press { ok: true, name: true, ..Default::default() });
    });
}

/// B844: a phone's tap on the splash (its middle, through the splash's own hits as `pointer` sends them): the tile
/// from the first frame.
#[test]
fn chosen_tile_after_a_tap_on_the_splash() {
    fresh_start(Dev::Keys, |m| {
        let (hits, outside) = super::super::pointer::tests::hits(m);
        let a = super::super::pointer::hit_at(&hits, bevy::math::Vec2::new(0.5, 0.5), 4.0 / 3.0, 1.0, 12.0).or(outside).expect("the splash takes the tap");
        m.point(Dev::Keys, a, true);
    });
}
