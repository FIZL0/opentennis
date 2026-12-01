//! F22: Challenge and Gauntlet pick on the normal character select (the roster, B368) instead of their own flat
//! Character / Costume rows. 1P's column picks; in a doubles Challenge 2P is your computer partner, picked by 1P after
//! its own pick (as the original's Challenge does); the opponents' columns are the match's, locked and ready. The strip
//! under the columns shows the match's conditions instead of the local match settings. A character the match doesn't
//! allow (not owned yet, past the match's grade limit; a mod in Challenge or Gauntlet) is greyed and can't be readied.
//!
//! `HST_MENU=challenge-roster` / `challenge-roster-doubles` / `gauntlet-roster` (for `--shot`s).

use bevy::prelude::*;

use super::frame::{self, CAPTION, Geo, PANEL, RULE};
use super::{Dev, Draw, Effect, GRID, Menu, Player, Press, Screen, Text, WHITE, Who};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Contest {
    Challenge,
    Gauntlet,
}

/// The local setup a pick replaces (the Rematch tile reads it), kept to put back when the pick is left.
#[derive(Clone, Debug)]
pub(super) struct Was {
    doubles: bool,
    seats: [Option<Dev>; 4],
    bots: [bool; 4],
    players: [Player; 4],
    rematch: bool,
}

impl Menu {
    /// Opens the roster for the highlighted Challenge match: 1P on your last pick, the partner (doubles) on theirs,
    /// the opponents locked on the match's characters.
    pub(super) fn contest_challenge(&mut self, out: &mut Vec<Effect>) {
        let c = &self.challenge;
        let Some(t) = c.table.get(c.at).cloned() else { return };
        let (you, partner) = (c.you, c.partner);
        self.contest_seat(t.doubles);
        self.contest_put(0, you, false);
        let mut q = 1;
        if t.doubles {
            self.contest_put(1, partner, false);
            q = 2;
        }
        for o in &t.opponents {
            if q < 4 {
                self.contest_put(q, (o.character() as usize, o.costume.map_or(0, usize::from)), true);
                q += 1;
            }
        }
        self.contest = Some(Contest::Challenge);
        self.go(Screen::Chars, out);
        out.push(Effect::Sound(2));
    }

    /// Opens the roster for a Gauntlet run: singles, 1P picks (Random allowed), the opponent a Random card (drawn at
    /// each rung).
    pub(super) fn contest_gauntlet(&mut self, out: &mut Vec<Effect>) {
        self.contest_seat(false);
        match self.gauntlet.you {
            Some(c) => self.contest_put(0, (c, 0), false),
            None => self.players[0] = Player { random: true, ..default() },
        }
        self.players[1] = Player { random: true, ready: true, ..default() };
        self.contest = Some(Contest::Gauntlet);
        self.go(Screen::Chars, out);
        out.push(Effect::Sound(2));
    }

    fn contest_seat(&mut self, doubles: bool) {
        self.contest_was = Some(Was { doubles: self.doubles, seats: self.seats, bots: self.bots, players: self.players, rematch: self.rematch });
        self.doubles = doubles;
        self.players = [Player::default(); 4];
        self.seats = [Some(self.p1.unwrap_or(Dev::Keys)), None, None, None];
        self.bots = [false, true, true, true];
        self.scroll = default();
    }

    fn contest_put(&mut self, p: usize, (ch, costume): (usize, usize), ready: bool) {
        let cursor = GRID.iter().position(|g| g.0 == ch).unwrap_or(0);
        self.players[p] = Player { cursor, costume, ready, tab: self.players[p].tab, ..default() };
    }

    /// The seats the match fixes (the opponents): no one moves or unreadies them.
    pub(super) fn contest_locked(&self, p: usize) -> bool {
        match self.contest {
            Some(Contest::Challenge) => p >= if self.doubles { 2 } else { 1 },
            Some(Contest::Gauntlet) => p >= 1,
            None => false,
        }
    }

    /// Whether tile `cell` (a character, `None` the Random card) is closed to seat `p` in this pick: greyed on the
    /// roster and refused on ✕.
    pub(super) fn contest_barred(&self, p: usize, cell: Option<Who>) -> bool {
        match self.contest {
            _ if self.contest_locked(p) => false,
            Some(Contest::Challenge) => !matches!(cell, Some(Who::Disc(ch)) if self.challenge.allowed(ch)),
            Some(Contest::Gauntlet) => matches!(cell, Some(Who::Mod(_))),
            None => false,
        }
    }

    /// A press on the roster while it is a Challenge / Gauntlet pick; true when it is handled here.
    pub(super) fn contest_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(kind) = self.contest else { return false };
        // nobody joins, no Singles / Doubles swap, no strip to move down to
        if !self.seats.contains(&Some(dev)) || k.page || (k.down && self.players[0].ready) {
            return true;
        }
        let Some(p) = self.driven(dev) else { return true };
        if k.back && p == 0 && !self.players[0].ready {
            self.contest_leave(out);
            return true;
        }
        if k.back && p > 0 && !self.contest_locked(p) && !self.players[p].ready {
            // the partner's ○: back to your own pick
            self.players[0].ready = false;
            out.push(Effect::Sound(1));
            return true;
        }
        let pl = self.players[p];
        let cell = if pl.random { None } else { Some(self.who(p)) };
        if kind == Contest::Challenge && !pl.ready && !pl.random && (k.prev || k.next) {
            // L1 / R1 step through the costumes this save owns only
            if let Some(Who::Disc(ch)) = cell {
                let owned = self.challenge.owned_costumes(ch);
                if let Some(at) = owned.iter().position(|&c| c == pl.costume).or(Some(0)).filter(|_| owned.len() > 1) {
                    let n = owned.len();
                    let to = if k.next { (at + 1) % n } else { (at + n - 1) % n };
                    self.players[p].costume = owned[to];
                    out.push(Effect::Sound(0));
                }
            }
            return true;
        }
        if k.ok && !pl.ready && self.contest_barred(p, cell) {
            out.push(Effect::Sound(1));
            return true;
        }
        if k.ok && !pl.ready && kind == Contest::Challenge && let Some(Who::Disc(ch)) = cell
            && !self.challenge.owned_costumes(ch).contains(&pl.costume)
        {
            // a costume not won yet: the first owned one instead
            if let Some(&c) = self.challenge.owned_costumes(ch).first() {
                self.players[p].costume = c;
            }
        }
        false
    }

    /// Every card ready: the match starts with the picks.
    pub(super) fn contest_done(&mut self, out: &mut Vec<Effect>) -> bool {
        let Some(kind) = self.contest else { return false };
        if !(0..self.players()).all(|q| self.players[q].ready) {
            return true;
        }
        self.contest_was = None;
        let pick = |p: usize| (self.players[p].char(), self.players[p].costume);
        match kind {
            Contest::Challenge => {
                self.challenge.you = pick(0);
                if self.doubles {
                    self.challenge.partner = pick(1);
                }
                self.contest = None;
                self.challenge_start_picked(out);
            }
            Contest::Gauntlet => {
                self.gauntlet.you = (!self.players[0].random).then(|| pick(0).0);
                self.contest = None;
                self.gauntlet_begin_picked(out);
            }
        }
        true
    }

    fn contest_leave(&mut self, out: &mut Vec<Effect>) {
        if let Some(w) = self.contest_was.take() {
            (self.doubles, self.seats, self.bots, self.players, self.rematch) = (w.doubles, w.seats, w.bots, w.players, w.rematch);
        }
        match self.contest.take() {
            Some(Contest::Challenge) => {
                self.screen = Screen::Challenge;
                self.challenge_back_to_list();
            }
            Some(Contest::Gauntlet) => {
                self.screen = Screen::Gauntlet;
                self.sel = 0;
            }
            None => {}
        }
        out.push(Effect::Sound(1));
    }

    /// The top bar's title on the roster.
    pub(super) fn contest_title(&self) -> Option<String> {
        match self.contest? {
            Contest::Challenge => Some(self.challenge.title()),
            Contest::Gauntlet => Some("Gauntlet - pick your player".into()),
        }
    }

    /// A computer card's header in this pick: who it is to you ("Opponent", "Partner") and what sets it.
    pub(super) fn contest_owner(&self, p: usize) -> Option<(&'static str, &'static str)> {
        let kind = self.contest?;
        Some(match (kind, self.contest_locked(p)) {
            (Contest::Gauntlet, _) => ("Opponent", "Drawn at each rung"),
            (_, true) => ("Opponent", "Set by the match"),
            (_, false) => ("Partner", "Computer partner"),
        })
    }

    /// The strip's cells: the match's conditions.
    pub(super) fn contest_cells(&self, text: &Text) -> Vec<(&'static str, String)> {
        match self.contest {
            Some(Contest::Challenge) => self.challenge.strip_rows(self, text),
            Some(Contest::Gauntlet) => self.gauntlet_strip_rows(),
            None => vec![],
        }
    }
}

/// The conditions strip in the foot's panels (`g.panels`): the cells shared out over the panels, each as wide as its
/// words need, a value too long for its cell wrapped onto two smaller lines (never cut).
pub(super) fn strip(d: &mut Draw, g: &Geo, cells: &[(&'static str, String)]) {
    let panels = &g.panels;
    if panels.is_empty() || cells.is_empty() {
        return;
    }
    let (ls, vs) = (g.y(11.0), g.y(20.0));
    let per = cells.len().div_ceil(panels.len());
    for (j, &panel) in panels.iter().enumerate() {
        frame::ringed(d, panel, g.x(12.0), g.x(2.0), RULE, Some(PANEL));
        let row: Vec<_> = cells.iter().skip(j * per).take(per).collect();
        if row.is_empty() {
            continue;
        }
        let [px, py, pw, ph] = panel;
        let pad = g.x(14.0);
        // each cell's share: its words' width (at least a quarter of an even share), the rest even
        let need: Vec<f32> = row.iter().map(|(l, v)| d.width(v, vs).max(d.width(l, ls)) + 2.0 * pad).collect();
        let even = pw / row.len() as f32;
        let floor: Vec<f32> = need.iter().map(|n| n.min(even).max(even * 0.5)).collect();
        let spare = (pw - floor.iter().sum::<f32>()).max(0.0);
        let want: Vec<f32> = need.iter().zip(&floor).map(|(n, f)| (n - f).max(0.0)).collect();
        let total = want.iter().sum::<f32>().max(1.0);
        let mut x = px;
        for (k, ((label, value), f)) in row.iter().zip(&floor).enumerate() {
            let w = f + spare * want[k] / total;
            if k > 0 {
                d.q(super::Tex::Solid, [0.0; 4], [x - g.x(1.0), py + g.y(6.0), g.x(2.0), ph - g.y(12.0)], RULE, 128.0);
            }
            let room = w - 2.0 * pad;
            let fits = d.width(value, vs) <= room;
            let (size, lines) = if fits { (vs, 1) } else { (g.y(13.0), 2) };
            let used = ls + g.y(2.0) + size * (1.0 + 1.35 * (lines - 1) as f32);
            let top = py + (ph - used) / 2.0;
            super::left(d, label, x + pad, top, ls, room, CAPTION);
            let vy = top + ls + g.y(2.0);
            if fits {
                d.text(value, x + pad, vy, vs, WHITE);
            } else {
                super::home::para(d, value, x + pad, vy, room, size, lines, WHITE);
            }
            x += w;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gauntlet_pick_keeps_random_and_bars_mods() {
        let mut m = Menu::default();
        m.gauntlet.you = None;
        m.contest_gauntlet(&mut Vec::new());
        assert_eq!(m.screen, Screen::Chars);
        assert!(m.players[0].random && !m.players[0].ready);
        assert!(m.players[1].ready && m.contest_locked(1));
        assert!(m.contest_barred(0, Some(Who::Mod(0))));
        assert!(!m.contest_barred(0, None));
        assert!(!m.contest_barred(0, Some(Who::Disc(GRID[0].0))));
        assert_eq!(m.contest_owner(1), Some(("Opponent", "Drawn at each rung")));
        // ○ on your own pick: back to the Gauntlet's setup
        let mut out = Vec::new();
        assert!(m.contest_step(Dev::Keys, Press { back: true, ..default() }, &mut out));
        assert_eq!((m.screen, m.contest), (Screen::Gauntlet, None));
        // the local setup it replaced is back (the Rematch tile reads it)
        assert_eq!((m.players[1].ready, m.bots, m.seats), (Menu::default().players[1].ready, Menu::default().bots, Menu::default().seats));
    }

    #[test]
    fn no_contest_changes_nothing() {
        let m = Menu::default();
        assert!(!m.contest_barred(0, None));
        assert_eq!(m.contest_owner(1), None);
        assert_eq!(m.contest_title(), None);
    }
}
