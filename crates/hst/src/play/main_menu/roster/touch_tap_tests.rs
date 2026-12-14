//! F147: on a touch screen the roster shows no character until a face is tapped; a tap shows it with a Confirm button,
//! and only Confirm picks.

use super::super::pointer::{self, Act, tests::hits};
use super::super::safe_reach::touch_grid;

use super::super::{Dev, Grid, Press, Screen, Settings};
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

/// A first tap on a face whose costumes are all taken shows nothing (the card stays waiting for a tap).
#[test]
fn a_tap_on_a_full_face_shows_nothing() {
    let mut m = touch_roster(PHONE);
    m.mods = vec![super::touch_band_tests::a_mod(0)];
    // the custom character's one costume taken by 2P
    m.seats = [Some(Dev::Keys), None, None, None];
    m.players[1] = super::super::Player { pick: 0, modded: true, ready: true, ..default() };
    let secs = m.sections();
    let i = (0..500)
        .find(|&i| tabs::unflat(&secs, i).is_some_and(|(s, j)| secs[s].cells[j] == Some(Who::Mod(0))))
        .expect("the custom character's face");
    assert!(m.full(0, Some(Who::Mod(0))), "its costume taken");
    m.point(Dev::Keys, Act::Cell(0, i), true);
    assert!(m.face_hidden(0) && !m.players[0].ready, "a full face neither shows nor picks");
}

/// Backing out of Ready keeps the face shown (the player tapped it); a real key on a tablet's keyboard shows the face
/// as off touch.
#[test]
fn unready_keeps_the_face_and_keys_show_it() {
    let mut m = touch_roster(PHONE);
    let i = other_tiles(&m)[0];
    m.point(Dev::Keys, Act::Cell(0, i), true);
    m.point(Dev::Keys, Act::Press(pointer::OK), true);
    assert!(m.players[0].ready);
    m.step(Dev::Keys, Press { back: true, ..default() });
    assert!(!m.players[0].ready && !m.face_hidden(0), "un-readied, the face still shows");
    let mut k = touch_roster(PHONE);
    assert!(k.face_hidden(0));
    k.keys_show_face();
    assert!(!k.face_hidden(0) && confirm_hit(&k).is_some(), "a key shows the face");
}

/// B1150: on a phone (on its side or upright) and a tablet, the Confirm button a face's tap shows is a thumb's target:
/// its tap `MIN_TAP` each way at least, the button drawn as big as the costume's buttons at least and as big as its tap
/// where the card has the room, standing on the footer's foot; its tap reaches no higher than the footer (grown for it)
/// or, on a card too short for it all, the band's foot (not up over the faces), with the band whole or folded.
#[test]
fn confirm_is_a_thumb_target() {
    for size in [PHONE, Vec2::new(390.0, 844.0), TABLET] {
        let mut m = touch_roster(size);
        let tiles = other_tiles(&m);
        m.point(Dev::Keys, Act::Cell(0, tiles[0]), true);
        for scrolled in [false, true] {
            if scrolled {
                m.scroll[0] = 1;
                m.fold_band(0);
            }
            let b = confirm_hit(&m).unwrap_or_else(|| panic!("{size}: a Confirm button"));
            assert!(b[2] >= MIN_TAP - 1e-3 && b[3] >= MIN_TAP - 1e-3, "{size} {scrolled}: Confirm under a thumb: {b:?}");
            let at = m.card_columns(0).parts(0);
            let [_, fy, _, fh] = at.foot;
            let band = at.top[1] + at.top[3];
            assert!((b[1] + b[3] - fy - fh).abs() < 1e-3, "{size} {scrolled}: on the footer's foot {:?}: {b:?}", at.foot);
            assert!(b[1] >= fy.min(band) - 1e-3, "{size} {scrolled}: the tap up over the faces: footer {:?}, band's foot {band}: {b:?}", at.foot);
            let t = super::super::pointer::tests::text_with_mods(0);
            let d = super::super::drawn(&m, &t, &Bindings::default(), &[], 0, 0.0);
            let q = d.out.iter().find(|q| q.dst[0] == b[0] && q.dst[2] == b[2] && (q.dst[1] + q.dst[3] - b[1] - b[3]).abs() < 1e-3).unwrap_or_else(|| panic!("{size} {scrolled}: the button drawn"));
            let room = fy + fh - band;
            assert!(q.dst[3] >= touch_band::LEAST_BUTTON - 1e-3, "{size} {scrolled}: drawn {:?}", q.dst);
            assert!(room < MIN_TAP || (q.dst[1] - b[1]).abs() < 1e-3, "{size} {scrolled}: the button drawn {:?} is its tap {b:?}", q.dst);
        }
    }
}

/// A face tile of player `p`'s grid on view (a stock character, not Random).
fn a_face(m: &Menu, p: usize) -> usize {
    let secs = m.sections();
    hits(m)
        .0
        .iter()
        .find_map(|h| match h.act {
            Act::Cell(q, i) if q == p && tabs::unflat(&secs, i).is_some_and(|(s, j)| matches!(secs[s].cells[j], Some(Who::Disc(_)))) => Some(i),
            _ => None,
        })
        .expect("a face on view")
}

/// Whether player `p`'s card has its touch buttons: Confirm and the costume's < and >.
fn touch_buttons(m: &Menu, p: usize) -> bool {
    confirm_hit(m).is_some() && m.costume_arrows(p, true)
}

/// B1156: 1P picked, a computer player the touch screen adds gets its card's Confirm and costume buttons once a face
/// is tapped for it, and Confirm picks it.
#[test]
fn a_computer_player_gets_the_touch_buttons() {
    let mut m = touch_roster(PHONE);
    m.point(Dev::Keys, Act::Cell(0, a_face(&m, 0)), true);
    m.point(Dev::Keys, Act::Press(pointer::OK), true);
    m.point(Dev::Keys, Act::Grid(1), true);
    assert_eq!(m.driven(Dev::Keys), Some(1), "the screen picks for the computer player");
    m.point(Dev::Keys, Act::Cell(1, a_face(&m, 1)), true);
    assert!(!m.players[1].ready && touch_buttons(&m, 1), "a tap shows the face with Confirm and the costume buttons");
    m.point(Dev::Keys, Act::Press(pointer::OK), true);
    assert!(m.players[1].ready, "Confirm picks for the computer player");
}

/// B1156: a tap on 1P's own card while it picks for a computer player opens 1P's pick again with its touch buttons;
/// once 1P confirms, the computer player's pick comes back.
#[test]
fn picking_again_gets_the_touch_buttons() {
    let mut m = touch_roster(PHONE);
    m.point(Dev::Keys, Act::Cell(0, a_face(&m, 0)), true);
    m.point(Dev::Keys, Act::Press(pointer::OK), true);
    m.point(Dev::Keys, Act::Grid(1), true);
    m.point(Dev::Keys, Act::Grid(0), true);
    assert!(!m.players[0].ready && m.driven(Dev::Keys) == Some(0), "1P picks again");
    assert!(touch_buttons(&m, 0), "with Confirm and the costume buttons");
    m.point(Dev::Keys, Act::Press(pointer::OK), true);
    assert!(m.players[0].ready && m.driven(Dev::Keys) == Some(1), "then the computer player's pick");
}

/// The act drawn for `want` on `m` (the tap a finger on it sends), as the pointer's device sends it.
fn tap_drawn(m: &mut Menu, want: impl Fn(Act) -> bool) {
    let act = hits(m).0.iter().map(|h| h.act).find(|&a| want(a)).unwrap_or_else(|| panic!("no tap for it on {:?}", m.screen));
    let dev = pointer::device(m, &[]);
    m.point(dev, act, true);
}

/// B1160: singles against the computer played by taps alone, every tap on what the screen draws: a face and Confirm
/// pick 1P, the "Tap to add CPU" card adds the computer player, a face and Confirm pick its character; both ready, the
/// computer player on the face tapped for it, and the touch seat named Touch.
#[test]
fn taps_pick_1p_then_the_computer_player() {
    for size in [PHONE, TABLET] {
        let mut m = touch_roster(size);
        let mine = a_face(&m, 0);
        tap_drawn(&mut m, |a| a == Act::Cell(0, mine));
        tap_drawn(&mut m, |a| a == Act::Press(pointer::OK));
        assert!(m.players[0].ready, "{size}: 1P picked");
        tap_drawn(&mut m, |a| a == Act::Grid(1));
        assert!(m.bot(1) && m.driven(pointer::device(&m, &[])) == Some(1), "{size}: the computer player added, the taps pick for it");
        let theirs = a_face(&m, 1);
        tap_drawn(&mut m, |a| a == Act::Cell(1, theirs));
        let shown = m.cell(1);
        assert!(!m.players[1].ready && touch_buttons(&m, 1), "{size}: the face shown with Confirm");
        tap_drawn(&mut m, |a| a == Act::Press(pointer::OK));
        assert!(m.players[1].ready && m.cell(1) == shown, "{size}: Confirm picks the computer player's face");
        super::super::title_bar::with_taps(true, || assert_eq!(super::seat_name::seat_name(&m, 0, &[]), super::seat_name::TOUCH));
    }
}
