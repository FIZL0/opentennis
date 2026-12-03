//! B831: each prompt over the lobby (Team up, Kick, Leave the lobby?, Download?, Keep the mods?) moves its own cursor;
//! the lobby's focus under it stays where it was and is the same after the prompt closes.

use std::path::PathBuf;

use super::super::{Dev, Menu, Press, Screen};
use super::{Act, Item, OK, sample};
use crate::net::TEAM_GAUNTLET;

fn host_lobby() -> (Menu, usize) {
    let mut m = Menu { screen: Screen::Lobby, seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
    sample(&mut m);
    m.net.hosting = true;
    // focus on a guest's card (its □ is Kick, B880)
    m.sel = m.items().iter().position(|&it| it == Item::Seat(1)).unwrap();
    let focus = m.sel;
    (m, focus)
}

const DOWN: Press = Press { down: true, ..OK_NONE };
const OK_NONE: Press = Press { ok: false, ..OK };
const BACK: Press = Press { back: true, ..OK_NONE };

/// Down on the prompt, a hover on its other row, then closed: its cursor moved, the lobby's didn't.
fn moved_then_closed(m: &mut Menu, focus: usize, what: &str, up: fn(&Menu) -> bool, close: Press) {
    assert!(up(m), "{what}: up");
    let row = m.net.ask_row;
    m.step(Dev::Keys, DOWN);
    assert_ne!(m.net.ask_row, row, "{what}: ↓ moves the prompt's row");
    assert_eq!(m.sel, focus, "{what}: ↓ leaves the lobby's focus");
    let other = if m.net.ask_row == 0 { 1 } else { 0 };
    m.point(Dev::Keys, Act::Row(other, OK), false);
    assert_eq!((m.net.ask_row, m.sel), (other, focus), "{what}: a hover on a row is the prompt's");
    m.step(Dev::Keys, close);
    assert!(!up(m), "{what}: closed");
    assert_eq!((m.screen, m.sel), (Screen::Lobby, focus), "{what}: the lobby's focus as it was");
}

#[test]
fn lobby_prompts_keep_the_lobby_focus() {
    // Kick (□ on the guest's card), Cancel
    let (mut m, focus) = host_lobby();
    m.step(Dev::Keys, Press { page: true, ..OK_NONE });
    moved_then_closed(&mut m, focus, "Kick", |m| m.net.kick.is_some(), BACK);

    // Leave the lobby?, Cancel
    let (mut m, focus) = host_lobby();
    assert!(m.ask_leave(&mut Vec::new()));
    moved_then_closed(&mut m, focus, "Leave", |m| m.net.leave.is_some(), BACK);

    // Team up (the mode pill on a team-up lobby), ○
    let (mut m, focus) = host_lobby();
    m.net.room.as_mut().unwrap().team = TEAM_GAUNTLET;
    m.mode_next(2, &mut Vec::new());
    moved_then_closed(&mut m, focus, "Team up", |m| m.net.team.ask, BACK);

    // Download? (a mod this machine doesn't have), answered
    let (mut m, focus) = host_lobby();
    (m.net.ask, m.net.ask_row) = (Some(7), 0);
    moved_then_closed(&mut m, focus, "Download", |m| m.net.ask.is_some(), OK);

    // Keep the mods you downloaded?, ○ (not this time)
    let (mut m, focus) = host_lobby();
    (m.net.keep, m.net.ask_row) = (vec![(PathBuf::from("/nonexistent/hst-b831"), "Wonderland".into())], 0);
    moved_then_closed(&mut m, focus, "Keep", |m| !m.net.keep.is_empty(), BACK);
}
