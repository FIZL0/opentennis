//! B1174: the select's legend offers Join to a spare controller only where its ✕ takes a seat.

use super::super::clubhouse::Party;
use super::super::contest::{Contest, challenge_sample};
use super::super::{Menu, Press};
use super::*;

/// A select (`kind` `None`: a normal local match) with 1P on the keyboard; `friends`: a Challenge opened with Friends here on,
/// which plays a singles match as doubles too.
fn select(kind: Option<Contest>, doubles: bool, friends: bool) -> Menu {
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
    if friends {
        // back to the match list, □ there turns Friends here on, the match opened again
        for k in [Press { back: true, ..default() }, Press { page: true, ..default() }, Press { ok: true, ..default() }] {
            m.step(Dev::Keys, k);
        }
    }
    assert_eq!(m.party() == Party::Friends, friends);
    assert_eq!((m.screen, m.doubles, m.seats), (Screen::Chars, doubles || friends, [Some(Dev::Keys), None, None, None]));
    m
}

/// Checks the legend with unseated `pad` used last, its own entries and the whole strip, then its ✕: both say `want`.
fn check(m: &mut Menu, pad: Dev, want: bool, what: &str) {
    let join = |v: &[(Act, String)]| v.iter().any(|(_, l)| l == "Join");
    assert_eq!(join(&acts(m, pad)), want, "{what}: the pad's entries");
    // the strip joins the players' labels: "Ready / Join"
    let shown = groups(m, pad, &Bindings::default()).iter().any(|g| g.items.iter().any(|i| i.label.split(" / ").any(|l| l == "Join")));
    assert_eq!(shown, want, "{what}: the strip");
    m.step(pad, Press { ok: true, ..default() });
    assert_eq!(m.seats.contains(&Some(pad)), want, "{what}: the press, {:?}", m.seats);
}

fn pad(n: u32) -> Dev {
    Dev::Pad(Entity::from_raw_u32(n).unwrap())
}

#[test]
fn gauntlet_offers_join_for_the_partner_only() {
    check(&mut select(Some(Contest::Gauntlet), false, false), pad(7), false, "singles");
    let mut m = select(Some(Contest::Gauntlet), true, false);
    check(&mut m, pad(7), true, "doubles");
    check(&mut m, pad(8), false, "doubles, partner seated");
}

#[test]
fn daily_offers_join_for_the_partner_only() {
    check(&mut select(Some(Contest::Daily), false, false), pad(7), false, "singles");
    let mut m = select(Some(Contest::Daily), true, false);
    check(&mut m, pad(7), true, "doubles");
    check(&mut m, pad(8), false, "doubles, partner seated");
}

#[test]
fn challenge_singles_offers_no_join() {
    check(&mut select(Some(Contest::Challenge), false, false), pad(7), false, "singles");
}

#[test]
fn challenge_doubles_offers_join_with_friends_here_only() {
    check(&mut select(Some(Contest::Challenge), true, false), pad(7), false, "alone");
    for doubles in [false, true] {
        let mut m = select(Some(Contest::Challenge), doubles, true);
        check(&mut m, pad(7), true, "friends here");
        check(&mut m, pad(8), false, "friends here, partner seated");
    }
}

/// A normal local match: every computer seat can be taken, and a third device turns singles into doubles.
#[test]
fn a_local_match_offers_join_until_full() {
    for doubles in [false, true] {
        let mut m = select(None, doubles, false);
        for n in 7..10 {
            check(&mut m, pad(n), true, &format!("doubles {doubles}, pad {n}"));
        }
        check(&mut m, pad(10), false, "full");
    }
}
