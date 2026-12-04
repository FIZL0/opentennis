//! B906: Online's Match (the Clubhouse's Match tile with Online on, the list menu's Quick play) asks Singles or
//! Doubles first, on the page offline Match shows, and searches for (or opens) a lobby in that mode. While the lobby is
//! still being found, the select's mode pill stays live: switching it drops that search and searches again for the
//! other mode.

use super::super::{Dev, Effect, Menu, Press, Screen};
use super::{Fx, Go, View};
use crate::net::{Cmd, Room};

impl Menu {
    /// The Singles / Doubles pick before a quick match (players already set, `online_prep`): Singles first.
    pub(in crate::play::main_menu) fn quick_pick_open(&mut self, out: &mut Vec<Effect>) {
        (self.net.go, self.net.fit, self.doubles) = (Some(Go::Quick), 0, false);
        self.go(Screen::Mode, out);
    }

    /// Whether the menu is on that pick.
    pub(in crate::play::main_menu) fn quick_picking(&self) -> bool {
        self.screen == Screen::Mode && self.net.go == Some(Go::Quick)
    }

    /// A press on the pick: ↑↓←→ Singles ↔ Doubles, ✕ looks for a lobby in it, ○ back where Online was opened.
    pub(in crate::play::main_menu) fn quick_pick_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        if k.up || k.down || k.left || k.right {
            self.doubles = !self.doubles;
            out.push(Effect::Sound(0));
        }
        if k.ok {
            (self.net.go, self.net.fit) = (Some(Go::Quick), 0);
            self.online_enter(out);
        } else if k.back {
            self.back_to_online(out);
        }
    }

    /// Whether `dev`'s □ (or a tap on the pill) switches the mode of the lobby being found: 1P on the select while
    /// the quick match is still looking (no lobby yet, none opened by this machine, nothing failed).
    pub(in crate::play::main_menu) fn quick_flips(&self, dev: Dev) -> bool {
        let v = &self.net;
        self.screen == Screen::Chars
            && v.go == Some(Go::Quick)
            && v.room.is_none()
            && v.pick_next
            && !v.hosting
            && !v.started
            && v.fail.is_none()
            && v.edit.is_none()
            && self.seats[0] == Some(dev)
    }

    /// The pill switched while finding: the other mode, the search dropped and started again for it.
    pub(in crate::play::main_menu) fn quick_flip(&mut self, out: &mut Vec<Effect>) {
        self.doubles = !self.doubles;
        // singles brings only 1P from this machine
        if !self.doubles {
            self.seats[1..].fill(None);
        }
        self.net.status.clear();
        let room = Room { private: false, ..self.room() };
        out.extend([Effect::Sound(0), Effect::Online(Fx::Net(Cmd::Leave)), Effect::Online(Fx::Net(Cmd::Quick(room)))]);
    }
}

/// A lobby come in (`r`) for a quick match that's still looking, in the other mode than the one it looks for now
/// (`doubles`): the search dropped by a switch found or opened it before it was dropped (a quick match joins only its
/// own mode's lobbies, and opens its own in it).
pub(super) fn stale(v: &View, doubles: bool, r: &Room) -> bool {
    v.go == Some(Go::Quick) && v.room.is_none() && v.pick_next && r.doubles != doubles
}

/// That lobby dropped: whatever it said about this machine (hosting it, its codes) with it.
pub(super) fn drop_stale(v: &mut View) {
    (v.hosting, v.joinable) = (false, false);
    v.me.clear();
    v.code.clear();
    v.short.clear();
}
