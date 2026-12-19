//! B1172a: the select's join bars against the seats a spare pad's ✕ can really take.

use super::super::super::clubhouse::Party;
use super::super::super::contest::{Contest, challenge_sample};
use super::super::super::{Dev, Menu, Press, Screen};
use super::*;

/// A contest's select (`None`: a normal local match) with 1P on the keyboard.
fn select(kind: Option<Contest>, doubles: bool) -> Menu {
    let mut m = Menu::default();
    match kind {
        Some(Contest::Challenge) => challenge_sample(&mut m, doubles),
        Some(Contest::Gauntlet) => {
            m.gauntlet.doubles = doubles;
            m.contest_gauntlet(&mut Vec::new());
        }
        Some(Contest::Daily) => {
            m.contest_seat(doubles);
            (m.contest, m.screen) = (kind, Screen::Chars);
        }
        None => {
            m.local_start(Dev::Keys, &mut Vec::new());
            m.doubles = doubles;
        }
    }
    assert_eq!((m.screen, m.doubles, m.seats), (Screen::Chars, doubles, [Some(Dev::Keys), None, None, None]));
    m
}

/// The cards that show a join bar with three spare pads, in pad order.
fn bars(m: &Menu) -> Vec<usize> {
    let mut v: Vec<(usize, usize)> = (0..4).filter_map(|p| join_place(m, p).map(|k| (k, p))).collect();
    v.sort();
    v.iter().map(|b| b.1).collect()
}

/// A locked opponent's card has no join bar in the Gauntlet, the Challenge and the Daily, and a spare pad's ✕ there
/// takes no seat.
#[test]
fn locked_opponents_show_no_join_bar() {
    for kind in [Contest::Gauntlet, Contest::Challenge, Contest::Daily] {
        for doubles in [false, true] {
            let m = select(Some(kind), doubles);
            let shown = bars(&m);
            assert!(shown.iter().all(|&p| !m.contest_locked(p)), "{kind:?}, doubles {doubles}: bars on {shown:?}");
        }
        let mut m = select(Some(kind), false);
        m.step(Dev::Pad(Entity::from_raw_u32(7).unwrap()), Press { ok: true, ..default() });
        assert_eq!(m.seats, [Some(Dev::Keys), None, None, None], "{kind:?}");
    }
}

/// The seats a pad can take keep their bars: a doubles run's partner (first in the pad order), a local match's
/// computer players.
#[test]
fn open_seats_keep_their_join_bars() {
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    for (kind, doubles, want) in [(Some(Contest::Gauntlet), true, vec![1]), (Some(Contest::Daily), true, vec![1]), (None, false, vec![1]), (None, true, vec![1, 2, 3])] {
        let mut m = select(kind, doubles);
        assert_eq!(bars(&m), want, "{kind:?}, doubles {doubles}");
        m.step(pad, Press { ok: true, ..default() });
        assert!(m.seats.contains(&Some(pad)), "{kind:?}, doubles {doubles}: {:?}", m.seats);
    }
}

/// B1173: a doubles Challenge's partner card has a join bar only with Friends here on, when a spare pad's ✕ seats
/// player 2 on it; played alone the press takes no seat.
#[test]
fn a_challenge_partner_joins_only_with_friends_here() {
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    for (party, want) in [(Party::Solo, vec![]), (Party::Friends, vec![1])] {
        let mut m = select(Some(Contest::Challenge), true);
        if party == Party::Friends {
            // back to the match list, □ there turns Friends here on, the match opened again
            for k in [Press { back: true, ..default() }, Press { page: true, ..default() }, Press { ok: true, ..default() }] {
                m.step(Dev::Keys, k);
            }
        }
        assert_eq!(m.party(), party);
        assert_eq!((m.screen, m.doubles, m.seats[1]), (Screen::Chars, true, None));
        assert_eq!(bars(&m), want, "{party:?}");
        m.step(pad, Press { ok: true, ..default() });
        assert_eq!(m.seats[1] == Some(pad), !want.is_empty(), "{party:?}: {:?}", m.seats);
    }
}

/// B1172: the button bar says "Join" to a spare pad (the last device used) just where its ✕ takes a seat: not in a
/// singles Gauntlet, Challenge or Daily, nor a doubles Challenge played alone.
#[test]
fn the_button_bar_says_join_only_where_a_pad_can() {
    use super::super::super::legend::groups;
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    for kind in [Some(Contest::Gauntlet), Some(Contest::Challenge), Some(Contest::Daily), None] {
        for doubles in [false, true] {
            let mut m = select(kind, doubles);
            let says = groups(&m, pad, &default()).iter().any(|g| g.items.iter().any(|i| i.label.split(" / ").any(|l| l == "Join")));
            assert_eq!(says, !bars(&m).is_empty(), "{kind:?}, doubles {doubles}");
            m.step(pad, Press { ok: true, ..default() });
            assert_eq!(says, m.seats.contains(&Some(pad)), "{kind:?}, doubles {doubles}: the press");
        }
    }
}
