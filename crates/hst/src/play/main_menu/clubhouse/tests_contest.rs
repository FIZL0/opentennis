//! M201: Friends here chosen inside Challenge's and Daily's own setup.

use std::sync::Arc;

use bevy::prelude::Entity;
use hst_data::challenge::{Match, Opponent};

use super::*;
use crate::play::challenge::Progress;

fn ok() -> Press {
    Press { ok: true, ..Default::default() }
}

fn tab() -> Press {
    Press { page: true, ..Default::default() }
}

fn pad() -> Dev {
    Dev::Pad(Entity::from_raw_u32(7).unwrap())
}

/// The Clubhouse as F77 leaves it (Online off), player 1 on the keyboard, a one-match singles Challenge table.
fn home() -> Menu {
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), ..Default::default() };
    let foe = Opponent { ai_row: 2, formation: 0, costume: Some(1), handicap: None, weak_row: None };
    let t = vec![Match { id: 0, rank: 0, wins_needed: 1, needs: [None; 2], doubles: false, court: None, sets: 1, games: 4, grade: None, handicap: None, reward: None, fixed_camera: false, markers_off: false, opponents: vec![foe] }];
    m.challenge.progress = Some(Progress::new(&t));
    m.challenge.table = Arc::new(t);
    m
}

/// Challenge's match list: □ turns Friends here on (the legend says so, the match opens as doubles with player 2's
/// seat), □ again back to Just me (singles, player 2's seat let go).
#[test]
fn challenge_list_chooses_friends_here() {
    let mut m = home();
    m.sel = m.main_at(Row::Challenge);
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.party()), (Screen::Challenge, Party::Solo));
    assert!(m.challenge_legend().iter().any(|&(_, w)| w == FRIENDS_ON));
    m.step(Dev::Keys, tab());
    assert_eq!(m.party(), Party::Friends);
    assert!(m.co_op());
    assert!(m.challenge_legend().iter().any(|&(_, w)| w == FRIENDS_OFF));
    m.step(Dev::Keys, ok());
    assert_eq!(m.screen, Screen::Chars);
    assert!(m.doubles, "every match doubles");
    m.step(pad(), ok());
    assert_eq!(m.seats[1], Some(pad()), "player 2 joins on the select");
    // back to the list, Friends here off: singles, the seat let go
    m.step(Dev::Keys, Press { back: true, ..Default::default() });
    assert_eq!(m.screen, Screen::Challenge);
    m.step(Dev::Keys, tab());
    assert_eq!((m.party(), m.co_op_mate()), (Party::Solo, None));
    m.step(Dev::Keys, ok());
    assert!(!m.doubles);
}

/// No choice in a team-up lobby, nor while Online is on.
#[test]
fn friends_here_not_online() {
    let mut m = home();
    m.club.party = Party::Online;
    assert!(!m.friends_set(true));
    let mut m = home();
    m.challenge.team = true;
    assert_eq!(m.challenge_friends_word(), None);
    assert!(!m.friends_set(true));
}

/// Daily: player 2's ✕ on the Doubles daily (□) is Friends here; back on the Singles daily it's Just me.
#[test]
fn daily_partner_is_friends_here() {
    let mut m = home();
    m.sel = m.main_at(Row::Daily);
    m.step(Dev::Keys, ok());
    assert!(m.net.daily.open && !m.net.daily.duo);
    m.net.daily.fetch = None;
    m.step(Dev::Keys, tab());
    assert!(m.net.daily.duo);
    assert_eq!(m.party(), Party::Solo, "a computer partner: still Just me");
    m.step(pad(), ok());
    assert_eq!((m.party(), m.co_op_mate()), (Party::Friends, Some(pad())));
    // player 2's ○: a computer partner, still Friends here
    m.step(pad(), Press { back: true, ..Default::default() });
    assert_eq!((m.party(), m.co_op_mate()), (Party::Friends, None));
    m.step(pad(), ok());
    m.step(Dev::Keys, tab());
    assert_eq!((m.net.daily.duo, m.party(), m.co_op_mate()), (false, Party::Solo, None));
    // back on the Doubles daily with player 2 still seated there: Friends here again, them on the partner's seat
    m.step(Dev::Keys, tab());
    assert_eq!((m.party(), m.co_op_mate()), (Party::Friends, Some(pad())));
}
