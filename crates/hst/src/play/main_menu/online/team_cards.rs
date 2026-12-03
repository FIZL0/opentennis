//! F69: a team-up lobby against the computer (Daily challenge, Gauntlet, Challenge from the Online menu) shows only
//! the 1P and 2P cards: 3P and 4P are the computer's in every match it plays, so nobody waits for a player there. The
//! two cards share the row the four had (the select's columns), the Start button's "N of M ready" counts only the
//! people's side, and the room takes at most two people (`Room::team_full`).
//!
//! A lobby opened to online from a Gauntlet or Challenge page (B838, B839) keeps its four cards: its 3P and 4P show
//! the match's computer players. So does a team-up room with a person already in 3P or 4P (seated before the host
//! went to team-up), so nobody's card disappears.

use super::super::Menu;
use crate::net::{Room, Seat};

/// `r`'s cards are only 1P's and 2P's: a team-up room whose 3P and 4P hold no person, and not the match's computer
/// players either (those a lobby opened to online shows).
pub(in super::super) fn people_only(r: &Room) -> bool {
    let at = |i: usize| r.seats.get(i).and_then(Option::as_ref);
    let human = |i: usize| at(i).is_some_and(Seat::human);
    let cpu = |i: usize| at(i).is_some_and(|s| !s.human());
    r.team != 0 && r.seats.len() == 4 && !(human(2) || human(3)) && !(super::open::held_mode(r.team) && cpu(2) && cpu(3))
}

/// Seat `i` of `r` counts in "N of M ready": every seat, but in a team-up room only the people's (a person's, or
/// 1P's and 2P's while open), never the computer's.
pub(in super::super) fn counted(r: &Room, i: usize) -> bool {
    if r.team == 0 {
        return true;
    }
    match r.seats.get(i) {
        Some(Some(s)) => s.human(),
        Some(None) => i < 2,
        None => false,
    }
}

/// The seats of `r` on show: 1P's and 2P's in a team-up room against the computer, else all.
pub(in super::super) fn shown(r: &Room) -> usize {
    if people_only(r) { 2 } else { r.seats.len() }
}

/// The open seats a team-up room's "+N COM" names: only those of the cards on show.
pub(in super::super) fn open_shown(r: &Room) -> usize {
    r.seats.iter().take(shown(r)).filter(|s| s.is_none()).count()
}

impl Menu {
    /// The select's cards: the format's players, but only 1P and 2P in a team-up lobby against the computer.
    pub(in super::super) fn lobby_cards(&self) -> usize {
        match self.net.room.as_ref() {
            Some(r) if self.online() && people_only(r) => 2,
            _ => self.players(),
        }
    }
}

/// `HST_MENU=lobby-daily` (`online::sample`'s lobby): teamed up for the Daily challenge, MAYA and Sunny Day in 1P and
/// 2P, ACE-42 gone (a team-up lobby takes two people).
pub(super) fn sample(m: &mut Menu) {
    let Some(r) = m.net.room.as_mut() else { return };
    r.team = crate::net::daily::TEAM_DAILY;
    let gone: Vec<String> = r.seats[2..].iter().flatten().map(|s| s.peer.clone()).collect();
    for p in gone {
        r.names.remove(&p);
        r.picking.remove(&p);
        r.live.remove(&p);
    }
    (r.seats[2], r.seats[3]) = (None, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::daily::TEAM_DAILY;
    use crate::net::{CPU, Pick, TEAM_GAUNTLET};

    fn seat(peer: &str, c: usize) -> Option<Seat> {
        Some(Seat { peer: peer.into(), pick: Pick::disc(c, 0) })
    }

    #[test]
    fn team_up_hides_3p_and_4p() {
        let mut r = Room { doubles: true, seats: vec![seat("host", 6), None, None, None], ..Default::default() };
        assert!(!people_only(&r), "versus doubles: four cards");
        r.team = TEAM_DAILY;
        assert!(people_only(&r));
        assert_eq!(open_shown(&r), 1);
        assert!(counted(&r, 1) && !counted(&r, 2) && !counted(&r, 3));
        // the match's computer players in 3P and 4P (opened to online): shown
        r.team = TEAM_GAUNTLET;
        (r.seats[2], r.seats[3]) = (seat(CPU, 3), seat(CPU, 4));
        assert!(!people_only(&r));
        assert!(!counted(&r, 2), "a computer player is never counted");
        // a person already in 3P keeps the card
        (r.seats[2], r.seats[3]) = (seat("g", 3), None);
        assert!(!people_only(&r));
        assert!(counted(&r, 2) && !counted(&r, 3));
    }

    /// A Daily challenge team-up lobby draws two cards and counts two people ("0 of 2 ready"), a versus doubles lobby
    /// still four, at any aspect ratio (each card a share of the row the four had).
    #[test]
    fn daily_lobby_draws_two_cards() {
        use super::super::super::{Dev, Grid, Screen, controls::Bindings, drawn, pointer};
        use super::super::{Go, View};
        let lobby = |team: u8| {
            let mut r = Room { doubles: true, team, seats: vec![seat("host", 3), seat("g", 5), None, None], ..Room::default() };
            r.names.extend([("host".to_string(), "Ann".to_string()), ("g".into(), "Bo".into())]);
            r.picking.extend(["host".to_string(), "g".to_string()]);
            let net = View { room: Some(r), hosting: true, me: "host".into(), go: Some(Go::Host), ..View::default() };
            Menu { screen: Screen::Lobby, doubles: true, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() }
        };
        let t = pointer::tests::text_with_mods(0);
        for (team, cards, line) in [(TEAM_DAILY, 2, "0 of 2 ready"), (0, 4, "0 of 4 ready")] {
            let mut m = lobby(team);
            let r = m.net.room.clone().unwrap();
            assert!(super::super::lobby::ready_line(&m, &r, None).starts_with(line), "{team}: {}", super::super::lobby::ready_line(&m, &r, None));
            let seats = m.items().iter().filter(|it| matches!(it, super::super::Item::Seat(_))).count();
            assert_eq!(seats, cards, "{team}: the lobby's seats");
            for a in [21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0] {
                m.grid = Grid::fit(a);
                let c = m.columns();
                assert_eq!(c.n, cards, "{team} at {a}");
                assert_eq!(m.lobby_geo().plates.len(), cards);
                // the cards fill the row between the margins
                let [l, _, r, _] = m.grid.view;
                let last = c.parts(cards - 1).card;
                let first = c.parts(0).card;
                // the two cards fill the row in any window (four, in a wide one)
                if cards == 2 || a > 1.0 {
                    assert!(first[0] - l < 0.1 * (r - l) && r - (last[0] + last[2]) < 0.1 * (r - l), "{team} at {a}: {first:?} {last:?}");
                }
                drawn(&m, &t, &Bindings::default(), &[], 0, 0.0);
            }
        }
        // nobody in 2P: "+1 COM" names only its open card, not the hidden 3P and 4P
        let mut m = lobby(TEAM_DAILY);
        let r = m.net.room.as_mut().unwrap();
        (r.seats[1], r.picking) = (None, Default::default());
        let r = m.net.room.clone().unwrap();
        assert_eq!(super::super::lobby::ready_line(&m, &r, None), "1 of 2 ready · +1 COM");
    }
}
