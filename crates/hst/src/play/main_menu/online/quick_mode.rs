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
    /// the quick match is still looking or opening its own (no lobby yet, nothing failed).
    pub(in crate::play::main_menu) fn quick_flips(&self, dev: Dev) -> bool {
        let v = &self.net;
        self.screen == Screen::Chars
            && v.go == Some(Go::Quick)
            && v.room.is_none()
            && v.pick_next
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
        // the search under way (or the lobby it's opening) dropped; the new one waited for
        drop_stale(&mut self.net);
        self.net.status.clear();
        self.net.quick = (self.net.quick.0.saturating_add(1), true);
        let room = Room { private: false, ..self.room() };
        out.extend([Effect::Sound(0), Effect::Online(Fx::Net(Cmd::Leave)), Effect::Online(Fx::Net(Cmd::Quick(room)))]);
    }
}

/// A lobby come in for a quick match that's still looking while a later search hasn't started: the search a switch
/// dropped found or opened it before it was dropped.
pub(super) fn stale(v: &View) -> bool {
    v.go == Some(Go::Quick) && v.room.is_none() && v.pick_next && v.quick.1 && v.quick.0 > 0
}

/// A quick match's search started (`s`, its status line): one fewer waited for.
pub(super) fn started(v: &mut View, s: String) {
    v.quick.0 = v.quick.0.saturating_sub(1);
    v.status = s;
}

/// That lobby dropped: whatever it said about this machine (hosting it, its codes) with it.
pub(super) fn drop_stale(v: &mut View) {
    (v.hosting, v.joinable) = (false, false);
    v.me.clear();
    v.code.clear();
    v.short.clear();
}

/// B918: this machine's lone Quickplay lobby closed to join another one found meanwhile: no longer hosting, back to
/// finding a lobby (the join's lobby comes as a guest's; a failed join is only a status line, and the lobby opens again).
pub(super) fn merging(v: &mut View) {
    drop_stale(v);
    (v.room, v.pick_next, v.prepared) = (None, true, false);
    v.status = "Found another player: joining their lobby...".into();
}

#[cfg(test)]
mod merge_tests;
