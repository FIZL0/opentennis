//! F81: L3 (keyboard: M) and the Mode button open the Mode menu on the local Match roster and the online lobby.

use super::super::online::mode_menu::{Choice, choice};
use super::super::pointer::{Act, OK};
use super::super::{Dev, Effect, Menu, Press, Screen, default};

const NONE: Press = Press { ok: false, ..OK };
const L3: Press = Press { mode: true, ..NONE };
const BACK: Press = Press { back: true, ..NONE };

fn roster() -> Menu {
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players[0].cursor = 6;
    m
}

/// Everything the roster shows that a pick could change.
fn shown(m: &Menu) -> String {
    format!("{:?} {:?} {:?} {:?}", m.screen, m.doubles, m.seats, m.players)
}

/// The cursor on `want`, from wherever the menu opened.
fn cursor_to(m: &mut Menu, want: Choice) {
    for _ in 0..20 {
        if m.mode_local.and_then(choice) == Some(want) {
            return;
        }
        let row = m.mode_local.unwrap();
        m.step(Dev::Keys, Press { right: true, ..NONE });
        if m.mode_local == Some(row) {
            m.step(Dev::Keys, Press { down: true, ..NONE });
            // back to the group's first column
            for _ in 0..3 {
                m.step(Dev::Keys, Press { left: true, ..NONE });
            }
        }
    }
    panic!("no {want:?}");
}

#[test]
fn l3_opens_the_mode_menu_on_the_local_roster_and_changes_nothing_until_a_pick() {
    let mut m = roster();
    let was = shown(&m);
    let fx = m.step(Dev::Keys, L3);
    assert_eq!(m.mode_local.and_then(choice), Some(Choice::Match(false)), "L3: the menu, on Match: Singles");
    assert!(fx.contains(&Effect::Sound(2)), "{fx:?}");
    // every other button moves the menu or does nothing; the roster stays as it was
    for k in [Press { down: true, ..NONE }, Press { up: true, ..NONE }, Press { card: true, ..NONE }, Press { page: true, ..NONE }, Press { name: true, ..NONE }, Press { hand: true, ..NONE }, Press { next: true, ..NONE }, Press { settings: true, ..NONE }, L3] {
        m.step(Dev::Keys, k);
        assert!(m.mode_local.is_some(), "{k:?}: still up");
        assert_eq!(shown(&m), was, "{k:?}: the roster as it was");
    }
    // ○: closed, as it was
    m.step(Dev::Keys, BACK);
    assert_eq!((m.mode_local, shown(&m)), (None, was.clone()), "○ cancels");
    // Cancel chosen: the same
    m.step(Dev::Keys, L3);
    cursor_to(&mut m, Choice::Cancel);
    m.step(Dev::Keys, OK);
    assert_eq!((m.mode_local, shown(&m)), (None, was), "Cancel");
}

#[test]
fn match_doubles_swaps_with_the_picks_on_their_seats() {
    let mut m = roster();
    m.players[0].cursor = 9;
    m.step(Dev::Keys, L3);
    cursor_to(&mut m, Choice::Match(true));
    m.step(Dev::Keys, OK);
    assert_eq!((m.mode_local, m.screen, m.doubles), (None, Screen::Chars, true));
    assert_eq!((m.seats[0], m.players[0].cursor), (Some(Dev::Keys), 9), "1P keeps its seat and pick");
    // and back to singles; the mode it's in already changes nothing
    m.step(Dev::Keys, L3);
    assert_eq!(m.mode_local.and_then(choice), Some(Choice::Match(true)), "opens on the mode now");
    m.step(Dev::Keys, OK);
    assert!(m.doubles, "✕ on the mode now: no change");
    m.step(Dev::Keys, L3);
    cursor_to(&mut m, Choice::Match(false));
    m.step(Dev::Keys, OK);
    assert!(!m.doubles);
}

#[test]
fn another_mode_goes_to_its_setup_with_the_players_kept() {
    for (want, screen) in [(Choice::Team(crate::net::TEAM_GAUNTLET), Screen::Gauntlet), (Choice::Team(crate::net::TEAM_CHALLENGE), Screen::Challenge), (Choice::Tour(false), Screen::Tournament)] {
        let mut m = roster();
        m.seats[1] = Some(Dev::Pad(bevy::prelude::Entity::from_raw_u32(9).unwrap()));
        let seats = m.seats;
        m.step(Dev::Keys, L3);
        cursor_to(&mut m, want);
        m.step(Dev::Keys, OK);
        assert_eq!((m.screen, m.mode_local, m.seats), (screen, None, seats), "{want:?}");
    }
}

#[test]
fn only_1p_and_only_a_match_roster() {
    let pad = Dev::Pad(bevy::prelude::Entity::from_raw_u32(9).unwrap());
    let mut m = roster();
    m.seats[1] = Some(pad);
    m.step(pad, L3);
    assert!(m.mode_local.is_none(), "2P's L3: nothing");
    // a Gauntlet pick's roster: no Mode menu
    let mut m = roster();
    m.contest = Some(super::super::contest::Contest::Gauntlet);
    m.step(Dev::Keys, L3);
    assert!(m.mode_local.is_none(), "a Gauntlet pick");
    // △ stays Favorite on the roster
    let mut m = roster();
    m.step(Dev::Keys, Press { card: true, ..NONE });
    assert!(m.mode_local.is_none(), "△ is Favorite");
}

#[test]
fn the_mode_button_opens_it_and_a_tap_picks() {
    let mut m = roster();
    m.point(Dev::Keys, Act::Press(super::TAP), true);
    let row = m.mode_local.expect("the Mode button: the menu");
    assert_eq!(choice(row), Some(Choice::Match(false)));
    // hovering a choice moves the cursor; a tap on Match: Doubles picks it
    let doubles = (0..20).find(|&i| choice(i) == Some(Choice::Match(true))).unwrap();
    m.point(Dev::Keys, Act::Row(doubles, OK), false);
    assert_eq!(m.mode_local, Some(doubles));
    m.point(Dev::Keys, Act::Row(doubles, OK), true);
    assert_eq!((m.mode_local, m.doubles), (None, true));
    // a press off the box is ○
    m.point(Dev::Keys, Act::Press(super::TAP), true);
    m.point(Dev::Keys, Act::Press(BACK), true);
    assert_eq!((m.mode_local, m.doubles), (None, true));
}

#[test]
fn legend_says_l3_mode_on_the_roster() {
    let m = roster();
    let acts = super::super::legend::acts(&m, Dev::Keys);
    assert!(acts.iter().any(|(a, l)| *a == super::super::legend::Act::Mode && l == "Mode"), "{acts:?}");
    assert_eq!(super::super::legend::menu_keys(super::super::legend::Act::Mode, &Default::default(), true), ["M"]);
}

/// Online: the host's L3 and the Mode button open the Mode menu on the lobby and on the select; the host's △ no
/// longer does (a guest's △ still swaps team).
#[test]
fn online_l3_and_the_mode_button_open_the_lobby_mode_menu() {
    let host = |screen| {
        let mut m = Menu { screen, seats: [Some(Dev::Keys), None, None, None], ..default() };
        super::super::online::sample(&mut m);
        m.net.hosting = true;
        m
    };
    // the lobby: L3
    let mut m = host(Screen::Lobby);
    m.step(Dev::Keys, L3);
    assert!(m.net.team.ask, "the lobby's L3");
    // the select: L3
    let mut m = host(Screen::Chars);
    m.step(Dev::Keys, L3);
    assert!(m.net.team.ask, "the select's L3");
    // the host's △ in the lobby: no Mode menu
    let mut m = host(Screen::Lobby);
    m.step(Dev::Keys, Press { card: true, ..NONE });
    assert!(!m.net.team.ask, "△ no longer opens Mode");
    // the lobby's legend says L3 Mode, not △
    let m = host(Screen::Lobby);
    let acts = super::super::legend::acts(&m, Dev::Keys);
    assert!(acts.iter().any(|(a, l)| *a == super::super::legend::Act::Mode && l == "Mode"), "{acts:?}");
    assert!(!acts.iter().any(|(a, l)| *a == super::super::legend::Act::Card && l == "Mode"), "{acts:?}");
}

/// The local Mode menu fits the screen at any aspect ratio and on a phone, every choice a tap target on it.
#[test]
fn the_local_menu_fits_any_aspect() {
    use super::super::Grid;
    use super::super::online::mode_menu::count;
    use super::super::pointer::tests::{hits, text_with_mods};
    let _ = text_with_mods(0);
    for (aspect, k) in [(4.0 / 3.0, 1.0), (16.0 / 9.0, 1.0), (21.0 / 9.0, 1.0), (19.5 / 9.0, 1.3), (9.0 / 16.0, 1.3), (9.0 / 19.5, 1.5)] {
        let mut m = roster();
        m.grid = Grid::fit_at(aspect, k);
        m.step(Dev::Keys, L3);
        let [l, t, r, b] = m.grid.view;
        let rows: Vec<_> = hits(&m).0.into_iter().filter(|h| matches!(h.act, Act::Row(..))).map(|h| h.rect).collect();
        assert_eq!(rows.len(), count(), "{aspect} {k}");
        for q in rows {
            assert!(q[0] >= l && q[0] + q[2] <= r && q[1] >= t - 0.01 && q[1] + q[3] <= b + 0.01, "{aspect} {k}: {q:?} off {l} {t} {r} {b}");
        }
    }
}

/// The Daily challenge goes to its page (the day's board fetched) with the seats kept; Tournament: Doubles opens a
/// fresh cup as doubles.
#[test]
fn daily_and_tournament_doubles() {
    let mut m = roster();
    let seats = m.seats;
    m.step(Dev::Keys, L3);
    cursor_to(&mut m, Choice::Team(crate::net::daily::TEAM_DAILY));
    let fx = m.step(Dev::Keys, OK);
    assert_eq!((m.screen, m.mode_local, m.seats), (Screen::Online, None, seats), "{fx:?}");
    assert!(fx.contains(&Effect::Online(super::super::online::Fx::Load)), "{fx:?}");
    let mut m = roster();
    m.step(Dev::Keys, L3);
    cursor_to(&mut m, Choice::Tour(true));
    m.step(Dev::Keys, OK);
    assert_eq!(m.screen, Screen::Tournament);
    assert!(m.tour.cup.is_some() || m.tour.entry.rules.doubles, "a fresh cup: doubles");
}
