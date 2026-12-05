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

/// B900: the mode menu (△ in the lobby, a tap on the mode pill, □ on the select) opens on the lobby's own mode, and
/// while it's up nothing changes the lobby's mode (its pill keeps its word) until a row is chosen; Cancel / ○ leave it
/// as it was.
#[test]
fn mode_menu_opens_on_the_mode_and_changes_nothing_until_chosen() {
    use super::Fx;
    use crate::net::{Cmd, TEAM_CHALLENGE};
    let nets = |fx: &[super::super::Effect]| fx.iter().filter(|e| matches!(e, super::super::Effect::Online(Fx::Net(_)))).count();
    let roomed = |team: u8, tour: bool| {
        let (mut m, focus) = host_lobby();
        let r = m.net.room.as_mut().unwrap();
        (r.team, r.tour) = (team, tour);
        (m, focus)
    };
    for (team, tour, word, row) in [(0, true, "Tournament", 3), (TEAM_GAUNTLET, false, "Gauntlet", 0), (TEAM_CHALLENGE, false, "Challenge", 1)] {
        // △ in the lobby, the mode pill tapped, □ on the select
        for how in 0..3 {
            let (mut m, focus) = roomed(team, tour);
            let fx = match how {
                0 => m.step(Dev::Keys, Press { card: true, ..OK_NONE }),
                1 => {
                    m.sel = m.items().iter().position(|&it| it == Item::Mode).unwrap();
                    m.step(Dev::Keys, OK)
                }
                _ => {
                    m.screen = Screen::Chars;
                    m.step(Dev::Keys, Press { page: true, ..OK_NONE })
                }
            };
            assert!(m.net.team.ask && nets(&fx) == 0, "{word} {how}: the menu, nothing sent: {fx:?}");
            assert_eq!(m.net.ask_row, row, "{word} {how}: on the lobby's mode");
            // moving about the menu (and every other button but ✕ / ○) sends nothing; the pill's word stays
            for k in [DOWN, Press { up: true, ..OK_NONE }, Press { left: true, ..OK_NONE }, Press { right: true, ..OK_NONE }, Press { card: true, ..OK_NONE }, Press { page: true, ..OK_NONE }, Press { name: true, ..OK_NONE }] {
                let fx = m.step(Dev::Keys, k);
                assert!(m.net.team.ask && nets(&fx) == 0, "{word} {how} {k:?}: {fx:?}");
                assert_eq!(m.mode_word(), Some(word));
            }
            // Cancel: as it was
            let fx = m.step(Dev::Keys, BACK);
            assert!(!m.net.team.ask && nets(&fx) == 0 && m.mode_word() == Some(word), "{word} {how}: Cancel");
            if how == 0 {
                assert_eq!(m.sel, focus);
            }
        }
    }
    // ✕ on the current mode's row changes nothing; another row is the change
    let (mut m, _) = roomed(TEAM_CHALLENGE, false);
    m.step(Dev::Keys, Press { card: true, ..OK_NONE });
    let fx = m.step(Dev::Keys, OK);
    assert!(nets(&fx) == 0 && m.mode_word() == Some("Challenge"), "✕ on Challenge: {fx:?}");
    m.step(Dev::Keys, Press { card: true, ..OK_NONE });
    let fx = m.step(Dev::Keys, Press { up: true, ..OK_NONE });
    assert_eq!(nets(&fx), 0);
    let fx = m.step(Dev::Keys, OK);
    assert!(fx.contains(&super::super::Effect::Online(Fx::Net(Cmd::TeamUp(TEAM_GAUNTLET)))), "{fx:?}");
}

/// B930: the Clubhouse's Tournament with Online on puts up one popup, the cup's Singles / Doubles; Doubles lands on the
/// lobby's cup (its Who's playing?) with no Team up menu up, even once the lobby opens and comes back on Tournament,
/// and none can open over the format popup. The Team up menu opens only on the host's Mode (△) in the lobby, and its
/// row back out of Tournament reads Match, not a format.
#[test]
fn clubhouse_tournament_puts_up_one_popup() {
    use super::super::home::Row;
    use crate::net::Room;
    let mut m = Menu::default();
    m.seats[0] = Some(Dev::Keys);
    let mut out = Vec::new();
    m.club_online(Row::Tournament, &mut out);
    let popups = |m: &Menu| (m.cup_format_page_up(), m.net.team.ask);
    assert_eq!(popups(&m), (true, false), "one popup: the cup's Singles / Doubles");
    // the lobby opens (on Tournament) while it's up: still the one popup; the mode menu can't open over it
    m.net.room = Some(Room { tour: true, seats: vec![None; 4], ..Default::default() });
    m.net.room.as_mut().unwrap().names.insert("host".into(), "Ann".into());
    m.net.me = "host".into();
    m.cup_page_follow();
    m.mode_next(2, &mut Vec::new());
    m.step(Dev::Keys, Press { card: true, ..OK_NONE });
    assert_eq!((popups(&m), m.screen), ((true, false), Screen::Tournament), "△ over the format popup: nothing more");
    // Doubles: the lobby's cup, no popup
    m.step(Dev::Keys, DOWN);
    m.step(Dev::Keys, OK);
    assert_eq!((popups(&m), m.screen, m.net.team.cup_doubles), ((false, false), Screen::Tournament, true), "Doubles: the lobby's cup");
    m.cup_page_follow();
    assert_eq!((popups(&m), m.screen), ((false, false), Screen::Tournament), "nothing comes up after it");

    // Mode (△) in the lobby: the Team up menu, on Tournament, Match under it
    let (mut m, _) = host_lobby();
    m.net.room.as_mut().unwrap().tour = true;
    m.step(Dev::Keys, Press { card: true, ..OK_NONE });
    assert!(m.net.team.ask && m.net.team.format.is_none(), "△: the Team up menu");
    assert_eq!(super::team::lobby_row(m.net.ask_row + 2), Some("Match"), "the row under Tournament's two is a plain match");
}

/// B936a: the lobby's Mode (△) is one popup: Tournament: Singles and Tournament: Doubles are rows of the Team up menu
/// itself, which opens on the lobby's current mode; Tournament: Doubles lands the lobby on a doubles cup with no second
/// (Singles / Doubles) popup up.
#[test]
fn mode_menu_picks_the_cup_format_in_one_popup() {
    use super::Fx;
    use super::super::Effect;
    use crate::net::Cmd;
    let card = Press { card: true, ..OK_NONE };
    let (mut m, focus) = host_lobby();
    m.net.room.as_mut().unwrap().team = TEAM_GAUNTLET;
    m.step(Dev::Keys, card);
    assert!(m.net.team.ask && m.net.team.format.is_none(), "△: the Team up menu");
    let row = (0..12).find(|&i| super::team::lobby_row(i) == Some("Tournament: Doubles"));
    assert!(row.is_some(), "the Team up menu has a Tournament: Doubles row");
    let mut fx = Vec::new();
    while m.net.ask_row != row.unwrap() {
        fx.extend(m.step(Dev::Keys, DOWN));
    }
    fx.extend(m.step(Dev::Keys, OK));
    assert_eq!((m.net.team.ask, m.net.team.format, m.net.team.format_page), (false, None, None), "no second popup up");
    assert!(m.net.team.cup_doubles && fx.contains(&Effect::Online(Fx::Net(Cmd::Tour(true)))), "a doubles cup: {fx:?}");
    assert_eq!((m.screen, m.sel), (Screen::Lobby, focus), "back on the lobby");
    // in the doubles cup now: Mode opens on Tournament: Doubles
    m.net.room.as_mut().unwrap().team = 0;
    m.net.room.as_mut().unwrap().tour = true;
    m.step(Dev::Keys, card);
    assert_eq!(super::team::lobby_row(m.net.ask_row), Some("Tournament: Doubles"), "on the cup's own format");
    // Tournament: Singles from there changes only the cup's format, still one popup
    let mut fx = m.step(Dev::Keys, Press { up: true, ..OK_NONE });
    fx.extend(m.step(Dev::Keys, OK));
    assert_eq!((m.net.team.ask, m.net.team.format, m.net.team.cup_doubles), (false, None, false), "Singles cup");
    assert!(!fx.iter().any(|e| matches!(e, Effect::Online(Fx::Net(_)))), "no mode change sent: {fx:?}");
}
