//! M203 (concept K17): the Find a lobby tile's live count of open lobbies. While Online is on and the Clubhouse is up,
//! a lobby search runs now and again in the background (the network starts for it, as any online page's does); its
//! answers set the count and stay off the online pages' list and messages. Turned off, the count goes.

use super::super::online::Fx;
use super::{Effect, Menu, Party, Screen, on};
use crate::net::{Cmd, Event, Listing};

/// How often the count is looked for again, and how long an unanswered search counts as still going.
const AGAIN: f32 = 30.0;
const STALE: f32 = 60.0;

/// The count and its search.
#[derive(Debug, Default, Clone)]
pub(in crate::play::main_menu) struct Count {
    /// How many lobbies could be joined, as the searches found (none before the first answer).
    open: Option<usize>,
    /// A search going: how many of its answers are still to come (`net::FINDS` each).
    left: u8,
    /// When the last search was asked (seconds on the menu's clock).
    asked: Option<f32>,
    /// B910: the last search answered, its slow DHT board list may still come (one more `Found`, only with a lobby).
    late: bool,
}

/// Lobby `l` could be joined from here: this build's, a seat free.
fn joinable(l: &Listing) -> bool {
    l.same_build() && l.open() > 0
}

impl Menu {
    /// Each frame (`now`, seconds): a new search when one is due.
    pub(in crate::play::main_menu) fn lobby_count_due(&mut self, now: f32, out: &mut Vec<Effect>) {
        if !on() || self.club.party != Party::Online {
            self.club.count = Count::default();
            return;
        }
        let idle = self.screen == Screen::Main && self.net.room.is_none() && !self.net.hosting && self.net.finding == 0;
        let c = &mut self.club.count;
        // one cut short (a page's own search, a lobby opened) never answers its last
        if c.left > 0 && c.asked.is_some_and(|t| now - t >= STALE) {
            c.left = 0;
        }
        if c.left == 0 && idle && c.asked.is_none_or(|t| now - t >= AGAIN) {
            (c.left, c.asked, c.late) = (crate::net::FINDS, Some(now), false);
            out.push(Effect::Online(Fx::Net(Cmd::Find)));
        }
    }

    /// The network's event `e` while the count's search is going: whether it was the count's (and so is not the online
    /// pages' business). Off the Clubhouse the search is let go: a page's own search answers from then on.
    pub(in crate::play::main_menu) fn lobby_count_heard(&mut self, e: &Event) -> bool {
        let c = &mut self.club.count;
        if c.left == 0 && !c.late {
            return false;
        }
        if self.screen != Screen::Main {
            (c.left, c.late) = (0, false);
            return false;
        }
        match e {
            // B910: the board's list after the answer: lobbies only it found join the count
            Event::Found(list) if c.left == 0 => {
                c.late = false;
                let n = list.iter().filter(|l| joinable(l)).count();
                c.open = Some(n.max(c.open.unwrap_or(0)));
                true
            }
            // each answer is every lobby found so far: the count only grows till the last, which is the count
            Event::Found(list) => {
                c.left -= 1;
                c.late = c.left == 0;
                let n = list.iter().filter(|l| joinable(l)).count();
                c.open = Some(if c.left == 0 { n } else { n.max(c.open.unwrap_or(0)) });
                true
            }
            Event::Failed(_) => {
                (c.left, c.late) = (0, false);
                true
            }
            Event::Status(_) => true,
            _ => false,
        }
    }

    /// The tile's line: the count once there is one, "looking" till the first search answers; `None` while Online
    /// is off (the tile's own line). B1076: a few words, so each fits on one line beside the tile's icon
    /// (`tests_find_kept::lobby_count_lines_fit_beside_the_icon`).
    pub(super) fn lobby_count_line(&self) -> Option<String> {
        let c = &self.club.count;
        match c.open {
            _ if self.club.party != Party::Online => None,
            Some(0) => Some("None open right now".into()),
            Some(n) => Some(format!("{n} open now")),
            None if c.left > 0 => Some("Looking for lobbies...".into()),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::main_menu::Grid;

    fn lobby(open: bool) -> Listing {
        Listing { id: "L".into(), name: "L".into(), taken: if open { 1 } else { 2 }, seats: 2, build: crate::handshake::build().into(), ..Default::default() }
    }

    fn finds(out: &[Effect]) -> usize {
        out.iter().filter(|e| matches!(e, Effect::Online(Fx::Net(Cmd::Find)))).count()
    }

    /// Online on, on the Clubhouse: a search at once, again after a while, none while one is going; its answers
    /// count the lobbies that can be joined and stay off the online pages; Online off drops the count.
    #[test]
    fn the_count_searches_counts_and_goes_with_online() {
        if !on() {
            return;
        }
        let mut m = Menu { screen: Screen::Main, grid: Grid::fit(16.0 / 9.0), ..Default::default() };
        let mut out = Vec::new();
        m.lobby_count_due(0.0, &mut out);
        assert_eq!(finds(&out), 0, "Online off: no search");
        m.club.party = Party::Online;
        m.lobby_count_due(1.0, &mut out);
        assert_eq!(finds(&out), 1);
        assert_eq!(m.lobby_count_line().as_deref(), Some("Looking for lobbies..."));
        m.lobby_count_due(2.0, &mut out);
        assert_eq!(finds(&out), 1, "one at a time");
        for k in 0..crate::net::FINDS {
            let list = if k == 0 { vec![lobby(true)] } else { vec![lobby(true), lobby(true), lobby(false)] };
            assert!(m.lobby_count_heard(&Event::Found(list)));
        }
        assert!(m.net.list.is_empty(), "the online pages' list isn't touched");
        assert_eq!(m.lobby_count_line().as_deref(), Some("2 open now"), "a full lobby isn't counted");
        // B910: the slow board's list after the answer adds the lobbies only it found
        assert!(m.lobby_count_heard(&Event::Found(vec![lobby(true), lobby(true), lobby(true)])));
        assert_eq!(m.lobby_count_line().as_deref(), Some("3 open now"));
        assert!(m.net.list.is_empty());
        m.lobby_count_due(20.0, &mut out);
        assert_eq!(finds(&out), 1, "not again yet");
        m.lobby_count_due(31.5, &mut out);
        assert_eq!(finds(&out), 2, "again after a while");
        assert!(m.lobby_count_heard(&Event::Failed("no".into())));
        assert_eq!(m.lobby_count_line().as_deref(), Some("3 open now"), "a failed search keeps the last count");
        assert!(!m.lobby_count_heard(&Event::Found(vec![])), "none going: not the count's");
        m.club.party = Party::Solo;
        m.lobby_count_due(40.0, &mut out);
        assert_eq!(m.lobby_count_line(), None);
    }

    /// Off the Clubhouse the search is let go: its answers are the page's.
    #[test]
    fn a_page_takes_over_the_search() {
        if !on() {
            return;
        }
        let mut m = Menu { screen: Screen::Main, grid: Grid::fit(16.0 / 9.0), ..Default::default() };
        m.club.party = Party::Online;
        m.lobby_count_due(0.0, &mut Vec::new());
        m.screen = Screen::Lobbies;
        assert!(!m.lobby_count_heard(&Event::Found(vec![lobby(true)])));
        assert_eq!(m.club.count.left, 0);
    }
}
