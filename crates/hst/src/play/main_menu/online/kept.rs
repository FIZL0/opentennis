//! B908: the lobby kept across menus. B929: ○ out of a lobby goes home with it (hosted or joined), no prompt, its
//! connection still open, this machine's players not ready meanwhile. The lobby's events go
//! on updating it while the player is on other menus; any Online entry (Match, the list menu's Online) opens that same
//! lobby again on the select, with no search. It ends when the Online toggle is switched off (asking first with others
//! in it), when it closes (the host left, taken out), or when online is quit (the network let go). B915b: a match never starts for it from other menus: a countdown
//! is stopped from here, and a start that comes anyway leaves the lobby.

use super::super::home::Row;
use super::super::{Dev, Effect, Menu, Player, Screen};
use super::{Fx, Go};
use crate::net::{Cmd, Event};

/// What the lobby's select had of this machine, set aside while the menus use theirs.
#[derive(Clone, Debug)]
pub struct Kept {
    go: Go,
    seats: [Option<Dev>; 4],
    p1: Option<Dev>,
    players: [Player; 4],
    bots: [bool; 4],
    scroll: [usize; 4],
    /// B915a: the list menu's Online page row that opened it (or reopened it), if one did.
    hosts: Option<usize>,
    /// B935: a Tournament lobby's page (its Who's playing?), set aside so the offline Tournament has its own.
    tour: Option<Box<super::super::tour::Tour>>,
}

impl Menu {
    /// The lobby could be kept open from here: in it, before its match. B935: a Tournament lobby before its draw and a
    /// team-up lobby with no run up are kept too; a cup or a run under way, or a lobby opened to online from a
    /// Gauntlet or Challenge page (its own way back), aren't.
    pub(in crate::play::main_menu) fn keepable(&self) -> bool {
        self.net.go.is_some()
            && !self.net.started
            && !self.net.pick_next
            && !(self.tour.online && self.tour.cup.is_some())
            && self.net.team.open == 0
            && !self.net.team.on
            && self.net.room.as_ref().is_some_and(|r| r.cup.is_empty() && r.run.is_empty())
    }

    /// A lobby is kept open while the player is on other menus.
    pub(in crate::play::main_menu) fn lobby_kept(&self) -> bool {
        self.net.away.is_some()
    }

    /// B929: ○ out of the lobby or its select: a lobby that can be kept is kept, with no prompt; else leaving asks
    /// first with others here (`ask_leave`). True: handled (kept, or the prompt up); false: leave now.
    pub(in crate::play::main_menu) fn back_out(&mut self, out: &mut Vec<Effect>) -> bool {
        if self.keepable() {
            self.keep_lobby(out);
            return true;
        }
        self.ask_leave(out)
    }

    /// B929: the kept lobby has another person in it (switching Online off then asks before leaving).
    pub(in crate::play::main_menu) fn kept_with_others(&self) -> bool {
        self.lobby_kept() && self.others_here()
    }

    /// Home on the tile that opened the lobby, the lobby and the network left open (B929: ○ out of it, `back_out`).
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
        // B916: a guest tells the host it stepped away, so the host's Start waits for it; B919: the host marks itself
        // away too, so its guests all readying don't start the match without it
        out.push(Effect::Online(Fx::Net(Cmd::SteppedAway(true))));
        let hosts = self.net.hosts;
        // B935: a Tournament lobby's page goes with it
        let tour = self.tour.online.then(|| Box::new(std::mem::take(&mut self.tour)));
        self.net.away = Some(Box::new(Kept { go, seats: self.seats, p1: self.p1, players: self.players, bots: self.bots, scroll: self.scroll, hosts, tour }));
        (self.net.status, self.net.grab, self.net.edit) = (String::new(), None, None);
        let tile = self.kept_home();
        self.club.came = None;
        self.net.hosts = None;
        (self.screen, self.sel) = (Screen::Main, self.main_at(tile));
        out.push(Effect::Sound(1));
    }

    /// The main menu's tile a kept lobby goes home on: the Clubhouse tile that opened the lobby, else Online if the list
    /// menu's Online page did, else Match.
    pub(super) fn kept_home(&self) -> Row {
        self.club.came.unwrap_or(if self.net.hosts.is_some() { Row::Online } else { Row::Local })
    }

    /// An Online entry with a lobby kept: that lobby again, on the select (true: opened).
    pub(in crate::play::main_menu) fn reopen_kept(&mut self, out: &mut Vec<Effect>) -> bool {
        if !self.lobby_kept() {
            return false;
        }
        // B915a: whoever opens it again is 1P there (the Online entry's players, `online_prep`)
        let now = self.p1;
        self.kept_back();
        out.push(Effect::Online(Fx::Net(Cmd::SteppedAway(false))));
        if let Some(dev) = now {
            self.take_p1(dev);
        }
        self.net.status = "Back in your lobby.".into();
        if self.cup_page() {
            // B935: a Tournament lobby opens again on its Who's playing?, as from its tile
            self.go(Screen::Tournament, out);
        } else {
            // the select opens the lobby again as when it was first opened: Back on it asks (B393)
            self.net.first = true;
            self.go(Screen::Chars, out);
        }
        out.push(Effect::Sound(2));
        true
    }

    /// B915a: `dev` takes 1P's seat (the first seat with none) and its player; whatever device sat there moves to
    /// `dev`'s old seat, if it had one.
    pub(super) fn take_p1(&mut self, dev: Dev) {
        let old = self.p1.replace(dev);
        if old == Some(dev) {
            return;
        }
        let at = old.and_then(|o| self.seats.iter().position(|&s| s == Some(o))).unwrap_or(0);
        if let Some(j) = self.seats.iter().position(|&s| s == Some(dev)) {
            self.seats[j] = self.seats[at];
        }
        self.seats[at] = Some(dev);
    }

    /// The kept lobby's select as it was.
    pub(super) fn kept_back(&mut self) {
        let Some(k) = self.net.away.take() else { return };
        (self.seats, self.p1, self.players, self.bots, self.scroll, self.net.hosts) = (k.seats, k.p1, k.players, k.bots, k.scroll, k.hosts);
        self.net.go = Some(k.go);
        if let Some(t) = k.tour {
            self.tour = *t;
        }
        if let Some(r) = &self.net.room {
            self.doubles = r.doubles;
        }
        self.sel = 0;
        self.align();
    }

    /// B915b: the kept lobby's events the menu answers itself while away, so a start never pulls this machine into a
    /// match from another menu: a countdown, or the host's wait before one (downloads, mod choices), is stopped from
    /// here; a start that comes anyway (the stop too late) leaves the lobby, the menu where it is. `true`: the event is
    /// answered (no launch, nothing more for `heard`).
    pub(super) fn away_answer(&mut self, e: &Event, mut send: impl FnMut(Cmd)) -> bool {
        if !self.lobby_kept() {
            return false;
        }
        match e {
            Event::Room(r) if r.count > 0 || r.held || r.wait > 0 => {
                send(Cmd::Cancel);
                false
            }
            Event::Start(..) => {
                self.kept_drop();
                send(Cmd::Leave);
                true
            }
            _ => false,
        }
    }

    /// The kept lobby is over (closed, left, the network let go): forgotten, the menu where it is.
    pub(in crate::play::main_menu) fn kept_drop(&mut self) {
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

impl Menu {
    /// B916: the host's Start with a guest stepped away from the lobby (on other menus, or playing a local match):
    /// refused, the status saying who it waits for (true: refused).
    pub(in crate::play::main_menu) fn start_waits_for_stepped_away(&mut self, out: &mut Vec<Effect>) -> bool {
        // B919: the host's own mark (its lobby kept open) is gone by the time it can press Start again
        let Some(r) = self.net.room.as_ref().filter(|r| guests_away(r).next().is_some()) else { return false };
        self.net.status = format!("{} stepped away from the lobby: Start once they're back.", stepped_away_names(r));
        out.push(Effect::Sound(1));
        true
    }
}

/// B919: the guests stepped away from the lobby (not the host, away from its own lobby kept open).
fn guests_away(r: &crate::net::Room) -> impl Iterator<Item = &String> {
    r.stepped_away.iter().filter(|p| *p != "host")
}

/// B916: who stepped away from the lobby, by name ("Sam", "Sam and Alex", "Sam, Alex and Kim").
fn stepped_away_names(r: &crate::net::Room) -> String {
    let names: Vec<String> = guests_away(r).map(|p| r.names.get(p).cloned().unwrap_or_else(|| "A player".into())).collect();
    match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// B916: the host told when a guest steps away from the lobby or comes back to it (`old`: the room before `new`).
pub(super) fn stepped_away_note(old: Option<&crate::net::Room>, new: &crate::net::Room) -> Option<String> {
    let name = |p: &String| new.names.get(p).cloned().unwrap_or_else(|| "A player".into());
    let before: std::collections::BTreeSet<&String> = old.map(|r| guests_away(r).collect()).unwrap_or_default();
    let now: std::collections::BTreeSet<&String> = guests_away(new).collect();
    if let Some(p) = now.difference(&before).next() {
        return Some(format!("{} stepped away from the lobby.", name(p)));
    }
    let back = before.difference(&now).find(|p| new.names.contains_key(**p))?;
    Some(format!("{} is back in the lobby.", name(back)))
}

/// B922: a guest told when the host steps away from its own lobby kept open (so a Ready starts nothing until it's
/// back), or comes back to it (`old`: the room before `new`).
pub(super) fn host_away_note(old: Option<&crate::net::Room>, new: &crate::net::Room) -> Option<String> {
    let away = |r: &crate::net::Room| r.stepped_away.contains("host");
    let was = old.is_some_and(away);
    if was == away(new) {
        return None;
    }
    let name = new.names.get("host").cloned().unwrap_or_else(|| "The host".into());
    Some(if was { format!("{name} is back in the lobby.") } else { format!("{name} stepped away from the lobby: the match starts once they're back.") })
}

/// B914: the network of a lobby kept open, held aside through a local match and given back with the menu. A mode
/// switch takes the menu's resources with it, so without this the match's way back had no network and the kept lobby
/// was dropped (`poll`).
#[derive(Clone, Default)]
pub struct HeldNet(std::sync::Arc<std::sync::Mutex<Option<crate::net::Net>>>);

impl HeldNet {
    /// As a local match starts: the network taken out of the menu's world if a lobby is kept (else it goes with the
    /// menu, as before).
    pub(in crate::play::main_menu) fn hold(menu: &Menu, commands: &mut bevy::prelude::Commands) -> HeldNet {
        let held = HeldNet::default();
        if menu.lobby_kept() {
            let slot = held.0.clone();
            commands.queue(move |w: &mut bevy::prelude::World| *slot.lock().unwrap() = w.remove_resource::<crate::net::Net>());
        }
        held
    }

    /// Back on the menu: the network held, put back.
    pub(in crate::play::main_menu) fn put_back(&self, app: &mut bevy::prelude::App) {
        if let Some(n) = self.0.lock().unwrap().take() {
            app.insert_resource(n);
        }
    }
}

/// B914: a local match's way back to the menu (`build`), with the network of a lobby kept open held through the match.
pub(in crate::play::main_menu) fn local_back(menu: &Menu, commands: &mut bevy::prelude::Commands, build: impl FnOnce(&mut bevy::prelude::App) + Send + Sync + 'static) -> crate::mode::Mode {
    let held = HeldNet::hold(menu, commands);
    crate::mode::Mode::new(move |app| {
        held.put_back(app);
        build(app);
    })
}

#[cfg(test)]
pub(super) mod net_tests;

#[cfg(test)]
mod always_tests;

#[cfg(test)]
mod cup_team_tests;
