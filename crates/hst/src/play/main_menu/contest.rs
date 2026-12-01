//! Concept (menu-charm): Challenge and Gauntlet pick on the normal character select (the roster, B368) instead of
//! their own flat Character / Costume rows. 1P's column picks; in a doubles Challenge 2P is your computer partner,
//! picked by 1P after its own pick (as the original's Challenge does); the opponents' columns are the match's, locked
//! and ready. The strip under the columns shows the match's conditions instead of the local match settings.
//!
//! `HST_MENU=challenge-roster` / `challenge-roster-doubles` / `gauntlet-roster` (for `--shot`s).

use bevy::prelude::*;

use super::frame::{Cell, Thumb};
use super::{Dev, Effect, GRID, Menu, Player, Press, Screen, Text};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Contest {
    Challenge,
    Gauntlet,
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

    /// Opens the roster for a Gauntlet run: singles, 1P picks, the opponent a Random card (drawn each rung).
    pub(super) fn contest_gauntlet(&mut self, out: &mut Vec<Effect>) {
        let you = self.gauntlet.you.unwrap_or(GRID[0].0);
        self.contest_seat(false);
        self.contest_put(0, (you, 0), false);
        self.players[1] = Player { random: true, ready: true, ..default() };
        self.contest = Some(Contest::Gauntlet);
        self.go(Screen::Chars, out);
        out.push(Effect::Sound(2));
    }

    fn contest_seat(&mut self, doubles: bool) {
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
        if k.back && p > 0 && !self.contest_locked(p) {
            // the partner's ○: back to your own pick
            self.players[0].ready = false;
            out.push(Effect::Sound(1));
            return true;
        }
        if k.ok && !self.players[p].ready && kind == Contest::Challenge {
            let allowed = self.challenge.allowed(self.players[p].char());
            if !allowed || self.players[p].random {
                out.push(Effect::Sound(1));
                return true;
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
                self.gauntlet.you = Some(pick(0).0);
                self.contest = None;
                self.gauntlet_begin_picked(out);
            }
        }
        true
    }

    fn contest_leave(&mut self, out: &mut Vec<Effect>) {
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

    /// A locked card's line under its column ("Opponent - set by the match").
    pub(super) fn contest_line(&self, p: usize) -> Option<String> {
        let kind = self.contest?;
        Some(match (kind, self.contest_locked(p)) {
            (Contest::Gauntlet, _) => "Opponent - drawn at each rung".into(),
            (_, true) => "Opponent - set by the match".into(),
            (_, false) => "Your partner - computer".into(),
        })
    }

    /// The strip's cells: the match's conditions.
    pub(super) fn contest_cells(&self, text: &Text) -> Vec<Cell> {
        let rows: Vec<(&'static str, String)> = match self.contest {
            Some(Contest::Challenge) => self.challenge.strip_rows(self, text),
            Some(Contest::Gauntlet) => self.gauntlet_strip_rows(),
            None => vec![],
        };
        rows.into_iter().map(|(label, value)| Cell { label, value, arrows: false, sel: false, thumb: Thumb::None }).collect()
    }
}
