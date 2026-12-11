//! B1116: a screen's submenus keep one top bar. Match's Singles / Doubles page and the character select it opens wear
//! the same title band and tab, in the Match tile's name and colour, on every frame of the slide
//! between them: the band and tab never change size, words or colour, and no frame shows a bar half laid out.

use super::super::super::widescreen::Anchor;
use super::super::safe_reach::touch_grid;
use super::super::{Bindings, Dev, Grid, Menu, Press, Quad, Screen, Tex, clubhouse, drawn, home::Row, title_bar};
use super::{Page, Slide};
use bevy::math::Vec2;

/// The page's quads as the draw system makes them: with its title tab's label and who's-playing chip.
fn drawn_page(m: &Menu, label: Option<&'static str>) -> Vec<Quad> {
    let text = super::super::pointer::tests::text_with_mods(0);
    let chip = m.page_chip(label);
    title_bar::labelled(label, || title_bar::chipped(chip, || drawn(m, &text, &Bindings::default(), &[], 0, 0.0))).out
}

/// One frame as `render.rs` draws it.
fn frame(m: &Menu, s: &mut Slide) -> Vec<Quad> {
    s.chose(clubhouse::opener_tile(m));
    let page = Page::of(m);
    let label = s.label(page);
    s.flow(page, clubhouse::chosen_tile(m), drawn_page(m, label), 1.0)
}

/// A press as the live menu takes it: the step, then `club_return`.
fn press(m: &mut Menu, f: impl FnOnce(&mut Press)) {
    let mut k = Press::default();
    f(&mut k);
    m.step(Dev::Keys, k);
    m.club_return();
}

/// The top bar's band and tab: the title bar's quads (`Anchor::Span`, the wall left out) along the window's top.
fn bar(q: &[Quad]) -> Vec<Quad> {
    q.iter().filter(|q| q.anchor == Anchor::Span && !matches!(q.tex, Tex::Sheet(_)) && q.dst[1] < title_bar::FOOT).copied().collect()
}

/// Home → the Match tile → its Singles / Doubles page, settled, laid out on `grid`.
fn match_page(s: &mut Slide, grid: Grid) -> Menu {
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], grid, ..Menu::default() };
    m.sel = m.main_at(Row::Local);
    (0..60).for_each(|_| _ = frame(&m, s));
    press(&mut m, |k| k.ok = true);
    assert_eq!(m.screen, Screen::Mode, "the Match tile opens Singles / Doubles");
    (0..60).for_each(|_| _ = frame(&m, s));
    m
}

/// Every frame of the slide from the page `m` was on to the one it's on now shows `want`'s top bar.
fn same_bar(m: &Menu, s: &mut Slide, want: &[Quad], what: &str) {
    for i in 0..60 {
        let out = frame(m, s);
        let got = bar(&out);
        assert_eq!(got, want, "{what}: frame {i}'s top bar");
    }
}

/// The report: picking Singles or Doubles on Match's page slides to the select under the same bar (the tab reading
/// Match, the band in the tile's colour); ○ taking 1P off its seat keeps it too.
#[test]
fn match_singles_doubles_keep_the_bar() {
    // a desktop window, and a phone on its side with the touch pad (the band dropped under its shoulder row)
    let grids = [("desktop", Grid::fit(16.0 / 9.0)), ("phone", touch_grid(Vec2::new(874.0, 402.0), [0.0; 4], 1.0))];
    for ((at, grid), down) in grids.into_iter().flat_map(|g| [(g, false), (g, true)]) {
        let mut s = Slide::default();
        let mut m = match_page(&mut s, grid);
        if at == "phone" {
            assert!(m.pad_drop() > 0.0, "the phone's band is dropped");
        }
        let want = bar(&frame(&m, &mut s));
        assert!(!want.is_empty(), "Match's page has a title bar");
        if down {
            press(&mut m, |k| k.down = true);
        }
        press(&mut m, |k| k.ok = true);
        assert_eq!((m.screen, m.doubles), (Screen::Chars, down), "the select, in the format picked");
        same_bar(&m, &mut s, &want, &format!("{at}: to {}", if down { "Doubles" } else { "Singles" }));
        // ○ first takes 1P off its seat, the select staying under the same bar (a second ○ goes home, B331)
        press(&mut m, |k| k.back = true);
        assert_eq!((m.screen, m.seats[0]), (Screen::Chars, Some(Dev::Open)), "1P off its seat");
        same_bar(&m, &mut s, &want, &format!("{at}: 1P off its seat"));
    }
}

/// The select's pills (Settings where it shows, then Mode) sit right of the tab and its who's-playing chip, on phones at a few Menu
/// Sizes and on a desktop window.
#[test]
fn the_pills_clear_the_chip() {
    let grids = [Grid::fit(16.0 / 9.0), touch_grid(Vec2::new(874.0, 402.0), [0.0; 4], 1.0), touch_grid(Vec2::new(874.0, 402.0), [0.0; 4], 1.3), touch_grid(Vec2::new(852.0, 393.0), [59.0, 0.0, 59.0, 21.0], 1.25)];
    for grid in grids {
        let mut s = Slide::default();
        let mut m = match_page(&mut s, grid);
        press(&mut m, |k| k.ok = true);
        let out = (0..40).map(|_| frame(&m, &mut s)).last().unwrap();
        let l = m.grid.view[0];
        // the chip: the rounded pill under the band right of the tab
        let chip = out.iter().filter(|q| q.anchor == Anchor::Span && q.round[0] > 0.0 && q.dst[0] > 100.0 && q.dst[1] >= title_bar::BAND_FILL).map(|q| l + q.dst[0] + q.dst[2]).fold(f32::MIN, f32::max);
        assert!(chip > l, "{:?}: the chip shows", m.grid.view);
        let chip_words = m.page_chip(s.label(Page::of(&m)));
        let hits = title_bar::chipped(chip_words, || super::super::pointer::tests::hits(&m).0);
        let row = [super::super::settings_pill::TAP, super::super::mode_local::TAP].map(super::super::pointer::Act::Press);
        let pills: Vec<_> = hits.iter().filter(|h| row.contains(&h.act)).map(|h| h.rect).collect();
        assert!(!pills.is_empty(), "{:?}: the row's pills", m.grid.view);
        for p in pills {
            assert!(p[0] >= chip, "{:?}: pill {p:?} over the chip (to {chip})", m.grid.view);
        }
    }
}
