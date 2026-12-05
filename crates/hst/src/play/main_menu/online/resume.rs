//! B932: a saved online match resumed in the lobby. The seats open on the save's players; this machine's own seats
//! (its saved one, or one its pad takes back with ✕) start on the seat's saved pick, character, costume and hand, so
//! its cards show them and its next picks keep them unless the player changes them.

use super::super::{Effect, GRID, Menu};
use super::Fx;
use crate::net::{Cmd, Room};

impl Menu {
    /// This machine's seats `mine` in room `r`: each one new to it while resuming gets the seat's pick, once.
    pub(super) fn take_saved_picks(&mut self, r: &Room, mine: &[usize]) {
        if !r.resuming() {
            self.net.saved_seats.clear();
            return;
        }
        // a seat left and taken again gets the saved pick again
        self.net.saved_seats.retain(|i| mine.contains(i));
        for &i in mine {
            let Some(s) = r.seats.get(i).cloned().flatten().filter(|_| !self.net.saved_seats.contains(&i)) else { continue };
            self.net.saved_seats.push(i);
            let p = s.pick;
            let pl = &mut self.players[i];
            (pl.cursor, pl.costume, pl.swap, pl.random, pl.modded) = (GRID.iter().position(|g| g.0 == p.char).unwrap_or(0), p.costume, p.swap, false, false);
            if let Some(m) = p.r#mod.and_then(|w| self.mods.iter().position(|m| m.id == w.id)) {
                (pl.modded, pl.pick) = (true, m);
            }
        }
    }
}

impl Menu {
    /// Open seat `i` while resuming, the host's player(s) holding no seat in the room (the save's seats came in
    /// without them): ✕ there takes it back ("Press to join"), on the seat the room gives it (`Room::rejoin_seat`: the
    /// first kept for a saved player not back, else the first open).
    pub(super) fn can_rejoin(&self, i: usize) -> bool {
        let Some(r) = self.net.room.as_ref().filter(|r| r.resuming()) else { return false };
        self.net.hosting && r.rejoin_seat() == Some(i) && !r.seats.iter().flatten().any(|s| s.peer == self.net.me) && self.seats.iter().any(Option::is_some)
    }

    /// ✕ on open seat `i` (`can_rejoin`): this machine's player back in the save's seat kept open (`Room::repick`),
    /// on that seat's saved pick.
    pub(super) fn rejoin(&mut self, i: usize, out: &mut Vec<Effect>) -> bool {
        if !self.can_rejoin(i) {
            return false;
        }
        out.extend([Effect::Sound(2), Effect::Online(Fx::Net(Cmd::Picks(self.picks())))]);
        true
    }
}
