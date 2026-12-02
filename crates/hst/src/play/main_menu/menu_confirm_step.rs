//! The confirm screen's presses: venue pickers and rows.
use super::*;

impl Menu {
    /// The confirm screen with a court or umpire picker open.
    pub(super) fn venue_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        use Effect::*;
        // the pickers: the court and umpire strips' ←→ (Random first, stop at the ends); ✕ keeps, ○ puts back
        let d = k.right as i32 - k.left as i32;
        if self.sel == 1 {
            // B450: the court picker's rows
            court_picker::step(self, k, out);
        } else if self.sel == 4 {
            let order = strip_order(self);
            let at = strip_at(self);
            let to = (at as i32 + d).clamp(0, order.len() as i32 - 1) as usize;
            if to != at {
                self.umpire = order[to] as u8;
                out.push(Sound(0));
            }
            if k.card && self.sel == 4 && self.umpire as usize != UMPIRES {
                // the lob key (△): Preview Voice
                let (program, key) = CALLS[self.calls % CALLS.len()];
                self.calls += 1;
                out.push(Hear(self.umpire, program, key));
            }
        } else if d != 0 {
            // B212: Sets and Games stop at the ends like the umpire cards (the original's ◀ ▶ go there)
            let was = (self.umpire, self.sets, self.games);
            let step = |v: usize, n: usize| (v as i32 + d).clamp(0, n as i32 - 1) as usize;
            match self.sel {
                2 => self.sets = step(self.sets, SETS.len()),
                3 => self.games = GAMES[step(GAMES.iter().position(|&n| n >= self.games).unwrap_or(1), GAMES.len())],
                _ => self.umpire = step(self.umpire as usize, UMPIRES + 1) as u8,
            }
            if was != (self.umpire, self.sets, self.games) {
                out.push(Sound(0));
            }
        }
        if k.ok {
            self.picking = None;
            out.push(Sound(2));
            // B191: the umpire pick is the next confirm screen's (and the next run's) starting choice
            if self.sel != 1 && self.settings.umpire != self.umpire && self.umpire as usize <= UMPIRES {
                self.settings.umpire = self.umpire;
                out.push(SaveSettings);
            }
        } else if k.back {
            let v = self.picking.take().unwrap_or_default();
            match self.sel {
                1 => self.court = v,
                2 => self.sets = v,
                3 => self.games = v as i32,
                _ => self.umpire = v as u8,
            }
            out.push(Sound(1));
        }
        if self.picking.is_none() {
            // opened from the lobby's settings row: back there
            self.venue_picked(out);
        }
    }

    /// The confirm screen's rows: venue, settings, Start.
    pub(super) fn confirm_rows_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) {
        use Effect::*;
        // B371: Start / N is the name picker's (its own seat, ready or not)
        let own = (0..self.players()).find(|&q| self.seats[q] == Some(dev));
        if self.rules_step(k, out) || self.match_step(k, out) {
            return;
        }
        if let Some(q) = own && self.name_step(q, dev, k, out) {
            return;
        }
        // F33: 1P's □ on another player's plate removes them
        if self.remove_step(dev, k, out) {
            return;
        }
        // B828a: 1P's ✕ on an open slot's plate adds a computer player there
        if self.confirm_add_com(dev, k, out) {
            return;
        }
        // F31: 1P picks up a player card and carries it to another slot
        if self.card_carry_step(dev, k, out) {
            return;
        }
        // B449: the arrows go about the screen as its parts lie; ✕ on Start starts once every card is ready
        let k = Press { ok: k.ok && !k.name, ..k };
        let all = (0..self.players()).all(|q| self.players[q].ready);
        // B828a: the computer slots not picked yet fill at Start
        let start = k.ok && self.sel == 0 && (all || self.online() || self.coms_fill_at_start());
        if k.ok && self.sel == 0 && !start {
            out.push(Sound(1));
            return;
        }
        let to = self.confirm_step(k);
        if to != self.sel {
            self.sel = to;
            out.push(Sound(0));
        }
        // B212: the court, Sets, Games and the umpire open their picker on ✕ (the value it puts back on ○)
        if k.ok && self.sel == MARKS_ROW {
            self.no_marks = !self.no_marks;
            out.push(Sound(0));
            if self.online() {
                out.push(Effect::Online(online::Fx::Net(crate::net::Cmd::NoMarks(self.no_marks))));
            }
        } else if k.ok && (1..MARKS_ROW).contains(&self.sel) {
            self.picking = Some([0, self.court, self.sets, self.games as usize, self.umpire as usize][self.sel]);
            out.push(Sound(2));
        }
        if start {
            // ponytail: std's per-call hasher keys as the dice (not the match's RNG, which this never touches)
            self.roll = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 0u8);
        }
        if start && self.online() {
            self.online_host(out);
        } else if start {
            self.fill_coms();
            out.extend([Sound(2), Launch]);
            self.screen = Screen::Playing;
            self.rematch = true;
        } else if k.page && self.confirm_swap() {
            // B449: 1P's □ swaps Singles ↔ Doubles here too; new computer partners are picked on the select
            self.swap_mode(true);
            self.preset_coms();
            self.sel = 0;
            out.push(Sound(0));
            if !(0..self.players()).all(|q| self.players[q].ready) {
                self.screen = Screen::Chars;
            }
        } else if k.page && !self.online() {
            // doubles with more than two people here can't be singles
            out.push(Sound(1));
        } else if k.card && self.can_handicap(dev) {
            self.step_handicap(k.kind_prev);
            out.push(Sound(0));
        } else if (k.back || k.ok && self.sel >= CONFIRM_ROWS) && self.online() {
            self.go(Screen::Lobby, out);
        } else if k.ok && self.sel >= CONFIRM_ROWS && !(self.seats[self.sel - CONFIRM_ROWS] == Some(dev) || self.bot(self.sel - CONFIRM_ROWS)) {
            // another person's card is theirs to pick again
            out.push(Sound(1));
        } else if k.back || k.ok && self.sel >= CONFIRM_ROWS {
            // ✕ on a plate: that card picked again; ○: off the strip, with every card ready the last computer
            // player's picked again (B355), else this device's own
            let n = self.players();
            let again = if k.ok { Some(self.sel - CONFIRM_ROWS) } else if all { (0..n).rev().find(|&q| self.bot(q)).or(own).or(Some(0)) } else { None };
            if let Some(q) = again {
                self.unready(q);
            }
            if self.foot == Some(dev) {
                self.foot = None;
            }
            (self.screen, self.sel) = (Screen::Chars, 0);
            out.push(Sound(1));
        }
    }
}
