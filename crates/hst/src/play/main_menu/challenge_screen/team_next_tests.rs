//! B849: a Challenge team-up's online match ends on the host's Next Match (a win) or Try Again (a loss) and Back to
//! Lobby, a guest's Back to Lobby: the picks done once the result is counted.

use super::super::{Effect, Menu, Screen};
use super::Page;
use super::tests::menu;
use crate::play::challenge::State;
use crate::play::match_stats::next::{Next, team_challenge_pills};

/// A team-up's match `id` (the host's own progress, so singles matches are played as doubles) started and ended:
/// side `winner` won; `guest`: on a guest.
fn played(guest: bool, id: usize, winner: usize, out: &mut Vec<Effect>) -> Menu {
    let mut m = menu();
    m.challenge_open(out);
    m.challenge.at = id;
    m.challenge_start(out);
    assert!(m.challenge.playing, "{id}");
    (m.challenge.team, m.challenge.guest, m.challenge.own, m.challenge.playing) = (true, guest, true, false);
    out.clear();
    m.challenge_record(Some((winner, vec![if winner == 0 { [4, 1] } else { [1, 4] }])), out);
    assert_eq!(m.challenge.page, Page::Result);
    m
}

/// The host's Next Match after a win lines the list's next match up for the team (not a match of its own), the win
/// counted; Try Again after a loss the same match; Back to Lobby the lobby, the run's pages closed.
#[test]
fn challenge_team_host_next_try_again_lobby() {
    assert_eq!(team_challenge_pills(true, true), [Next::NextMatch, Next::Lobby]);
    let mut out = Vec::new();
    let mut m = played(false, 0, 0, &mut out);
    m.challenge_after_menu(Some(Next::NextMatch), &mut out);
    assert_eq!((m.challenge.at, m.challenge.setup.as_ref().map(|s| s.entry.id), m.challenge.done.is_none()), (1, Some(1), true));
    assert_eq!(m.challenge.prog().unwrap().states[0], State::Cleared);
    assert!(out.contains(&Effect::ChallengeSave) && !out.contains(&Effect::Launch), "{out:?}");

    let mut m = played(false, 1, 1, &mut out);
    m.challenge_after_menu(Some(Next::TryAgain), &mut out);
    assert_eq!((m.challenge.at, m.challenge.setup.as_ref().map(|s| s.entry.id)), (1, Some(1)));
    assert!(out.contains(&Effect::ChallengeSave) && !out.contains(&Effect::Launch), "{out:?}");

    let mut m = played(false, 0, 1, &mut out);
    m.challenge_after_menu(Some(Next::Lobby), &mut out);
    assert_eq!((m.screen, m.challenge.team, m.challenge.done.is_none()), (Screen::Lobby, false, true));
}

/// A guest's Back to Lobby: the lobby, the run's pages kept (the host's to close).
#[test]
fn challenge_team_guest_back_to_lobby() {
    for won in [true, false] {
        assert_eq!(team_challenge_pills(false, won), [Next::Lobby]);
    }
    let mut out = Vec::new();
    let mut m = played(true, 0, 0, &mut out);
    m.challenge_after_menu(Some(Next::Lobby), &mut out);
    assert_eq!((m.screen, m.sel, m.challenge.team, m.challenge.done.is_none()), (Screen::Lobby, 0, true, true));
    assert!(!out.contains(&Effect::Launch));
}
