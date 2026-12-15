//! The pointer's acts played on the menu: `Menu::point` and the row choice behind it.

use super::*;

impl Menu {
    /// Row `i` chosen by the pointer on this screen; whether the cursor moved.
    fn choose(&mut self, i: usize) -> bool {
        self.cursor_swap(i) != Some(i)
    }

    /// The pointer's cursor on this screen put on row `i`: where it was.
    #[allow(clippy::let_and_return)]
    fn cursor_swap(&mut self, i: usize) -> Option<usize> {
        let was = match self.screen {
            _ if self.add.ask.is_some() => self.add.ask.replace(i),
            Screen::Main if self.stale.0.is_some() => self.stale.0.replace(i),
            Screen::Main if self.club.off_ask.is_some() => self.club.off_ask.replace(i),
            // F113: the Account code pop-up over the Profile pop-up
            Screen::Main if self.club.account.is_some() => self.account_code_choose(i),
            Screen::Main if self.club.profile.is_some() => self.club.profile.replace(i),
            Screen::Main | Screen::Press if self.update_ask.is_some() => self.update_ask.replace(i),
            Screen::Press if self.quit.is_some() => self.quit.replace(i),
            _ if self.switch.is_some() => self.switch.as_mut().map(|s| std::mem::replace(&mut s.1, i)),
            _ if self.reset_ask.is_some() => self.reset_ask.replace(i),
            // B498: an open dropdown's choices
            _ if self.listing.is_some() => self.listing.replace(i),
            // B40g2 (concept): the Offbeat Rules box's rules
            Screen::Confirm if self.rules.is_some() => super::super::offbeat::choose(self, i),
            // F28: the box over the Gauntlet Setup page
            Screen::Gauntlet if self.rules.is_some() => super::super::offbeat::choose(self, i),
            // B832a: the Quit the run? pop-up over the Ladder
            Screen::Gauntlet if self.gauntlet.quit.is_some() => self.gauntlet_quit_cursor().map(|q| std::mem::replace(q, i)),
            _ if self.mod_asking() || self.lobby_popup() => Some(std::mem::replace(&mut self.net.ask_row, i)),
            Screen::Mode if !self.online() => Some(std::mem::replace(&mut self.sel, i)),
            Screen::Mode => Some(std::mem::replace(&mut self.doubles, i == 1) as usize),
            Screen::Tournament => Some(std::mem::replace(self.tour_cursor(), i)),
            Screen::Mods => Some(std::mem::replace(self.mods_cursor(), i)),
            // B609: the Controls table's cells (`options::controls_cell`)
            Screen::Controls => Some(self.controls_choose(i)),
            Screen::Lobby => {
                if i != self.sel {
                    self.net.status.clear();
                }
                Some(std::mem::replace(&mut self.sel, i))
            }
            _ => Some(std::mem::replace(&mut self.sel, i)),
        };
        was
    }

    /// B1078: the pointer's cursor on this screen (`cursor_swap` on a copy).
    fn cursor_now(&self) -> Option<usize> {
        self.clone().cursor_swap(0)
    }

    /// B1078: a drag's or flick's row step `k` from `dev`: the arrow's move, undone where it would go round the list's
    /// end to its other one, leave the screen or do more than move (a phone's list holds at its ends).
    fn drag_step(&mut self, dev: Dev, k: Press) -> Vec<Effect> {
        let before = self.clone();
        let was = self.cursor_now();
        let out = self.step(dev, k);
        let now = self.cursor_now();
        let back = k.up || k.left;
        let wrapped = matches!((was, now), (Some(a), Some(b)) if if back { b > a } else { b < a });
        if wrapped || self.screen != before.screen || out.iter().any(|e| !matches!(e, Effect::Sound(_))) {
            *self = before;
            return Vec::new();
        }
        out
    }

    /// B1091: a finger's pull on a list: kept for a list with a scroll position of its own to follow, else the cursor
    /// a step for each whole row it went.
    fn pull_step(&mut self, dev: Dev, p: super::pull::Pull) -> Vec<Effect> {
        // B1112: the Mods pages' grids keep their own scroll position too
        if super::super::mods_screen::grid_pulls(self) {
            super::pull::pulled(self.screen, p);
            return Vec::new();
        }
        // (the Main screen's list: not the Clubhouse's tiles or the Continue screen over it)
        let home_list = self.screen != Screen::Main || !self.saved.open && !super::super::clubhouse::on();
        // B1113: and the online lobby's rows area (its own scroll), or any list drawn as one that keeps its own
        if super::pull::lobby(self, &p) {
            return Vec::new();
        }
        if (super::pull::own_scroll(self.screen) && home_list && !p.across) || super::pull::takes(self.screen, &p) {
            super::pull::pulled(self.screen, p);
            return Vec::new();
        }
        let (v, h) = if p.across { (0, p.rows) } else { (p.rows, 0) };
        let k = Press { up: v < 0, down: v > 0, left: h < 0, right: h > 0, ..Press::default() };
        let mut out = Vec::new();
        for _ in 0..p.rows.unsigned_abs() {
            out.extend(self.drag_step(dev, k));
        }
        out
    }

    /// A pointer act from `dev`: hovered (`tap` false) or tapped / clicked.
    pub(in crate::play::main_menu) fn point(&mut self, dev: Dev, act: Act, tap: bool) -> Vec<Effect> {
        // M127: the pad takeover prompt's pills
        if let Some(fx) = self.takeover_point(act, tap) {
            return fx;
        }
        // F81: the local Mode menu's choices
        if let Some(fx) = self.mode_local_point(dev, act, tap) {
            return fx;
        }
        // F105b: the handicap sheet's rows, the rest dead while it's open
        if let Some(fx) = self.sheet_point(dev, act, tap) {
            return fx;
        }
        // B799: hovering a face for a computer player moves the picking human's cursor, not the card; a tap picks
        if let Act::Cell(..) = act {
            return self.with_com_cursor(dev, false, |m| m.point_at(dev, act, tap));
        }
        self.point_at(dev, act, tap)
    }

    fn point_at(&mut self, dev: Dev, act: Act, tap: bool) -> Vec<Effect> {
        let mut out = Vec::new();
        match act {
            Act::Press(k) if tap => out = self.step(dev, k),
            Act::Press(_) => {}
            Act::Lobby(i, k) if tap => out = self.lobby_tap(i, k),
            Act::Lobby(..) => {}
            Act::Row(i, k) => {
                // concept: the local select's court / umpire strip: a tap takes it (that device drives it with 1P's);
                // hovering doesn't while it's not this device's
                if !self.online() && (self.screen == Screen::Chars || self.screen == Screen::Confirm && !self.drives_foot(dev)) {
                    if !tap || !(1..super::super::CONFIRM_ROWS).contains(&i) {
                        return out;
                    }
                    if self.lead() != Some(dev) {
                        self.foot = Some(dev);
                    }
                    self.screen = Screen::Confirm;
                }
                // a row on a screen the press can't reach (the confirm screen's rows while another device drives)
                if self.choose(i) {
                    out.push(Effect::Sound(0));
                }
                // the assignment: the mouse is the keyboard's even while a pad drives, so a click takes the seat for it;
                // not a finger on a touch screen, which has no keyboard to seat
                let keys = self.seats[..self.players()].iter().position(|s| *s == Some(Dev::Keys));
                if tap && self.screen == Screen::Assign && dev != Dev::Keys && !super::super::touch_page() && self.keep.is_none() && self.keys_target(keys) == Some(i) {
                    out.extend(self.step(Dev::Keys, OK));
                } else if tap {
                    out.extend(self.step(dev, k));
                }
            }
            Act::Cell(q, i) => {
                // B368: only the column the pointer's device picks for; B382: `i` is the tile's place in the grid
                let Some(p) = self.driven(dev).filter(|&p| p == q) else { return out };
                let secs = self.sections();
                self.focus = p;
                if self.players[p].ready {
                    return out;
                }
                let Some((s, j)) = super::super::tabs::unflat(&secs, i) else { return out };
                let c = secs[s].cells[j];
                // F144: tapped while the card's band is folded: it unfolds, and the tap picks without confirming
                // F147: a card that picks by tapping only shows the face; its Confirm button picks
                let first = tap && self.tap_first(p);
                let unfolded = first || tap && (self.cell(p) == c || !self.full(p, c)) && self.unfold_band(p);
                if self.cell(p) != c {
                    // B66: a face with every costume taken can't be picked
                    if self.full(p, c) {
                        if tap {
                            out.push(Effect::Sound(1));
                        }
                        return out;
                    }
                    self.put_at(p, &secs, i);
                    self.skip_taken();
                    out.push(Effect::Sound(0));
                } else {
                    self.players[p].tab = secs[s].id;
                    if unfolded {
                        out.push(Effect::Sound(0));
                    }
                }
                if first {
                    self.show_face(p);
                }
                if tap && !unfolded {
                    out.extend(self.step(dev, OK));
                }
            }
            // B368: a column scrolls for its own player's device
            Act::Scroll(p, d) => {
                // F144: and folds a tapped-open band back into the slim strip
                if self.driven(dev) == Some(p) {
                    self.fold_band(p);
                }
                if self.driven(dev) == Some(p) && self.scroll_by(p, d) {
                    out.push(Effect::Sound(0));
                }
            }
            // B828b: a click or tap on an open "✕ Add CPU" card is ✕ on it
            Act::Grid(p) if tap => self.add_com_tap(dev, p, &mut out),
            Act::Grid(_) => {}
            // B423: a page is the lines on view (the first cut one comes to the top)
            Act::Page(p, d) if tap => {
                let v = self.view(p);
                if self.driven(dev) == Some(p) && self.scroll_by(p, d * (v.end - v.top).max(1) as i32) {
                    out.push(Effect::Sound(0));
                }
            }
            Act::Page(..) => {}
            Act::Pick(v) if tap => {
                let court = self.sel == 1;
                if v == if court { self.court } else { self.umpire as usize } {
                    out = self.step(dev, OK);
                } else {
                    if court { self.court = v } else { self.umpire = v as u8 }
                    out.push(Effect::Sound(0));
                }
            }
            // concept: hovering a card focuses its row (choosing it still takes a tap)
            Act::Pick(v) => {
                let rows = if self.sel == 1 { super::super::court_picker::rows(self) } else { super::super::umpire_picker::rows(self) };
                if let Some(r) = (0..2).find(|&r| rows[r].contains(&v)) {
                    out = self.point(dev, Act::Band(r), false);
                }
            }
            Act::Band(r) if self.screen == Screen::Confirm && self.picking.is_some() && matches!(self.sel, 1 | 4) => {
                out = self.step(dev, Press { up: r == 0, down: r != 0, ..Press::default() });
            }
            Act::Band(_) => {}
            Act::Wheel(down) => {
                let k = if self.screen == Screen::Confirm && self.picking.is_some() && matches!(self.sel, 1 | 4) {
                    Press { left: !down, right: down, ..Press::default() }
                } else {
                    Press { up: !down, down, ..Press::default() }
                };
                out = self.step(dev, k);
            }
            // F33: a card's Remove / Kick pill: the online host's △, the local 1P's □
            Act::Drop(p) if tap && self.screen == Screen::Lobby => out = self.lobby_remove_tap(dev, p).unwrap_or_default(),
            Act::Drop(p) if tap && self.local_roster() && self.remove_tap(dev, p, &mut out) => {}
            Act::Drop(p) if tap && self.drop_seat(p) => out.push(Effect::Sound(1)),
            Act::Drop(_) => {}
            // F77: a tap on the Clubhouse's Online toggle flips it
            Act::Tab(_) if self.screen == Screen::Main => {
                if tap {
                    self.party_flip(&mut out);
                }
            }
            Act::Tab(i) if self.screen == Screen::Mods => {
                if tap {
                    self.mods_tab(i, &mut out);
                }
            }
            Act::Tab(i) if tap && super::super::options::TABS[i].1 != self.screen => self.go_tab(super::super::options::TABS[i].1, &mut out),
            Act::Tab(_) => {}
            // B382: a tap on a section's heading: its first open tile
            Act::Section(q, i) if tap => {
                let Some(p) = self.driven(dev).filter(|&p| p == q) else { return out };
                self.focus = p;
                let secs = self.sections();
                if !self.players[p].ready && i < secs.len() && self.jump(p, &secs, i) {
                    self.skip_taken();
                    self.follow(p);
                    out.push(Effect::Sound(0));
                }
            }
            Act::Section(..) => {}
            Act::Store(p) if tap && self.driven(dev) == Some(p) && self.store_chip(p) => self.mods_open(&mut out),
            Act::Store(_) => {}
            Act::Name(p, i) => out = self.name_point(p, i, tap),
            Act::Kind(i) if tap && self.screen == Screen::Mods => self.mods_kind(super::super::mods_kind::KINDS[i], &mut out),
            Act::Kind(_) => {}
            Act::Show(i) if tap && self.screen == Screen::Mods => self.show_tap(i, &mut out),
            Act::Show(_) => {}
            Act::Tile(i) if tap => {
                // (a compact Mods page: the first tap opens the mod, its panel being hidden)
                let compact = self.screen == Screen::Mods && self.mods_compact();
                if compact {
                    self.choose(i);
                }
                if (self.add.tile_tap(i) || compact) && self.sel == i {
                    out = self.step(dev, OK);
                } else {
                    self.choose(i);
                    self.add.tile_tap(i);
                    out.push(Effect::Sound(0));
                }
            }
            Act::Tile(i) => {
                if self.choose(i) {
                    self.add.b_untap();
                    out.push(Effect::Sound(0));
                }
            }
            Act::Wipe(i) => self.add.wipe_to(i),
            Act::Carry(p, grab, at) => self.carry(p, grab, at, &mut out),
            Act::Land(p, at) => self.land(p, at, &mut out),
            Act::Drag(k) => out = self.drag_step(dev, k),
            Act::Pull(p) => out = self.pull_step(dev, p),
            Act::Reload if tap && super::super::mods_screen::reload_shown(self) => self.reload_mods(&mut out),
            Act::Reload => {}
        }
        out
    }
}

impl Menu {
    /// B828b: a click or tap from `dev` on slot `p`'s card: an open "✕ Add CPU" card takes a computer player whose pick
    /// opens for 1P, as 1P's ✕ up on it does. Another seated player's pointer can't (1P's or a seatless mouse can).
    fn add_com_tap(&mut self, dev: Dev, p: usize, out: &mut Vec<Effect>) {
        let seat = self.seats[..self.players()].iter().position(|s| *s == Some(dev));
        let Some(lead) = self.lead().filter(|_| seat.is_none_or(|q| q == self.first_seat())) else { return };
        if self.select_cards(lead) && self.carry.is_none() && self.add_com_slot(p) {
            self.add_com_at(p, lead, out);
        } else if self.select_cards(lead) && self.carry.is_none() {
            // F124: on a player card it opens that player's pick
            self.card_repick(lead, p, out);
        }
    }
}
