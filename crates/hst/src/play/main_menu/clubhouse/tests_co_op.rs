//! F54: Friends here co-op on Challenge, Gauntlet and Daily.

use std::sync::Arc;

use bevy::prelude::Entity;
use hst_data::challenge::{Match, Opponent};

use super::*;
use crate::play::challenge::Progress;

fn ok() -> Press {
    Press { ok: true, ..Default::default() }
}

fn pad() -> Dev {
    Dev::Pad(Entity::from_raw_u32(7).unwrap())
}

/// The Clubhouse with Friends here on the switch, player 1 on the keyboard.
fn friends() -> Menu {
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), ..Default::default() };
    m.club.party = Party::Friends;
    m
}

/// A one-match Challenge table: a singles match against Cody (row 2), open from the start.
fn singles_table(m: &mut Menu) {
    let foe = Opponent { ai_row: 2, formation: 0, costume: Some(1), handicap: None, weak_row: None };
    let t = vec![Match { id: 0, rank: 0, wins_needed: 1, needs: [None; 2], doubles: false, court: None, sets: 1, games: 4, grade: None, handicap: None, reward: None, fixed_camera: false, markers_off: false, opponents: vec![foe] }];
    m.challenge.progress = Some(Progress::new(&t));
    m.challenge.table = Arc::new(t);
}

/// A singles Challenge match with Friends here: the select seats a partner and the computer player twice; player 2's
/// ✕ on their pad takes the partner's card, ○ leaves it; readied, the match launches as doubles with player 2 on the
/// partner's seat, and Play again keeps them there.
#[test]
fn challenge_co_op_seats_player_2() {
    let mut m = friends();
    singles_table(&mut m);
    m.sel = m.main_at(Row::Challenge);
    m.step(Dev::Keys, ok());
    assert_eq!(m.screen, Screen::Challenge);
    m.step(Dev::Keys, ok());
    assert_eq!(m.screen, Screen::Chars);
    assert!(m.doubles && m.contest_locked(2) && m.contest_locked(3));
    assert_eq!((m.players[2].char(), m.players[3].char()), (2, 2), "the computer player twice");
    assert_eq!(m.seats[1], None, "nobody joined: the computer partners you");
    // player 2 joins, leaves, joins again
    m.step(pad(), ok());
    assert_eq!(m.seats[1], Some(pad()));
    m.step(pad(), Press { back: true, ..Default::default() });
    assert_eq!(m.seats[1], None);
    m.step(pad(), ok());
    assert_eq!(m.seats[1], Some(pad()));
    // player 2 picks (the Random card draws an allowed character), player 1 readies
    m.step(pad(), ok());
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.screen, m.doubles, m.seats[1]), (Screen::Playing, true, Some(pad())));
    let s = m.challenge.setup.clone().unwrap();
    assert!(s.doubles && s.cpus.len() == 2);
    // back on the result page: Try Again opens the roster (B865) with player 2 still on the partner's seat
    m.challenge_record(Some((1, vec![[1, 4]])), &mut Vec::new());
    m.sel = 0;
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.seats[1]), (Screen::Chars, Some(pad())));
    m.step(pad(), ok());
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!(m.seats[1], Some(pad()));
}

/// Just me: the same match is singles and another pad's ✕ seats nobody.
#[test]
fn challenge_solo_stays_singles() {
    let mut m = friends();
    m.club.party = Party::Solo;
    singles_table(&mut m);
    m.sel = m.main_at(Row::Challenge);
    m.step(Dev::Keys, ok());
    m.step(Dev::Keys, ok());
    assert!(!m.doubles);
    m.step(pad(), ok());
    assert_eq!(m.seats[1], None);
}

/// Gauntlet with Friends here opens on the doubles run (player 2 joins on its select, F37's seat).
#[test]
fn gauntlet_co_op_opens_doubles() {
    let mut m = friends();
    m.sel = m.main_at(Row::Gauntlet);
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.gauntlet.doubles), (Screen::Gauntlet, true));
    let mut m = friends();
    m.club.party = Party::Solo;
    m.sel = m.main_at(Row::Gauntlet);
    m.step(Dev::Keys, ok());
    assert!(!m.gauntlet.doubles);
}

/// Daily with Friends here: F58 the Doubles daily; player 2's ✕ on the page seats them as the partner, Play opens
/// the roster with them on the partner's card, and once both are ready the tier launches as doubles against its
/// computer pair with player 2 on the partner's seat, into the Doubles daily's run.
#[test]
fn daily_co_op_team_run() {
    let mut m = friends();
    m.sel = m.main_at(Row::Daily);
    m.step(Dev::Keys, ok());
    assert!(m.net.daily.open && m.net.daily.duo);
    // today's own run already over: the Doubles daily still starts
    m.net.daily.saved.run = Some(crate::play::main_menu::daily_challenge::Run { over: true, ..Default::default() });
    assert_eq!(m.sel, 0);
    m.step(pad(), ok());
    assert_eq!((m.co_op_mate(), m.net.daily.mate_dev), (Some(pad()), Some(pad())));
    (m.net.daily.you, m.net.daily.mate) = (Some((Who::Disc(3), 0)), Some((Who::Disc(4), 0)));
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.doubles, m.seats[1]), (Screen::Chars, true, Some(pad())));
    m.step(Dev::Keys, ok());
    let out = m.step(pad(), ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.screen, m.doubles, m.seats[1]), (Screen::Playing, true, Some(pad())));
    assert_eq!((m.players[0].char(), m.players[1].char()), (3, 4));
    let run = m.net.daily.saved.doubles.clone().unwrap();
    assert_eq!((run.you, run.partner), (3, Some(4)));
    assert!(m.net.daily.saved.team.is_none(), "not a Team up lobby's run");
    assert!(m.net.daily.saved.run.as_ref().is_some_and(|r| r.over && r.cleared == 0), "your own run untouched");
    // Just me: your own singles run
    let mut m = friends();
    m.club.party = Party::Solo;
    m.sel = m.main_at(Row::Daily);
    m.step(Dev::Keys, ok());
    assert!(!m.net.daily.duo);
}

