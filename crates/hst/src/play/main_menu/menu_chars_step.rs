//! The character select's presses.
use super::*;

impl Menu {
    /// The character select: a device's own card.
    pub(super) fn chars_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) {
        // F81: the local Mode menu up takes every press
        if self.mode_local_step(dev, k, out) {
            return;
        }
        // F33: 1P's □ on another player's card removes them
        if self.remove_step(dev, k, out) {
            return;
        }
        // F31b: 1P up on the player cards (before the computer player's cursor stands in: a swap moves cards)
        if self.select_cards_step(dev, k, out) {
            return;
        }
        // B799: a human picking for a computer player moves its cursor, not its card, until ✕
        self.with_com_cursor(dev, k.page, |m| m.chars_press(dev, k, out));
        // F31b: off the select (everyone ready, Back), nothing stays up on its cards
        if self.screen != Screen::Chars {
            (self.card_hover, self.carry) = (None, None);
        }
    }

    fn chars_press(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) {
        use Effect::*;
        if self.contest_step(dev, k, out) {
            return;
        }
        // who each seated device picks for before a join: one whose computer player the join takes moves on with
        // the last pick readied (e.g. Random), as after its own ✕
        let before: Vec<_> = self.seats.iter().flatten().map(|&d| (d, self.driven(d))).collect();
        // B361: a third device on a local singles roster makes it doubles (and takes the first opponent's seat)
        if k.ok && !self.seats.contains(&Some(dev)) && self.join_seat().is_none() && self.can_join() {
            self.swap_mode(true);
        }
        // B238: a device not seated takes the first seat held open for one
        if k.ok && !self.seats.contains(&Some(dev)) && let Some(p) = self.join_seat() {
            self.seats[p] = Some(dev);
            self.com_seat_taken(p);
            if p == 0 && self.local_roster() {
                // concept: whoever takes 1P's open seat drives the menus from here
                self.p1 = Some(dev);
            }
            self.unready(p);
            self.recall(p);
            for &(d, q) in &before {
                if self.driven(d) != q {
                    self.carry_pick(d, &before);
                }
            }
            out.push(Sound(1));
            return;
        }
        // concept: nobody seated (1P left, alone): any device's ○ leaves the screen; so does the keyboard's
        // Esc when it has no seat (the pads seated may be unplugged)
        if k.back && self.local_roster() && (self.humans() == 0 || dev == Dev::Keys && !self.seats.contains(&Some(dev))) {
            self.seats = [None; 4];
            self.sel = self.main_at(home::Row::Local);
            self.screen = Screen::Main;
            out.push(Sound(1));
            return;
        }
        if k.back && self.unseated_lead_back(dev, out) {
            return;
        }
        let Some(p) = self.driven(dev) else { return };
        self.focus = p;
        // F112: on a pad L3 is both the brain and the Mode menu: on a computer player's card picking its brain wins
        let k = if k.brain && k.mode && self.brain_open(p) { Press { mode: false, ..k } } else { k };
        // B375: a seated pad's Start is the name picker's, not ✕
        let k = Press { ok: k.ok && !k.name, ..k };
        // B371: Start the name picker for the device's own seat; while open it takes the presses
        // concept: ready too
        let np = (0..self.players()).find(|&q| self.seats[q] == Some(dev)).unwrap_or(p);
        if self.name_step(np, dev, k, out) {
            return;
        }
        // F81: 1P's L3 (keyboard: M) on a local Match roster: the Mode menu
        if self.mode_local_open(dev, k, out) {
            return;
        }
        // B392 / F81: online, the host's L3 opens the lobby's Mode menu (B906: a quick match still looking flips on □)
        if (k.mode || k.page && self.quick_flips(dev)) && self.online_swap(dev, out) {
            return;
        }
        // B522: a guest's moves its player to the other team
        if k.page && self.online_team_step(dev, out) {
            return;
        }
        // B375: 1P's device (only) swaps Singles ↔ Doubles with □ / Tab (or a tap on the mode pill)
        if k.page && self.can_swap(dev) {
            self.swap_mode(true);
            out.push(Sound(0));
            return;
        }
        // the other humans' □ / Tab: the other team (doubles)
        if k.page && let Some((p, q)) = self.team_switch(dev) {
            self.seats.swap(p, q);
            self.players.swap(p, q);
            self.scroll.swap(p, q);
            self.human_cpu.swap(p, q);
            out.push(Sound(0));
            return;
        }
        let costumes = self.costumes(self.who(p));
        let costume_to = |back: bool| self.next_free(p, self.who(p), (self.players[p].costume + if back { costumes - 1 } else { 1 }) % costumes, back);
        let (next_c, prev_c) = (costume_to(false), costume_to(true));
        if k.hand && !self.players[p].ready {
            self.players[p].swap = !self.players[p].swap;
            out.push(Sound(0));
        }
        // F71f: a computer player's brain: Stock CPU, then the Human-like CPU's levels
        if (k.brain || k.brain_back) && self.brain_open(p) {
            self.human_cpu[p] = if k.brain_back { super::brain::prev(self.human_cpu[p]) } else { super::brain::next(self.human_cpu[p]) };
            out.push(Sound(0));
        }
        // B369 / B375: △ a favorite (not Random's); B382: the moves and L2 / R2 on the grid
        if k.card && !self.players[p].ready && !self.players[p].random {
            self.toggle_favorite(p, out);
        }
        if !self.players[p].ready && self.grid_move(p, k) {
            self.follow(p);
            out.push(Sound(0));
        } else if k.down && self.players[p].ready && !self.online() && self.lead() == Some(dev) {
            // concept: 1P's ↓, once its pick is in, to the court and umpire strip
            (self.screen, self.sel) = (Screen::Confirm, 1);
            self.throw_serve_dice();
            out.push(Sound(0));
            return;
        }
        // B800: a computer player on Random: L1 / R1 pick its difficulty (a rank), or Random again
        if !self.players[p].ready && (k.prev || k.next) && self.com_on_random(p) {
            self.step_random_rank(p, k.prev);
            out.push(Sound(0));
        } else if !self.players[p].ready && (k.prev || k.next) && costumes > 1 {
            // a character with one costume (a mod's): L1 / R1 do nothing, silently, as its pill shows greyed
            // M1n / B66: past a costume that failed to load or that someone else is ready on
            if let Some(c) = if k.next { next_c } else { prev_c } {
                self.players[p].costume = c;
            }
            out.push(Sound(0));
        }
        // B66: landing on a taken costume moves on to the next free one
        self.skip_taken();
        if k.ok && !self.players[p].ready {
            if (self.players[p].random && !self.roll_random(p)) || self.blocked(p) {
                out.push(Sound(1));
            } else {
                self.players[p].ready = true;
                self.skip_taken();
                out.push(Sound(2));
                self.last = Some(self.cell(p));
                self.last_tab = self.players[p].tab;
                if self.online() && self.net.edit == Some(p) {
                    self.online_bot_ready(p, out);
                } else if self.online() && (0..self.players()).all(|q| self.seats[q].is_none() || self.players[q].ready) {
                    self.online_ready(out);
                } else {
                    self.chars_done(out);
                    self.carry_pick(dev, &before);
                    // B857: 1P's cursor on to the next player card
                    self.card_after_pick(p, dev);
                }
            }
        } else if k.back {
            if self.players[p].ready && p == 0 && self.online() && !self.net.first {
                // concept: 1P back on the lobby while another local player picks (its pick stays)
                self.screen = Screen::Lobby;
                out.push(Sound(1));
            } else if self.players[p].ready {
                self.unready(p);
                out.push(Sound(1));
            } else if self.online() && self.net.edit == Some(p) {
                // B216: the host leaves its computer player as it was in the lobby
                self.bot_to_lobby(p, out);
                out.push(Sound(1));
            } else if self.adds_for(p, dev) {
                // B828a: ○ while picking for the computer player it added takes that computer off again
                self.drop_added_com(p, out);
            } else if self.seats[p].is_none() {
                // player 1 driving a computer player (one added or an open seat's COM card): back to the last
                // one readied, never a pick for the computer (B355); B572: a computer's, else the driver's
                // own (not another human's, who may still be picking)
                let own = self.seats.iter().position(|&s| s == Some(dev));
                if let Some(q) = (0..self.players()).rev().find(|&q| self.bot(q) && self.players[q].ready).or(own) {
                    self.unready(q);
                }
                out.push(Sound(1));
            } else if self.seats[p] == Some(dev) && self.drop_seat(p) {
                // B238: a joined device's ○ takes it off its seat
                out.push(Sound(LEAVE_SOUND));
            } else if p == 0 && self.online() && self.net.first {
                if !self.back_out(out) {
                    self.chars_back(out);
                }
            } else if p == 0 && self.online() {
                // concept: online, 1P off its seat (held open for a pad's ✕) and back on the lobby it still
                // works; ○ there leaves
                self.seats[0] = Some(Dev::Open);
                self.screen = Screen::Lobby;
                out.push(Sound(LEAVE_SOUND));
            } else if p == 0 {
                // B331: the local roster is the first screen past the main menu
                self.seats[1..].fill(None);
                self.sel = self.main_at(home::Row::Local);
                self.screen = Screen::Main;
                out.push(Sound(1));
            }
        }
    }

    /// B929: online, 1P's own seat empty ('Press to join') with a computer seated: 1P's ○ still backs out, as from its
    /// own seat (the first time on the select out of the lobby, kept; else back on the lobby). True: taken.
    fn unseated_lead_back(&mut self, dev: Dev, out: &mut Vec<Effect>) -> bool {
        if !self.online() || self.lead() != Some(dev) || self.seats.contains(&Some(dev)) {
            return false;
        }
        if !self.net.first {
            self.screen = Screen::Lobby;
            out.push(Effect::Sound(1));
        } else if !self.back_out(out) {
            self.chars_back(out);
        }
        true
    }

    /// F31b: 1P's presses up on the select's player cards (`card_carry.rs`), and ↑ off its grid's top row onto them
    /// (`true`: taken). ✕ picks the card up, the arrows carry it over the other cards, ✕ drops it there: the two
    /// players trade slots with their picks, readiness and devices. ○ puts a carried card back, else goes back down
    /// to the grid, as ↓ does. The other players keep picking: only 1P's device is held up here.
    fn select_cards_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        use Effect::*;
        let n = self.players();
        let naming = (0..n).any(|q| self.naming(q));
        if !self.carries_cards() || naming || self.card_hover.is_some_and(|q| q >= n) || self.carry.is_some_and(|p| p >= n) {
            (self.card_hover, self.carry) = (None, None);
        }
        if self.lead() != Some(dev) {
            return false;
        }
        let ok = k.ok && !k.name;
        let Some(at) = self.card_hover else {
            if k.up && self.up_to_cards(dev) {
                self.card_hover = self.driven(dev);
                out.push(Sound(0));
                return true;
            }
            return false;
        };
        let to = super::online::pill_step(&self.card_rects(), at, k);
        match self.carry {
            // B828a: ✕ on an open card adds a computer player there and opens its pick
            None if ok && self.add_com_slot(at) => self.add_com_at(at, dev, out),
            None if ok && self.card_carriable(at) => {
                self.carry = Some(at);
                out.push(Sound(2));
            }
            None if ok => out.push(Sound(1)),
            // B857: 1P's pick in, nothing left to pick on its grid: ○ / ↓ off the cards do what they do there
            None if (k.back || k.down) && self.driven(dev).is_some_and(|q| self.players[q].ready) => {
                self.card_hover = None;
                return false;
            }
            None if k.back || k.down => {
                self.card_hover = None;
                out.push(Sound(if k.back { 1 } else { 0 }));
            }
            Some(from) if ok => {
                // on its own card it's put down; on one it can't trade with (1P's left without a device) it stays up
                if from != at && self.card_swaps(from, at) {
                    self.swap_players(from, at);
                    self.carry = None;
                    // 1P's slot has another device now: it drives the menus from its own grid, the old one picks on
                    if self.lead() != Some(dev) {
                        self.card_hover = None;
                    } else {
                        // B902: on to the next open card after the moved one's old slot, to add a computer there
                        self.card_hover = Some(self.open_card_after(from).unwrap_or(at));
                    }
                } else if from == at {
                    self.carry = None;
                }
                out.push(Sound(1));
            }
            Some(from) if k.back => {
                (self.carry, self.card_hover) = (None, Some(from));
                out.push(Sound(1));
            }
            _ if to != at => {
                self.card_hover = Some(to);
                out.push(Sound(0));
            }
            _ => {}
        }
        true
    }
}
