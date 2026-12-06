//! F85: your name on the Daily challenge's leaderboard. It is the online name (`online.txt`, the one Settings ›
//! Online & Mods and home's name chip edit, on the same keys). While it is still the default "Player", a finished run
//! waits off the board and the page asks for a name (once a visit); Start (Change name) types a new one any time.
//! A changed name puts the page's finished runs on their boards again under it: the board keeps one entry per id, so
//! the new post replaces the old one.

use super::super::names::{NameFrom, default_name};
use super::*;

impl Menu {
    /// Whether the shown run waits off the board for a name: over, not on it yet, the name still the default one (a
    /// Team up lobby's run goes up under the team's names, never waits).
    pub(super) fn daily_name_wanted(&self) -> bool {
        let d = &self.net.daily;
        d.kind() != Kind::Team && default_name(&self.daily_name()) && d.shown().is_some_and(|r| r.over && !r.posted)
    }

    /// The shown run's entry to put on the board now: over and not on it yet (or the name changed since), never under
    /// the default name (the online name not read yet counts as that).
    pub(super) fn daily_post(&self) -> Option<Entry> {
        let d = &self.net.daily;
        let kind = d.kind();
        if kind != Kind::Team && (self.net.cfg.is_none() || default_name(&self.daily_name())) {
            return None;
        }
        d.shown().filter(|r| r.over && (!r.posted || d.renamed.contains(&kind))).map(|r| d.entry_of(r, kind, &self.daily_name()))
    }

    /// Every frame, the page up: the online name read when it isn't yet; a run held off the board for the name goes up
    /// once there is one, or (the name still the default one) the name's keys open, once a visit.
    pub(super) fn daily_name_frame(&mut self, out: &mut Vec<Effect>) {
        let d = &self.net.daily;
        if !d.open || d.team || self.screen != Screen::Online {
            return;
        }
        if self.net.cfg.is_none() {
            return out.push(Effect::Online(super::super::online::Fx::Cfg));
        }
        if d.held && !default_name(&self.daily_name()) {
            self.net.daily.held = false;
            return self.daily_refresh();
        }
        if d.asked || !self.daily_name_wanted() {
            return;
        }
        self.net.daily.asked = true;
        self.daily_name_open(out);
    }

    /// The name's keys over the page (Start, Change name; or the ask before a run goes on the board).
    pub(super) fn daily_name_open(&mut self, out: &mut Vec<Effect>) {
        let was = self.daily_name();
        self.name_keys_open(Some(NameFrom::Daily(was)), out);
    }

    /// Out of the name's keys, back on the page: a changed name (it was `was`) goes on the page's finished runs'
    /// boards again (the shown one's read back), a run that waited for a name with them. The page is never a Team up
    /// lobby's here (Change name is off there).
    pub(in super::super) fn daily_name_back(&mut self, was: &str) {
        self.screen = Screen::Online;
        self.sel = self.net.daily.first_row();
        let name = self.daily_name();
        if name == was || default_name(&name) {
            return;
        }
        let d = &mut self.net.daily;
        d.renamed = vec![Kind::Singles, Kind::Doubles];
        // the page's other finished run (Singles or Doubles) under the new name too (else when it's next shown)
        let other = if d.kind() == Kind::Doubles { Kind::Singles } else { Kind::Doubles };
        let post = d.run_of(other).filter(|r| r.over).map(|r| d.entry_of(r, other, &name));
        if post.is_none() || fetch(d.board_of(other), &d.saved.day, other == Kind::Doubles, d.stock(other), post) {
            d.renamed.retain(|&k| k != other);
        }
        self.daily_refresh();
    }
}
