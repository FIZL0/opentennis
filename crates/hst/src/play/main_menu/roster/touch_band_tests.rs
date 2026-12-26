//! F136: the roster on a touch screen: the slim strip while a card's grid is scrolled, the costume's < and > buttons.

use super::super::pointer::{self, Act, tests::hits};
use super::super::safe_reach::touch_grid;
use super::super::{Dev, Grid, Screen, Settings};
use super::touch_band::MIN_TAP;
use super::*;
use bevy::math::Vec2;

/// An iPhone on its side (19.5:9, logical px) and a 4:3 tablet.
const PHONE: Vec2 = Vec2::new(874.0, 402.0);
const TABLET: Vec2 = Vec2::new(1024.0, 768.0);

/// The local roster with 1P on the keyboard, played by touch on a `size` screen at its Auto Menu Size, with `mods`
/// characters more so the grid has lines to scroll.
fn touch_roster(size: Vec2, mods: usize) -> Menu {
    let k = Settings::default().menu_scale_on(size.y, true);
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], grid: touch_grid(size, [0.0; 4], k), ..default() };
    m.mods = (0..mods).map(a_mod).collect();
    m
}

/// [`touch_roster`] with 1P's face tapped (F147): the band shows, as F136 / F144 have it.
fn shown_roster(size: Vec2, mods: usize) -> Menu {
    let mut m = touch_roster(size, mods);
    m.players[0].shown = true;
    m
}

pub(super) fn a_mod(i: usize) -> crate::mods::Mod {
    crate::mods::Mod {
        dir: format!("mods/m{i}").into(),
        id: format!("m{i}"),
        name: format!("M{i}"),
        source: String::new(),
        costumes: vec!["a.glb".into()],
        donor: i % 14,
        hand: 1.0,
        base: i % 14,
        overrides: vec![],
        ai_row: i % 14,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None,
        voice_takes: None,
        upscale: true,
        build: Default::default(),
    }
}

fn prev() -> Act {
    pointer::press(|k| k.prev = true)
}

fn next() -> Act {
    pointer::press(|k| k.next = true)
}

/// Scrolled down, 1P's card folds its top band into the slim strip and the grid grows up into the room (no lower foot,
/// more lines on view); scrolled back to the top the band is whole again. At 19.5:9 and 4:3.
#[test]
fn a_scrolled_card_shows_the_slim_strip() {
    for size in [PHONE, TABLET] {
        let mut m = shown_roster(size, 40);
        let whole = m.card_columns(0);
        assert!(!whole.slim, "{size}: at the top the band is whole");
        let (v0, g0) = (m.view(0), whole.parts(0).grid);
        assert!(m.scroll_by(0, 1), "{size}: the grid scrolls");
        let slim = m.card_columns(0);
        assert!(slim.slim, "{size}: scrolled, the slim strip");
        let (v1, g1) = (m.view(0), slim.parts(0).grid);
        assert!(slim.parts(0).top[3] < whole.parts(0).top[3] / 3.0, "{size}: a slim strip {:?}", slim.parts(0).top);
        // B1150: no lower: on a card too short for it all the whole band's grid runs under the Confirm's taller footer
        assert!(g1[1] < g0[1] && g1[1] + g1[3] <= g0[1] + g0[3] + 1e-3, "{size}: the grid grows up: {g0:?} → {g1:?}");
        // B1150: a taller grid; F154b: no fewer rows of faces on view (the first view has a heading too)
        let rows = |v: &View| v.lines[v.top..v.end].iter().filter(|l| matches!(l, Line::Tiles(..))).count();
        assert!(g1[3] > g0[3] && rows(&v1) >= rows(&v0), "{size}: a taller grid, no fewer rows of faces ({v0:?} → {v1:?})");
        // back to the top: whole again
        while m.scroll_by(0, -1) {}
        assert!(!m.card_columns(0).slim && m.scroll[0] == 0, "{size}: whole again at the top");
    }
}

/// Off touch (a mouse or pad on a desktop) the band never folds, however far the grid scrolls.
#[test]
fn off_touch_the_band_stays_whole() {
    let mut m = touch_roster(PHONE, 40);
    m.grid = Grid::fit_at(16.0 / 9.0, 1.0);
    assert!(m.scroll_by(0, 2));
    assert!(!m.card_columns(0).slim);
}

/// On touch the costume's < and > are two buttons of their own over the thumbnail's bottom corners, each taking taps
/// in at least 44 pt each way on a phone, apart, < on the left; the costume pill's halves no longer take them. A
/// desktop keeps the pill's halves and draws no buttons.
#[test]
fn the_costume_arrows_are_two_finger_sized_buttons() {
    for size in [PHONE, TABLET] {
        let m = shown_roster(size, 0);
        let hs = hits(&m).0;
        let find = |a: Act| hs.iter().filter(|h| h.act == a).map(|h| h.rect).collect::<Vec<_>>();
        let (l, r) = (find(prev()), find(next()));
        assert!(l.len() == 1 && r.len() == 1, "{size}: one < and one > ({l:?}, {r:?})");
        let (l, r) = (l[0], r[0]);
        let k = Settings::default().menu_scale_on(size.y, true);
        let pt = |u: f32| u * size.y * k / 448.0;
        for b in [l, r] {
            assert!(b[2] >= MIN_TAP - 1e-3 && b[3] >= MIN_TAP - 1e-3, "{size}: {b:?} under {MIN_TAP} units");
            assert!(pt(b[2]) >= 43.9 && pt(b[3]) >= 43.9, "{size}: {b:?} is {} × {} pt", pt(b[2]), pt(b[3]));
        }
        assert!(l[0] + l[2] <= r[0] + 1e-3, "{size}: apart, < left of > ({l:?}, {r:?})");
        let preview = m.columns().parts(0).preview;
        for b in [l, r] {
            assert!(b[0] >= preview[0] - 1e-3 && b[0] + b[2] <= preview[0] + preview[2] + 1e-3, "{size}: over the thumbnail {preview:?}: {b:?}");
        }
    }
    // four cards on a phone: a narrow thumbnail, the taps still 44 pt each, apart, inside 1P's card
    let mut four = shown_roster(PHONE, 0);
    four.doubles = true;
    let hs = hits(&four).0;
    let (l, r) = (hs.iter().find(|h| h.act == prev()).expect("<").rect, hs.iter().find(|h| h.act == next()).expect(">").rect);
    // F154b: > may reach over the costume pill (no taps of its own here), never the hand's
    let hand = hs.iter().find(|h| h.act == pointer::press(|k| k.hand = true)).expect("the hand").rect;
    assert!(r[0] + r[2] <= hand[0] + 1e-3, "> {r:?} clear of the hand {hand:?}");
    let card = four.columns().parts(0).card;
    assert!(four.columns().parts(0).preview[2] < 2.0 * MIN_TAP, "a narrow thumbnail: {:?}", four.columns().parts(0).preview);
    for b in [l, r] {
        assert!(b[2] >= MIN_TAP - 1e-3 && b[3] >= MIN_TAP - 1e-3, "four cards: {b:?}");
        assert!(b[0] >= card[0] - 1e-3 && b[0] + b[2] <= card[0] + card[2] + 1e-3, "inside the card {card:?}: {b:?}");
    }
    assert!(l[0] + l[2] <= r[0] + 1e-3, "four cards: apart ({l:?}, {r:?})");
    let mut desk = touch_roster(PHONE, 0);
    desk.grid = Grid::fit_at(16.0 / 9.0, 1.0);
    let hs = hits(&desk).0;
    let pills = desk.columns().parts(0).pills;
    let l = hs.iter().find(|h| h.act == prev()).expect("the pill's left half").rect;
    assert!((l[1] - pills[1]).abs() < 4.0, "the desktop's < is the pill's half: {l:?} in {pills:?}");
}

/// The slim strip draws no costume buttons; its costume pill's halves and its hand pill take the taps.
#[test]
fn the_slim_strip_keeps_the_pills_taps() {
    let mut m = shown_roster(PHONE, 40);
    assert!(m.scroll_by(0, 1));
    let hs = hits(&m).0;
    let top = m.card_columns(0).parts(0).top;
    let hand = hs.iter().find(|h| h.act == pointer::press(|k| k.hand = true)).expect("the hand pill").rect;
    assert!(hand[1] >= top[1] - 1e-3 && hand[1] + hand[3] <= top[1] + top[3] + 1e-3, "in the strip {top:?}: {hand:?}");
    for a in [prev(), next()] {
        let b = hs.iter().find(|h| h.act == a).unwrap_or_else(|| panic!("the costume pill's half {a:?}")).rect;
        assert!(b[1] >= top[1] - 1e-3 && b[1] + b[3] <= top[1] + top[3] + 1e-3 && b[3] < MIN_TAP, "a half of the strip's pill {top:?}: {b:?}");
    }
}

/// F144: a tap on a tile while the grid is scrolled (the slim strip) picks the character without confirming and
/// unfolds the band whole (the costume's < > back), the grid staying scrolled where it is; the next drag of the grid
/// folds the band into the slim strip again. F147: a second tap doesn't confirm either: the card's Confirm button does.
#[test]
fn a_tap_while_scrolled_unfolds_the_band() {
    for size in [PHONE, TABLET] {
        let mut m = shown_roster(size, 40);
        assert!(m.scroll_by(0, 2), "{size}: the grid scrolls");
        assert!(m.card_columns(0).slim && !m.costume_arrows(0, true), "{size}: scrolled, the slim strip");
        let (scroll, was) = (m.scroll[0], m.cell(0));
        let hs = hits(&m).0;
        let i = hs
            .iter()
            .filter_map(|h| match h.act {
                Act::Cell(0, i) => Some(i),
                _ => None,
            })
            .find(|&i| {
                let secs = m.sections();
                tabs::unflat(&secs, i).is_some_and(|(s, j)| secs[s].cells[j] != was)
            })
            .expect("another tile on view");
        m.point(Dev::Keys, Act::Cell(0, i), true);
        assert!(!m.players[0].ready && m.cell(0) != was, "{size}: the tap picks, not confirms");
        assert!(!m.card_columns(0).slim && m.costume_arrows(0, true), "{size}: the band whole, its costume < >");
        assert_eq!(m.scroll[0], scroll, "{size}: the grid stays where it is");
        // a drag of the grid folds it again
        m.point(Dev::Keys, Act::Scroll(0, 1), false);
        assert!(m.card_columns(0).slim && !m.costume_arrows(0, true), "{size}: dragged, the slim strip again");
        // unfolded, a tap on the picked tile confirms it
        m.point(Dev::Keys, Act::Cell(0, m.place(0, &m.sections()).unwrap()), true);
        assert!(!m.card_columns(0).slim, "{size}: unfolded by the tap");
        m.point(Dev::Keys, Act::Cell(0, m.place(0, &m.sections()).unwrap()), true);
        assert!(!m.players[0].ready, "{size}: a second tap doesn't confirm (F147)");
        m.point(Dev::Keys, Act::Press(pointer::OK), true);
        assert!(m.players[0].ready, "{size}: Confirm does");
    }
}
