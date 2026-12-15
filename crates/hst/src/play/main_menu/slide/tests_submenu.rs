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

/// The top bar's band and tab: the title bar's quads (`Anchor::Span`, the wall left out) along the window's top; B1127:
/// and the touch Back button left of the tab where it shows. B1141: a pop-up's dim over the whole window isn't the bar.
fn bar(q: &[Quad]) -> Vec<Quad> {
    let dim = |q: &Quad| q.dst[1] + q.dst[3] > 2.0 * title_bar::FOOT;
    q.iter().filter(|q| (q.anchor == Anchor::Span && !matches!(q.tex, Tex::Sheet(_)) && q.dst[1] < title_bar::FOOT && !dim(q)) || title_bar::back_button_quad(q)).copied().collect()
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

/// B1127: runs `f` on each window the submenu tests lay out on: a desktop window, a phone on its side with the touch
/// pad showing (its band dropped under the pad's shoulder row), and one worked by taps alone (the pad put away, the
/// touch Back button left of the tab), as a phone's menus are.
fn each_window(mut f: impl FnMut(&str, Grid)) {
    let phone = || touch_grid(Vec2::new(874.0, 402.0), [0.0; 4], 1.0);
    f("desktop", Grid::fit(16.0 / 9.0));
    f("phone", phone());
    title_bar::with_taps(true, || f("phone by taps", Grid::fit(874.0 / 402.0)));
}

/// B1127: home → the tile on `row`, its first page settled, with `prep` done to the menu first (a contest's saved
/// state).
fn tile_page(s: &mut Slide, grid: Grid, row: Row, prep: impl FnOnce(&mut Menu)) -> Menu {
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], grid, ..Menu::default() };
    prep(&mut m);
    m.sel = m.main_at(row);
    (0..60).for_each(|_| _ = frame(&m, s));
    press(&mut m, |k| k.ok = true);
    (0..60).for_each(|_| _ = frame(&m, s));
    m
}

/// B1127: from the settled page `m` is on, `go` takes it to the select: every frame of the slide shows the page's top
/// bar.
fn to_select(m: &mut Menu, s: &mut Slide, at: &str, go: impl FnOnce(&mut Menu)) {
    to_select_only(m, s, at, go);
    back_to_page(m, s, at);
}

/// B1127: `to_select`'s way there.
fn to_select_only(m: &mut Menu, s: &mut Slide, at: &str, go: impl FnOnce(&mut Menu)) {
    let want = bar(&frame(m, s));
    assert!(!want.is_empty(), "{at}: the page has a title bar");
    go(m);
    assert_eq!(m.screen, Screen::Chars, "{at}: the select");
    same_bar(m, s, &want, &format!("{at}: to the select"));
}

/// B1127: ○ (1P off its seat first) from the select back to the page it came from, under the same bar.
fn back_to_page(m: &mut Menu, s: &mut Slide, at: &str) {
    let want = bar(&frame(m, s));
    let from = Page::of(m).screen;
    for _ in 0..3 {
        press(m, |k| k.back = true);
        same_bar(m, s, &want, &format!("{at}: ○ to {:?}", m.screen));
        if m.screen != Screen::Chars {
            break;
        }
    }
    assert!(m.screen != from, "{at}: ○ leaves the select");
}

/// B1127: the Daily challenge's page → its select keeps the bar.
#[test]
fn daily_to_select_keeps_the_bar() {
    each_window(|at, grid| {
        let mut s = Slide::default();
        let mut m = tile_page(&mut s, grid, Row::Daily, |_| {});
        to_select(&mut m, &mut s, &format!("{at}: Daily"), |m| press(m, |k| k.ok = true));
    });
}

/// B1127: Gauntlet's start-rank page → its select (Start) keeps the bar.
#[test]
fn gauntlet_to_select_keeps_the_bar() {
    each_window(|at, grid| {
        let mut s = Slide::default();
        let mut m = tile_page(&mut s, grid, Row::Gauntlet, |_| {});
        assert_eq!(m.screen, Screen::Gauntlet, "{at}");
        to_select(&mut m, &mut s, &format!("{at}: Gauntlet"), |m| press(m, |k| k.name = true));
    });
}

/// B1127: Challenge's match list → a match's select keeps the bar.
#[test]
fn challenge_to_select_keeps_the_bar() {
    use hst_data::challenge::{Match, Opponent};
    let foe = Opponent { ai_row: 2, formation: 0, costume: Some(1), handicap: None, weak_row: None };
    let table = vec![Match { id: 0, rank: 0, wins_needed: 1, needs: [None, None], doubles: false, court: None, sets: 1, games: 4, grade: None, handicap: None, reward: None, fixed_camera: false, markers_off: false, opponents: vec![foe] }];
    each_window(|at, grid| {
        let mut s = Slide::default();
        let mut m = tile_page(&mut s, grid, Row::Challenge, |m| {
            m.challenge.progress = Some(crate::play::challenge::Progress::new(&table));
            m.challenge.table = std::sync::Arc::new(table.clone());
        });
        assert_eq!(m.screen, Screen::Challenge, "{at}");
        to_select(&mut m, &mut s, &format!("{at}: Challenge"), |m| press(m, |k| k.ok = true));
    });
}

/// B1127: the Tournament's Standings → Play on a person's match: the select keeps the bar.
#[test]
fn tournament_to_select_keeps_the_bar() {
    use crate::play::tournament::{Cup, Entrant, Entry};
    each_window(|at, grid| {
        let mut s = Slide::default();
        let mut m = tile_page(&mut s, grid, Row::Tournament, |_| {});
        assert_eq!(m.screen, Screen::Tournament, "{at}");
        let e = Entry { entrants: vec![Entrant::person("Dad"), Entrant::computer(), Entrant::computer(), Entrant::computer()], size: 4, rules: Default::default() };
        m.tour.cup = Some(Cup::draw(e, 42));
        m.tour.page = super::super::tour::Page::Standings;
        while let Some((at, sides)) = m.tour_next() {
            if sides.iter().any(|&x| m.tour.cup.as_ref().unwrap().entry.entrants[x].human()) {
                break;
            }
            m.tour_record(at, 0, [1, 0], [[4, 0, 0, 0, 0], [1, 0, 0, 0, 0]], &mut vec![]);
        }
        (0..60).for_each(|_| _ = frame(&m, &mut s));
        to_select(&mut m, &mut s, &format!("{at}: Tournament"), |m| {
            press(m, |k| k.ok = true);
            assert!(m.tour.pick.is_some(), "{at}: the cup's select, not Match's");
        });
    });
}

/// B1127: the online lobby's Mode menu opens and closes over the lobby under the same bar.
#[test]
fn online_mode_menu_keeps_the_bar() {
    each_window(|at, grid| {
        let mut s = Slide::default();
        let mut m = Menu { screen: Screen::Lobby, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], grid, ..Menu::default() };
        super::super::online::sample(&mut m);
        m.net.hosting = true;
        (0..60).for_each(|_| _ = frame(&m, &mut s));
        let want = bar(&frame(&m, &mut s));
        assert!(!want.is_empty(), "{at}: the lobby has a title bar");
        press(&mut m, |k| k.mode = true);
        assert!(m.net.team.ask, "{at}: the Mode menu is up");
        same_bar(&m, &mut s, &want, &format!("{at}: Mode menu open"));
        press(&mut m, |k| k.back = true);
        assert!(!m.net.team.ask, "{at}: ○ closes it");
        same_bar(&m, &mut s, &want, &format!("{at}: Mode menu closed"));
    });
}

/// B1127: R1 / L1 across the Settings tabs: each tab's bar is the same as the first's, on every frame of the switch.
#[test]
fn settings_tabs_keep_the_bar() {
    each_window(|at, grid| {
        let mut s = Slide::default();
        let mut m = tile_page(&mut s, grid, Row::Settings, |_| {});
        assert_eq!(m.screen, Screen::Display, "{at}");
        let want = bar(&frame(&m, &mut s));
        assert!(!want.is_empty(), "{at}: Settings has a title bar");
        for _ in 0..super::super::options::tabs_shown().len() {
            press(&mut m, |k| k.next = true);
            same_bar(&m, &mut s, &want, &format!("{at}: R1 to {:?}", m.screen));
        }
        press(&mut m, |k| k.prev = true);
        same_bar(&m, &mut s, &want, &format!("{at}: L1 to {:?}", m.screen));
    });
}


/// B1127: Match's page → Singles and → Doubles keeps the bar on every window, the touch Back button too, and so does
/// ○ taking 1P off its seat.
#[test]
fn match_to_select_keeps_the_bar_by_taps() {
    for down in [false, true] {
        each_window(|at, grid| {
            let mut s = Slide::default();
            let mut m = tile_page(&mut s, grid, Row::Local, |_| {});
            assert_eq!(m.screen, Screen::Mode, "{at}");
            if down {
                press(&mut m, |k| k.down = true);
            }
            let at = format!("{at}: Match, Doubles {down}");
            to_select_only(&mut m, &mut s, &at, |m| press(m, |k| k.ok = true));
            // ○ takes 1P off its seat under the same bar (a second ○ goes home, B331: no slide back to Match's page)
            let want = bar(&frame(&m, &mut s));
            press(&mut m, |k| k.back = true);
            assert_eq!(m.screen, Screen::Chars, "{at}: 1P off its seat");
            same_bar(&m, &mut s, &want, &format!("{at}: 1P off its seat"));
        });
    }
}

/// B1141: on Match's select, the Mode menu (M / L3 / the Singles or Doubles button) opening, and Doubles or Singles
/// picked on it, keeps the top bar on every frame: the tab, its Back arrow and the band never change.
#[test]
fn select_mode_switch_keeps_the_bar() {
    each_window(|at, grid| {
        let mut s = Slide::default();
        let mut m = tile_page(&mut s, grid, Row::Local, |_| {});
        press(&mut m, |k| k.ok = true);
        (0..60).for_each(|_| _ = frame(&m, &mut s));
        assert_eq!((m.screen, m.doubles), (Screen::Chars, false), "{at}: Singles' select");
        let want = bar(&frame(&m, &mut s));
        for doubles in [true, false] {
            press(&mut m, |k| k.mode = true);
            assert!(m.mode_local.is_some(), "{at}: the Mode menu is up");
            same_bar(&m, &mut s, &want, &format!("{at}: Mode menu open"));
            // Singles and Doubles side by side on the menu's first row, its cursor on the format now
            press(&mut m, |k| if doubles { k.right = true } else { k.left = true });
            assert_eq!(m.mode_local.and_then(super::super::online::mode_menu::choice), Some(super::super::online::mode_menu::Choice::Match(doubles)), "{at}: the cursor on it");
            press(&mut m, |k| k.ok = true);
            assert_eq!((m.screen, m.doubles, m.mode_local), (Screen::Chars, doubles, None), "{at}: switched");
            same_bar(&m, &mut s, &want, &format!("{at}: to Doubles {doubles}"));
        }
    });
}
