//! F147: on a touch screen the roster shows no character until a face is tapped; a tap shows it with a Confirm button,
//! and only Confirm picks.

use super::super::pointer::{self, Act, tests::hits};
use super::super::safe_reach::touch_grid;
use super::super::{Dev, Grid, Screen, Settings};
use super::touch_band::MIN_TAP;
use super::*;
use bevy::math::Vec2;

/// An iPhone on its side (19.5:9, logical px) and a 4:3 tablet.
const PHONE: Vec2 = Vec2::new(874.0, 402.0);
const TABLET: Vec2 = Vec2::new(1024.0, 768.0);

/// The local roster with 1P on the keyboard, played by touch on a `size` screen at its Auto Menu Size.
fn touch_roster(size: Vec2) -> Menu {
    let k = Settings::default().menu_scale_on(size.y, true);
    Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], grid: touch_grid(size, [0.0; 4], k), ..default() }
}

/// The Confirm button's tap on `m`, if any.
fn confirm_hit(m: &Menu) -> Option<[f32; 4]> {
    hits(m).0.iter().find(|h| h.act == Act::Press(pointer::OK)).map(|h| h.rect)
}

/// The tiles of 1P's grid on view other than the cursor's (their grid places).
fn other_tiles(m: &Menu) -> Vec<usize> {
    let secs = m.sections();
    let was = m.cell(0);
    hits(m)
        .0
        .iter()
        .filter_map(|h| match h.act {
            Act::Cell(0, i) => Some(i),
            _ => None,
        })
        .filter(|&i| tabs::unflat(&secs, i).is_some_and(|(s, j)| secs[s].cells[j] != was && !m.full(0, secs[s].cells[j])))
        .collect()
}

/// At the grid's top, before any tap, the card shows no character: its band folded into the slim strip (no
/// thumbnail, costume buttons, pills or stats), no Confirm button, no Favorite tap.
#[test]
fn nothing_shows_before_a_tap() {
    for size in [PHONE, TABLET] {
        let m = touch_roster(size);
        assert_eq!(m.scroll[0], 0);
        assert!(m.face_hidden(0), "{size}: waits for a tap");
        assert!(m.card_columns(0).slim && !m.costume_arrows(0, true), "{size}: the band folded at the top");
        assert!(confirm_hit(&m).is_none(), "{size}: no Confirm yet");
        let hs = hits(&m).0;
        let top = m.card_columns(0).parts(0).top;
        let in_top = |r: [f32; 4]| r[1] >= top[1] - 1e-3 && r[1] + r[3] <= top[1] + top[3] + 1e-3;
        assert!(!hs.iter().any(|h| in_top(h.rect) && matches!(h.act, Act::Press(_))), "{size}: no pill or button in the strip");
        assert!(!hs.iter().any(|h| matches!(h.act, Act::Press(k) if k.card)), "{size}: no Favorite tap");
    }
}

/// A tap on a face shows it (the band whole, the cursor on it) with a Confirm button a finger can tap, and doesn't
/// pick it; a tap on another face only shows that one; Confirm picks the face shown.
#[test]
fn a_tap_shows_and_confirm_picks() {
    for size in [PHONE, TABLET] {
        let mut m = touch_roster(size);
        let tiles = other_tiles(&m);
        assert!(tiles.len() >= 2, "{size}: faces on view");
        m.point(Dev::Keys, Act::Cell(0, tiles[0]), true);
        let first = m.cell(0);
        assert!(!m.players[0].ready, "{size}: the tap doesn't pick");
        assert!(!m.face_hidden(0) && !m.card_columns(0).slim, "{size}: the band shows the face");
        let b = confirm_hit(&m).unwrap_or_else(|| panic!("{size}: a Confirm button"));
        assert!(b[2] >= MIN_TAP - 1e-3 && b[3] >= MIN_TAP - 1e-3, "{size}: Confirm takes a finger: {b:?}");
        let card = m.card_columns(0).parts(0).card;
        assert!(b[0] >= card[0] - 1e-3 && b[0] + b[2] <= card[0] + card[2] + 1e-3 && b[1] + b[3] <= card[1] + card[3] + 1e-3, "{size}: on the card {card:?}: {b:?}");
        // the same face again: still not picked
        m.point(Dev::Keys, Act::Cell(0, m.place(0, &m.sections()).unwrap()), true);
        assert!(!m.players[0].ready, "{size}: a second tap doesn't pick");
        // another face: shown, not picked
        let other = other_tiles(&m)[0];
        m.point(Dev::Keys, Act::Cell(0, other), true);
        assert!(!m.players[0].ready && m.cell(0) != first, "{size}: another tap previews it");
        let shown = m.cell(0);
        m.point(Dev::Keys, Act::Press(pointer::OK), true);
        assert!(m.players[0].ready && m.cell(0) == shown, "{size}: Confirm picks the face shown");
    }
}

/// Off touch nothing changes: the band shows from the start, no Confirm button, a click on a face picks it.
#[test]
fn off_touch_a_click_picks() {
    let mut m = touch_roster(PHONE);
    m.grid = Grid::fit_at(16.0 / 9.0, 1.0);
    assert!(!m.face_hidden(0) && !m.card_columns(0).slim);
    assert!(confirm_hit(&m).is_none());
    let i = other_tiles(&m)[0];
    m.point(Dev::Keys, Act::Cell(0, i), true);
    assert!(m.players[0].ready, "a click picks");
}
