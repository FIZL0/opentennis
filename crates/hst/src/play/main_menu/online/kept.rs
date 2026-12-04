//! B908: the lobby kept across menus. Back on a lobby asks first (`ask_leave`); its Keep open goes home with the lobby
//! (hosted or joined) and its connection still open, this machine's players not ready meanwhile. The lobby's events go
//! on updating it while the player is on other menus; any Online entry (Match, the list menu's Online) opens that same
//! lobby again on the select, with no search. It ends on the prompt's Leave, when it closes (the host left, taken
//! out), or when online is quit (the network let go).

use super::super::home::Row;
use super::super::{Dev, Effect, Menu, Player, Screen};
use super::{Fx, Go};
use crate::net::Cmd;

/// What the lobby's select had of this machine, set aside while the menus use theirs.
#[derive(Clone, Debug)]
pub struct Kept {
    go: Go,
    seats: [Option<Dev>; 4],
    p1: Option<Dev>,
    players: [Player; 4],
    bots: [bool; 4],
    scroll: [usize; 4],
}

impl Menu {
    /// The lobby could be kept open from here: in it, before its match, and a plain one (not a cup's, a team-up's or
    /// one opened to online from a page, which have their own ways back).
    pub(in crate::play::main_menu) fn keepable(&self) -> bool {
        self.net.go.is_some()
            && !self.net.started
            && !self.net.pick_next
            && !self.tour.online
            && self.net.team.open == 0
            && self.net.room.as_ref().is_some_and(|r| r.team == 0)
    }

    /// A lobby is kept open while the player is on other menus.
    pub(in crate::play::main_menu) fn lobby_kept(&self) -> bool {
        self.net.away.is_some()
    }

    /// The leave prompt's Keep open: home on the tile that opened the lobby, the lobby and the network left open.
    pub(super) fn keep_lobby(&mut self, out: &mut Vec<Effect>) {
        let Some(go) = self.net.go.take() else { return };
        for p in 0..4 {
            self.unready(p);
        }
        // not ready while away: the host can't count this machine in
        if self.net.prepared {
            self.net.prepared = false;
            out.push(Effect::Online(Fx::Net(Cmd::Prepared(false))));
        }
        self.net.away = Some(Box::new(Kept { go, seats: self.seats, p1: self.p1, players: self.players, bots: self.bots, scroll: self.scroll }));
        (self.net.status, self.net.grab, self.net.edit) = (String::new(), None, None);
        let tile = self.club.came.take().unwrap_or(if self.net.hosts.is_some() { Row::Online } else { Row::Local });
        self.net.hosts = None;
        (self.screen, self.sel) = (Screen::Main, self.main_at(tile));
        out.push(Effect::Sound(1));
    }

    /// An Online entry with a lobby kept: that lobby again, on the select (true: opened).
    pub(in crate::play::main_menu) fn reopen_kept(&mut self, out: &mut Vec<Effect>) -> bool {
        if !self.lobby_kept() {
            return false;
        }
        self.kept_back();
        // the select opens the lobby again as when it was first opened: Back on it asks (B393)
        self.net.first = true;
        self.net.status = "Back in your lobby.".into();
        self.go(Screen::Chars, out);
        out.push(Effect::Sound(2));
        true
    }

    /// The kept lobby's select as it was (a match started meanwhile launches from it too).
    pub(super) fn kept_back(&mut self) {
        let Some(k) = self.net.away.take() else { return };
        (self.seats, self.p1, self.players, self.bots, self.scroll) = (k.seats, k.p1, k.players, k.bots, k.scroll);
        self.net.go = Some(k.go);
        if let Some(r) = &self.net.room {
            self.doubles = r.doubles;
        }
        self.sel = 0;
        self.align();
    }

    /// The kept lobby is over (closed, left, the network let go): forgotten, the menu where it is.
    pub(super) fn kept_drop(&mut self) {
        if self.net.away.take().is_none() {
            return;
        }
        self.net.room = None;
        self.net.code.clear();
        self.net.short.clear();
        (self.net.hosting, self.net.prepared, self.net.pick_next, self.net.joinable, self.net.started) = (false, false, false, false, false);
        self.net.me.clear();
    }
}
