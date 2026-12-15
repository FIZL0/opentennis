//! F143: a Challenge team-up's online loss asks the host Next time (Make it easier / Keep it as set) as a match played
//! alone does, before the end-of-match menu's Try Again or Back to Lobby; a guest's save is left alone, so it isn't
//! asked.

use super::super::{Dev, Effect, Menu, Press, Screen};
use super::Page;
use super::tests::menu;
use crate::play::challenge::State;
use crate::play::match_stats::next::Next;

/// A team-up's match 3 (markers off; the host's own progress, so played as doubles) open and lost once; `guest`: on a
/// guest.
fn lost(guest: bool) -> Menu {
    let mut out = Vec::new();
    let mut m = menu();
    m.challenge_open(&mut out);
    m.challenge.progress.as_mut().unwrap().states[3] = State::Seen;
    m.challenge.at = 3;
    m.challenge_start(&mut out);
    assert!(m.challenge.playing);
    (m.challenge.team, m.challenge.guest, m.challenge.own, m.challenge.playing) = (true, guest, true, false);
    m.challenge_record(Some((1, vec![[1, 4]])), &mut out);
    assert_eq!((m.screen, m.challenge.page), (Screen::Challenge, Page::Result));
    m
}

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

/// The host is asked, the hand on Keep it as set; ✕ on Make it easier answers (no team match lined up), then Play
/// again lines the same match up for the team at the help level chosen.
#[test]
fn challenge_team_host_asked_next_time() {
    let mut m = lost(false);
    assert!(m.challenge.done.as_ref().unwrap().ask);
    assert_eq!(m.sel, 1);
    m.step(Dev::Keys, press(|p| p.left = true));
    let out = m.step(Dev::Keys, press(|p| p.ok = true));
    assert!(out.contains(&Effect::ChallengeSave));
    assert!(m.challenge.setup.is_none(), "the answer doesn't start the match");
    assert!(!m.challenge.prog().unwrap().kept(3) && !m.challenge.done.as_ref().unwrap().ask);
    assert_eq!((m.challenge.page, m.sel), (Page::Result, 0));
    m.step(Dev::Keys, press(|p| p.ok = true));
    let s = m.challenge.setup.as_ref().expect("Play again: the team's match");
    assert_eq!((s.entry.id, s.markers_off), (3, false), "made easier: its rules lifted");

    // Keep it as set: the team's next try at full strength
    let mut m = lost(false);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert!(m.challenge.prog().unwrap().kept(3));
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert!(m.challenge.setup.as_ref().unwrap().markers_off);
}

/// The end-of-match menu's Try Again waits for the answer, then lines the match up for the team; Back to Lobby the
/// same, then the lobby; Back on the question does the held pick, the choice left as it was.
#[test]
fn challenge_team_host_next_time_holds_the_pick() {
    let mut m = lost(false);
    m.challenge.after_ask = Some(Next::TryAgain);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert!(m.challenge.prog().unwrap().kept(3));
    assert_eq!(m.challenge.setup.as_ref().map(|s| (s.entry.id, s.markers_off)), Some((3, true)));

    let mut m = lost(false);
    m.challenge.after_ask = Some(Next::Lobby);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!((m.screen, m.challenge.team), (Screen::Lobby, false));
    assert!(m.challenge.prog().unwrap().kept(3));

    let mut m = lost(false);
    m.challenge.after_ask = Some(Next::Lobby);
    m.step(Dev::Keys, press(|p| p.back = true));
    assert_eq!(m.screen, Screen::Lobby);
    assert!(!m.challenge.prog().unwrap().kept(3));
}

/// A guest's loss leaves its save alone: no question, its page goes back to the lobby.
#[test]
fn challenge_team_guest_not_asked_next_time() {
    let mut m = lost(true);
    assert!(!m.challenge.done.as_ref().unwrap().ask);
    m.step(Dev::Keys, press(|p| p.ok = true));
    assert_eq!(m.screen, Screen::Lobby);
}
