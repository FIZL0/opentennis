//! The menu's seats, roster and per-screen dispatch: `impl Menu`.
use super::*;

impl Menu {
    pub(super) fn players(&self) -> usize {
        if self.doubles { 4 } else { 2 }
    }

    pub(super) fn who(&self, p: usize) -> Who {
        let pl = self.players[p];
        if pl.modded { Who::Mod(pl.pick) } else { Who::Disc(pl.char()) }
    }

    /// Player `p`'s character and costume as drawn and played: a disc character's own costume, else (past its
    /// [`COSTUMES`]) the costume pack's (`Mod::costume_of`) it lands on.
    pub(super) fn pick(&self, p: usize) -> (Who, usize) {
        self.resolve(self.who(p), self.players[p].costume)
    }

    pub(super) fn resolve(&self, w: Who, costume: usize) -> (Who, usize) {
        if let Who::Disc(c) = w
            && costume >= COSTUMES
        {
            let mut k = costume - COSTUMES;
            for (i, m) in self.mods.iter().enumerate().filter(|(_, m)| m.costume_of == Some(c)) {
                if k < m.costumes.len() {
                    return (Who::Mod(i), k);
                }
                k -= m.costumes.len();
            }
        }
        (w, costume)
    }

    pub(super) fn costumes(&self, w: Who) -> usize {
        match w {
            Who::Disc(c) => COSTUMES + self.mods.iter().filter(|m| m.costume_of == Some(c)).map(|m| m.costumes.len()).sum::<usize>(),
            Who::Mod(i) => self.mods[i].costumes.len(),
        }
    }

    /// Player `p`'s hand in the match: their pick's (a mod's own), the other one with the toggle on.
    pub(super) fn hand(&self, text: &Text, p: usize) -> f32 {
        let h = match self.pick(p).0 {
            Who::Disc(c) => text.hands[c],
            Who::Mod(i) => self.mods[i].hand,
        };
        if self.players[p].swap { -h } else { h }
    }

    /// Whether player `p`'s character and costume are locked in by someone else.
    pub(super) fn blocked(&self, p: usize) -> bool {
        !self.free(p, self.who(p), self.players[p].costume)
    }

    /// Whether `w`'s costume `c` is open to player `p`: loaded, and nobody else ready on it.
    pub(super) fn free(&self, p: usize, w: Who, c: usize) -> bool {
        let pick = self.resolve(w, c);
        !matches!(pick, (Who::Mod(i), k) if self.broken.contains(&(i, k)))
            && !(0..self.players()).any(|q| q != p && self.players[q].ready && self.pick(q) == pick)
    }

    /// B66: `w`'s first costume open to player `p` from `from` on (wrapping, `back` the other way), if any.
    pub(super) fn next_free(&self, p: usize, w: Who, from: usize, back: bool) -> Option<usize> {
        let n = self.costumes(w);
        (0..n).map(|j| if back { (from + n - j) % n } else { (from + j) % n }).find(|&c| self.free(p, w, c))
    }

    /// B66: every player not ready who sits on a costume that's taken moves on to that character's next free one.
    pub(super) fn skip_taken(&mut self) {
        for p in 0..self.players() {
            if !self.players[p].ready && self.blocked(p) && let Some(c) = self.next_free(p, self.who(p), self.players[p].costume, false) {
                self.players[p].costume = c;
            }
        }
    }

    /// B217: a character open to player `p` (any disc character or custom one, a costume pack's costumes going with
    /// its disc character) and one of its open costumes, each at random by `seed`; `None` if nothing's open.
    /// B520: in an online lobby with mods off, only the disc characters and their own costumes.
    pub(super) fn draw(&self, p: usize, seed: u64) -> Option<(Who, usize)> {
        let pool = self.random_pool(p);
        let whos = pool.iter().map(|&(w, _)| w);
        let n = |w: Who| pool.iter().find(|x| x.0 == w).map_or(0, |x| x.1);
        // B800: a computer player's picked difficulty: only the (character, costume) pairs that play at that rank
        let rank = self.random_rank(p);
        let ranks = rank.map(|_| gauntlet::com_ranks()).unwrap_or_default();
        let at_rank = |w: Who, c: usize| rank.is_none_or(|r| self.rank_of(&ranks, w, c) == r);
        let open: Vec<(Who, Vec<usize>)> = whos.map(|w| (w, (0..n(w)).filter(|&c| at_rank(w, c) && self.free(p, w, c)).collect::<Vec<_>>())).filter(|(_, c)| !c.is_empty()).collect();
        let n = open.len() as u64;
        let (w, cs) = open.get((seed % n.max(1)) as usize)?;
        Some((*w, cs[(seed / n % cs.len() as u64) as usize]))
    }

    /// B800: the rank a computer player plays character `w` in costume `c` at in this match's singles/doubles, by the
    /// disc's AI ranks `ranks` (a mod character by its own AI row, as the Gauntlet ladder ranks it).
    pub(super) fn rank_of(&self, ranks: &[u8], w: Who, c: usize) -> u8 {
        let row = match w {
            Who::Mod(i) => self.mods[i].ai_row,
            Who::Disc(ch) => ch,
        };
        com_rank(ranks, row, c, self.doubles) as u8
    }

    /// B800: the difficulties a computer player on the Random card can pick, lowest first: every rank some character
    /// open to it (a disc one, or this machine's mod characters by their own data) plays at in some costume.
    pub(super) fn com_rank_choices(&self, p: usize) -> Vec<u8> {
        let ranks = gauntlet::com_ranks();
        let mut v: Vec<u8> = self.random_pool(p).into_iter().flat_map(|(w, n)| (0..n).map(move |c| (w, c))).filter(|&(w, c)| self.free(p, w, c)).map(|(w, c)| self.rank_of(&ranks, w, c)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// B833: what player `p`'s Random card draws from, each character with how many of its costumes: the disc
    /// characters and this machine's own custom ones (none in a mods-off lobby), less any the pick bars (a Challenge's,
    /// a Gauntlet's or a Daily's); a costume pack's costumes go with their disc character, but not in a mods-off lobby
    /// or a Gauntlet run, which plays a disc character in its own costumes.
    fn random_pool(&self, p: usize) -> Vec<(Who, usize)> {
        let vanilla = self.vanilla_lobby();
        let mods = if vanilla { 0 } else { self.own_mods() };
        let own_costumes = vanilla || self.contest == Some(contest::Contest::Gauntlet);
        (0..CHARS)
            .map(Who::Disc)
            .chain((0..mods).filter(|&i| self.mods[i].costume_of.is_none() && !self.mods[i].joke()).map(Who::Mod))
            .filter(|&w| !self.contest_barred(p, Some(w)))
            .map(|w| (w, if own_costumes && matches!(w, Who::Disc(_)) { COSTUMES } else { self.costumes(w) }))
            .collect()
    }

    /// B800: the difficulty computer player `p` picked on the Random card (`None`: Random, or not a computer on
    /// Random).
    pub(super) fn random_rank(&self, p: usize) -> Option<u8> {
        self.players[p].random_rank.filter(|_| self.com_on_random(p))
    }

    /// B800: what a computer player's pill and rank line say on the Random card: its picked rank's name ("Lv 3"), or
    /// "Random"; `None` off the Random card or for a person.
    pub(super) fn random_rank_name(&self, p: usize) -> Option<&'static str> {
        self.com_on_random(p).then(|| self.random_rank(p).map_or("Random", gauntlet::rank_name))
    }

    /// The costume player `p`'s card and pill name: its own off the Random card (`None` on it: "Costume ?").
    pub(super) fn costume_shown(&self, p: usize) -> Option<usize> {
        (!self.players[p].random).then_some(self.players[p].costume)
    }

    /// F6: player `p` is a computer player on the Random card (its pill picks a difficulty, B800).
    pub(super) fn com_on_random(&self, p: usize) -> bool {
        self.players[p].random && self.bot(p) && !self.remote(p).is_some_and(|s| s.human())
    }

    /// B800: a computer player's L1 / R1 on the Random card: Random, then each rank it can pick lowest first, round
    /// again (`back` the other way).
    pub(super) fn step_random_rank(&mut self, p: usize, back: bool) {
        let order: Vec<Option<u8>> = std::iter::once(None).chain(self.com_rank_choices(p).into_iter().map(Some)).collect();
        let at = order.iter().position(|&r| r == self.random_rank(p)).unwrap_or(0);
        let n = order.len();
        self.players[p].random_rank = order[if back { (at + n - 1) % n } else { (at + 1) % n }];
    }

    /// B217: player `p` on Random readies: the drawn pick put on their cursor (still on Random, so ○ shows the ? card
    /// again). False if nothing's open.
    pub(super) fn roll_random(&mut self, p: usize) -> bool {
        let Some((w, c)) = self.draw(p, dice()) else { return false };
        let me = &mut self.players[p];
        match w {
            Who::Disc(ch) => (me.modded, me.cursor) = (false, GRID.iter().position(|g| g.0 == ch).unwrap_or(0)),
            Who::Mod(i) => (me.modded, me.pick) = (true, i),
        }
        me.costume = c;
        true
    }

    /// Player `p` picking again (on the same character and costume).
    pub(super) fn unready(&mut self, p: usize) {
        self.players[p].ready = false;
    }

    /// B296 / B306: the select's one roster: the Random card (`None`) first, then the disc characters in the
    /// original's grid order (beginner, intermediate, expert), then the custom ones in folder order.
    pub(super) fn roster(&self) -> Vec<Option<Who>> {
        let disc = GRID.iter().map(|g| Who::Disc(g.0));
        std::iter::once(None).chain(disc.chain((0..self.own_mods()).map(Who::Mod)).map(Some)).collect()
    }

    /// B296: player `p`'s roster cell: their character, or `None` on the Random card.
    pub(super) fn cell(&self, p: usize) -> Option<Who> {
        (!self.players[p].random).then(|| self.who(p))
    }

    /// B296: player `p` onto roster cell `c` (a new character starts on its first costume).
    pub(super) fn put(&mut self, p: usize, c: Option<Who>) {
        let me = &mut self.players[p];
        match c {
            None => me.random = true,
            Some(Who::Disc(ch)) => (me.modded, me.cursor, me.random, me.costume) = (false, GRID.iter().position(|g| g.0 == ch).unwrap_or(0), false, 0),
            Some(Who::Mod(i)) => (me.modded, me.pick, me.random, me.costume) = (true, i, false, 0),
        }
    }

    /// B66 / B217: whether roster cell `c` has nothing open to player `p` (every costume taken or broken; the Random
    /// card when nothing at all is).
    pub(super) fn full(&self, p: usize, c: Option<Who>) -> bool {
        match c {
            None => self.draw(p, 0).is_none(),
            Some(w) => self.next_free(p, w, 0, false).is_none(),
        }
    }

    /// B296: the player the select's detail panel and description follow: the one who pressed last while picking,
    /// else the first not ready (online: the host's computer player being edited, else this machine's first).
    #[cfg(test)]
    pub(super) fn shown(&self) -> usize {
        let n = self.players();
        let first = (0..n).find(|&p| !self.players[p].ready).unwrap_or(0);
        let lead = if self.select_online() {
            self.net.edit.or((0..n).find(|&p| self.seats[p].is_some() && !self.players[p].ready)).or((0..n).find(|&p| self.seats[p].is_some())).unwrap_or(first)
        } else {
            first
        };
        if self.focus < n && !self.players[self.focus].ready && self.focus != lead && self.seats[self.focus].is_some() { self.focus } else { lead }
    }

    /// B368: player `p`'s column scrolled as little as shows their tile; B382: its section's heading too while it's on
    /// the section's first row.
    pub(super) fn follow(&mut self, p: usize) {
        let c = self.columns();
        let secs = self.sections();
        let lines = tabs::lines(&secs, c.cols);
        let row = self.place(p, &secs).and_then(|k| tabs::unflat(&secs, k)).and_then(|(s, i)| lines.iter().position(|&l| l == tabs::Line::Tiles(s, i - i % c.cols)));
        if let Some(row) = row {
            let want = if row > 0 && matches!(lines[row - 1], tabs::Line::Head(_)) { row - 1 } else { row };
            let mut top = self.scroll[p].min(want);
            while top < row && c.fit(&lines, top) <= row - top {
                top += 1;
            }
            self.scroll[p] = top.min(c.last_top(&lines));
        }
        self.followed[p] = Some(self.cell(p));
    }

    /// B368: player `p`'s column's grid scrolled `d` lines (the wheel, a drag), its tile free to leave the view.
    pub(super) fn scroll_by(&mut self, p: usize, d: i32) -> bool {
        // F136: as the card is laid out now (a touch screen's slim strip gives the grid more lines)
        let c = self.card_columns(p);
        let last = c.last_top(&tabs::lines(&self.sections(), c.cols));
        let to = (self.scroll[p].min(last) as i32 + d).clamp(0, last as i32) as usize;
        std::mem::replace(&mut self.scroll[p], to) != to
    }

    /// B368: the select's player columns on this window.
    pub(super) fn columns(&self) -> roster::Columns {
        self.columns_at(self.lobby_rows())
    }

    /// B975a: [`Self::columns`] over the online lobby's rows area laid out as `rows` (taller and scrolled up where the
    /// cards wouldn't keep a row of tiles; `online::lobby_scroll`).
    pub(super) fn columns_at(&self, rows: online::lobby_scroll::Rows) -> roster::Columns {
        // B519: online, the relay's notice band pushes the columns down; B911: and the taller top bar over it
        let [l, t, r, b] = self.grid.view;
        let band = online::top_h(self);
        // B1009: local, the top bar's drop under the touch pad's shoulder row
        let band = band + roster::pad_drop_local(self);
        // B1116: local, the shared title band's taller top bar (`roster::local_top`)
        let band = band + roster::local_top::taller(self);
        // B854: a doubles cup's team names over the cards
        let band = band + roster::teams::team_line_h(self) - rows.off;
        // M121: online, the lobby's strip and bottom row under them; local, the strip too, also while the match
        // starts (the confirm screen stays up under the switch's zoom-out as `Playing`)
        let b = match self.online() || matches!(self.screen, Screen::Chars | Screen::Confirm | Screen::Playing) {
            true => {
                let [_, y, _, h] = self.lobby_foot_at(rows).stage;
                y + h
            }
            false => b,
        };
        // B616: the local confirm screen's cards carry the handicap stepper
        let stepper = !self.online() && matches!(self.screen, Screen::Confirm | Screen::Playing);
        let compact = std::array::from_fn(|p| self.compact(p));
        // B952: online on a touch screen on its side, between the touch pad's stick and face buttons
        let (l, r) = match self.lobby_sides() {
            [left, right] if self.online() => (left - roster::MARGIN * roster::PX, right + roster::MARGIN * roster::PX),
            _ => (l, r),
        };
        let c = if stepper { roster::columns_stepped([l, t + band, r, b], self.lobby_cards(), compact, true) } else { roster::columns_mixed([l, t + band, r, b], self.lobby_cards(), compact) };
        // F154c: a touch card's controls take more of its top
        if self.settings_pill_room() { c.touched() } else { c }
    }

    /// B201: the select of an online room not started yet.
    pub(super) fn select_online(&self) -> bool {
        self.net.room.is_some() && !self.net.me.is_empty() && !self.net.started
    }

    /// The player `dev` drives on the character select: a computer player it added and still picks for (B828a), else
    /// its own (a ready person stays on their own card where computers join by hand), else the first computer player
    /// not ready.
    pub(super) fn driven(&self, dev: Dev) -> Option<usize> {
        let n = self.players();
        if let Some(p) = (0..n).find(|&p| self.seats[p] == Some(dev)) {
            if self.online() {
                return self.online_driven(dev, p);
            }
            // B828a: the computer player it added and picks for; else its own card, ready or not
            if let Some(q) = self.com_picked_by(dev) {
                return Some(q);
            }
            if self.adds_coms() {
                return Some(p);
            }
            // B258: any human (not only 1P); B572: as soon as it is ready, while others still pick
            if !self.players[p].ready {
                return Some(p);
            }
            return (0..n).find(|&q| self.bot(q) && !self.players[q].ready).or(Some(p));
        }
        None
    }

    /// Seat `p` is a computer player on the select (no device on it): one 1P added (B216), or a seat left open,
    /// whose card starts on its automatic pick (B258, [`Menu::preset_coms`]).
    pub(super) fn bot(&self, p: usize) -> bool {
        self.seats[p].is_none()
    }

    /// B216: seat `p` has nobody: no device, no computer player added; it fills at Start.
    pub(super) fn open(&self, p: usize) -> bool {
        !self.bots[p] && self.seats[p].is_none()
    }

    /// B216: whether 1P's △ on the seat assignment adds or removes a computer player on seat `p` (local only).
    pub(super) fn can_bot(&self, p: usize) -> bool {
        !self.online() && !self.paused && !self.resume_seats_fixed() && (1..self.players()).contains(&p) && self.seats[p].is_none()
    }

    /// B216: the pick of a seat nobody took and no computer player was added to, as an online lobby's at Start: the
    /// first disc character nobody else picked, in number order, on its first free costume (B66); not ready.
    pub(super) fn auto_com(&self, q: usize) -> Player {
        let taken: Vec<usize> = (0..self.players())
            .filter(|&o| o != q && (self.players[o].ready || !self.open(o)))
            .map(|o| match self.pick(o).0 {
                Who::Disc(c) => c,
                Who::Mod(i) => self.mods[i].donor,
            })
            .collect();
        let c = (0..CHARS).find(|c| !taken.contains(c)).unwrap_or(0);
        let costume = self.next_free(q, Who::Disc(c), 0, false).unwrap_or(0);
        Player { cursor: GRID.iter().position(|g| g.0 == c).unwrap_or(0), costume, ..default() }
    }

    /// B258: once every human is ready, the open seats' COM cards (not ready) start on their automatic pick, for a
    /// human to keep (✕) or change; ○ goes back to the last pick readied (B355). B572: not one a ready human is
    /// already picking for (it took the last pick readied, [`Menu::carry_pick`]).
    pub(super) fn preset_coms(&mut self) {
        let n = self.players();
        if (0..n).all(|q| self.seats[q].is_none() || self.players[q].ready) {
            let held = self.held_coms();
            for q in (0..n).filter(|&q| self.open(q) && !self.players[q].ready && !held.contains(&q)).collect::<Vec<_>>() {
                self.players[q] = self.auto_com(q);
            }
        }
    }

    /// B269 / B346: the computer player `dev` drives next (one 1P added, or an open seat's COM card) starts on the
    /// cell the last pick readied on, so ✕ over and over gives them all the same (e.g. all Random, or one character
    /// in its next free costumes).
    /// B572: not one another ready human was already picking for before this press (`before`: each seated device's
    /// [`Menu::driven`] then); one that moved on to it with `dev` (both ready, sharing the computer just readied) takes it too.
    pub(super) fn carry_pick(&mut self, dev: Dev, before: &[(Dev, Option<usize>)]) {
        if let (Some(q), Some(c)) = (self.driven(dev), self.last)
            && self.seats[q].is_none() && !self.players[q].ready && !before.iter().any(|&(d, o)| d != dev && o == Some(q))
        {
            // a character with every costume taken passes the cursor on to the next one with a costume open
            let roster = self.roster();
            let at = roster.iter().position(|&r| r == c).unwrap_or(0);
            let c = (0..roster.len()).map(|j| roster[(at + j) % roster.len()]).find(|&r| !self.full(q, r)).unwrap_or(c);
            self.put(q, c);
            self.players[q].tab = self.last_tab;
            self.skip_taken();
        }
    }

    /// B572: the computer players a seated device drives on the select (a ready human picking for one).
    pub(super) fn held_coms(&self) -> Vec<usize> {
        self.seats.iter().flatten().filter_map(|&d| self.driven(d)).filter(|&q| self.seats[q].is_none()).collect()
    }

    /// The local select done: on to the court and umpire once every card is ready.
    pub(super) fn chars_done(&mut self, out: &mut Vec<Effect>) {
        if self.contest_done(out) {
            return;
        }
        // B828a: on a free local select the open slots stay open (they fill at Start)
        if !self.adds_coms() {
            self.preset_coms();
        }
        // concept: the strip under the cards takes 1P's presses, the screen stays (no slide)
        if (0..self.players()).all(|q| self.players[q].ready) && self.screen != Screen::Confirm {
            (self.screen, self.sel) = (Screen::Confirm, 0);
            self.throw_serve_dice();
        }
    }

    /// B247: on a phone 1P is the screen (taps, or the on-screen pad), and the on-screen pad hides once a real one is in:
    /// a real pad's first press takes 1P over (on any screen, in the match too) instead of only joining as another
    /// player from the controller screen.
    pub(super) fn pad_takes_touch_seat(&mut self, dev: Dev, pads: &[Entity]) {
        // the on-screen pad too: connected, it is in `pads`
        let on = self.takeover_touch();
        let touch = |s: Option<Dev>| matches!(s, Some(Dev::Keys)) || matches!(s, Some(Dev::Pad(e)) if !pads.contains(&e) || on == Some(e));
        if matches!(dev, Dev::Pad(_)) && !self.seats.contains(&Some(dev)) && touch(self.seats[0]) {
            self.seats[0] = Some(dev);
        }
        // B516: and the splash's 1P with it
        if matches!(dev, Dev::Pad(_)) && touch(self.p1) {
            self.p1 = Some(dev);
        }
    }

    /// A real pad's press takes 1P from the seated on-screen pad when that is the only human, except on the
    /// controller screen while a seat is open for it to join.
    pub(super) fn pad_replaces_touch(&self) -> bool {
        self.humans() <= 1 && !(self.screen == Screen::Assign && (0..self.players()).any(|p| self.open(p)))
    }

    /// B516: the splash's 1P a pad that's gone (unplugged or flat): the next device to press anything has it.
    pub(super) fn takes_lost_p1(&mut self, dev: Dev, pads: &[Entity]) {
        if matches!(self.p1, Some(Dev::Pad(e)) if !pads.contains(&e)) && dev != Dev::Open {
            self.p1 = Some(dev);
        }
    }

    /// B388: 1P's pad gone (unplugged or flat) leaves the screens only 1P drives stuck: the keyboard's first press
    /// takes 1P over (from its own seat, which the missing pad gets instead, so plugged back in it drives that one), as
    /// does a pad no seat holds.
    pub(super) fn takes_lost_1p(&mut self, dev: Dev, pads: &[Entity]) {
        if !matches!(self.seats[0], Some(Dev::Pad(e)) if !pads.contains(&e)) {
            return;
        }
        match (dev, self.seats.iter().position(|s| *s == Some(dev))) {
            (Dev::Keys, Some(q)) => self.seats.swap(0, q),
            (Dev::Keys | Dev::Pad(_), None) => self.seats[0] = Some(dev),
            _ => {}
        }
    }

    /// B238: whether seat `p` has a device that ✕ may take off: not this machine's first (the menu's driver), except
    /// on the assignment screen while another device is seated, which then moves up into it (changing 1P).
    pub(super) fn droppable(&self, p: usize) -> bool {
        let dev = |s: &Option<Dev>| matches!(s, Some(Dev::Keys | Dev::Pad(_)));
        let first = self.seats.iter().position(Option::is_some) == Some(p);
        // a computer player's seat empties too (before a local match)
        let com = self.screen == Screen::Assign && self.bots[p] && self.seats[p].is_none() && !self.paused && !self.online() && !self.resume_seats_fixed();
        // concept: on the local roster 1P leaves too (its seat waits open; the others keep theirs)
        com || self.net_pause.is_none() && dev(&self.seats[p]) && (!first || self.paused || self.local_roster() || self.screen == Screen::Assign)
    }

    /// The device driving the menu's 1P screens: 1P's, except on the controller assignment after it moved its own
    /// seat there (B437: still the one that came in, until it leaves or the controller now on 1P presses something).
    pub(super) fn lead(&self) -> Option<Dev> {
        // F90: a cup's select: whoever is seated drives it, on any card
        if let Some(d) = self.tour_lead() {
            return Some(d);
        }
        // concept: online, 1P off its seat still works the lobby
        let seat = match self.seats[self.first_seat()] {
            Some(Dev::Open) if self.online() => self.p1,
            s => s,
        };
        self.assign_lead.filter(|_| self.screen == Screen::Assign).or(seat)
    }

    /// M124: the seat whose device drives the assignment: 1P's, over an online match this machine's first.
    pub(super) fn first_seat(&self) -> usize {
        self.net_pause.and_then(|_| (0..self.players()).find(|&p| !self.bots[p])).unwrap_or(0)
    }

    /// Whether `dev` works the screens only 1P drives: 1P's device ([`lead`](Self::lead)); B516: on the mode and
    /// court screens (no seat of its own to move) the keyboard too, whoever has 1P.
    /// Concept: whether `dev` works the confirm rows: online the host's, locally 1P's device or the one that tapped the strip.
    pub(super) fn drives_foot(&self, dev: Dev) -> bool {
        if self.online() { self.hosts(dev) } else { self.lead() == Some(dev) || self.foot == Some(dev) }
    }

    pub(super) fn hosts(&self, dev: Dev) -> bool {
        self.lead() == Some(dev) || dev == Dev::Keys && self.lead().is_some() && matches!(self.screen, Screen::Mode | Screen::Confirm)
    }

    /// B437: the assignment's driver has moved off 1P (or off every seat): where it sits now (`None`: taken off), once
    /// it leaves the screen.
    pub(super) fn lead_pending(&self) -> Option<Option<usize>> {
        let lead = self.lead()?;
        (self.seats[self.first_seat()] != Some(lead)).then(|| self.seats[..self.players()].iter().position(|s| *s == Some(lead)))
    }

    /// The seats 1P's ←/→ (`right`) trades on the assignment screen: the focused one and its neighbour that way,
    /// unless that would leave 1P empty or changes nothing.
    pub(super) fn host_swap(&self, right: bool) -> Option<(usize, usize)> {
        self.swap_at(self.sel.min(self.players() - 1), right)
    }

    /// The seat the keyboard's ✕ takes on the assignment when it isn't the driver: the focused one (the mouse's hover
    /// moves it) if it's free, or 1P's when a pad has it (the keyboard and mouse may always take 1P over).
    pub(super) fn keys_target(&self, seated: Option<usize>) -> Option<usize> {
        let q = self.sel.min(self.players() - 1);
        let mine = !(self.online() && q >= self.local_max());
        let free = self.open(q) && mine;
        let pad_1p = q == self.first_seat() && matches!(self.seats[q], Some(Dev::Pad(_))) && self.net_pause.is_none_or(|r| !r[q]);
        (seated != Some(q) && (free || pad_1p)).then_some(q)
    }

    /// Whether 1P's ✕ picks up seat `p`'s controller: a device on it (or, before a match, a computer player) that can
    /// move at least one way.
    pub(super) fn pickable(&self, p: usize) -> bool {
        (matches!(self.seats[p], Some(Dev::Keys | Dev::Pad(_))) || self.bots[p] && !self.paused && !self.resume_seats_fixed()) && (self.swap_at(p, false).is_some() || self.swap_at(p, true).is_some())
    }

    /// [`host_swap`](Self::host_swap) from seat `p`.
    pub(super) fn swap_at(&self, p: usize, right: bool) -> Option<(usize, usize)> {
        let n = self.players();
        let next = |q: usize| if right { (q + 1) % n } else { (q + n - 1) % n };
        let mut q = next(p);
        // B254: over a match the computer's seats stay put; F126: a resumed save's too
        if self.paused || self.resume_seats_fixed() {
            if self.bots[p] {
                return None;
            }
            while self.bots[q] {
                q = next(q);
            }
        }
        let f = self.first_seat();
        let empties_1p = q == f && self.seats[p].is_none() || p == f && self.seats[q].is_none();
        // before a match a computer player moves too
        let differ = self.seats[p] != self.seats[q] || !self.paused && self.bots[p] != self.bots[q];
        (!empties_1p && differ).then_some((p, q))
    }

    /// Leaves the assignment: `keep` on to the character select (over a match, back to it with the new seats),
    /// else back with the seats as they were (`host`, B437: the driver, as 1P).
    pub(super) fn assign_leave(&mut self, keep: bool, host: Option<Dev>, out: &mut Vec<Effect>) {
        if self.resume_assign_leave(keep, out) {
            return;
        }
        if keep {
            for p in &mut self.players {
                *p = Player::fresh();
            }
            self.recall_all();
            self.scroll = [0; 4];
            if self.online() {
                // B195: into the lobby first (seats held), then its character select
                self.online_open(out);
            } else {
                self.go(Screen::Chars, out);
            }
            return;
        }
        self.seats = [host, None, None, None];
        self.bots = [false; 4];
        self.screen = match self.net.go {
            Some(online::Go::Find) => Screen::Lobbies,
            Some(online::Go::Code) => Screen::Code,
            _ => Screen::Mode,
        };
        out.push(Effect::Sound(1));
    }

    /// B238: seat `p`'s device off it: free in the assignment, held open on the select for another device to join.
    pub(super) fn drop_seat(&mut self, p: usize) -> bool {
        if !self.droppable(p) {
            return false;
        }
        if self.seats[p].is_none() {
            // a computer player's seat
            self.bots[p] = false;
            return true;
        }
        // concept: a device that leaves gives up its name for the others to pick
        if let Some(d) = self.seats[p] {
            self.names.set(d, None);
        }
        if p == 0 && self.screen == Screen::Assign && !self.paused {
            // the next seated device becomes 1P (the menu's driver); alone, 1P's seat waits for another controller's
            // ✕ while this one still drives
            let n = self.players();
            if self.humans() == 1 {
                self.assign_lead = self.seats[0];
                self.seats[0] = None;
                return true;
            }
            self.seats[..n].rotate_left(1);
            self.seats[n - 1] = None;
            let q = self.seats[..n].iter().position(Option::is_some).unwrap_or(0);
            self.seats[..n].swap(0, q);
            return true;
        }
        if p == 0 && self.local_roster() {
            // concept: 1P leaves (to come back on another device): the seat waits open for the next ✕, the others
            // keep theirs
            self.seats[0] = Some(Dev::Open);
            self.unready(0);
            self.foot = None;
            return true;
        }
        // B331: on a local roster the seat goes back to the computer, open to the next ✕
        self.seats[p] = if self.screen == Screen::Chars && !self.local_roster() { Some(Dev::Open) } else { None };
        self.unready(p);
        // a local roster stays doubles when a device leaves: only a third device joining changes the mode on its own
        true
    }

    /// The seats with a device on them (this machine's humans).
    pub(super) fn humans(&self) -> usize {
        self.seats[..self.players()].iter().filter(|s| matches!(s, Some(Dev::Keys | Dev::Pad(_)))).count()
    }

    /// B361: whether a device not seated can join the select with ✕: a free seat, or a local singles roster's third
    /// device, which turns it into doubles. B1172: a Gauntlet, Challenge or Daily pick takes one only on a seat open to it.
    pub(super) fn can_join(&self) -> bool {
        if self.contest.is_some() && self.local_roster() {
            return (0..self.players()).any(|p| matches!(self.seats[p], None | Some(Dev::Open)) && self.contest_joinable(p));
        }
        self.join_seat().is_some() || self.local_roster() && !self.doubles
    }

    /// B375: whether `dev` may swap Singles ↔ Doubles by hand on a local roster. F25: never: the format is picked on
    /// Play's mode list (Singles / Doubles / Tournament), so □ doesn't swap it.
    pub(super) fn can_swap(&self, _dev: Dev) -> bool {
        false
    }

    /// Local doubles: a seated human other than 1P switches team with □ / Tab, onto the other team's first computer
    /// seat (teams are seats 0–1 and 2–3); their pick goes with them and the computer's takes their old seat.
    pub(super) fn team_switch(&self, dev: Dev) -> Option<(usize, usize)> {
        if !(self.local_roster() && self.doubles) {
            return None;
        }
        let p = (1..4).find(|&p| self.seats[p] == Some(dev))?;
        (if p < 2 { 2..4 } else { 0..2 }).find(|&q| self.seats[q].is_none()).map(|q| (p, q))
    }

    /// B449: whether 1P may swap Singles ↔ Doubles on the confirm screen. F25: never (Play's mode list picks it).
    pub(super) fn confirm_swap(&self) -> bool {
        false
    }

    /// B331: the local roster (not online): devices join it with ✕; B361: its mode follows them
    /// (singles for one or two devices, doubles from the third).
    /// Concept: the strip focused (local Confirm) is the same screen, still open to joins.
    pub(super) fn local_roster(&self) -> bool {
        matches!(self.screen, Screen::Chars | Screen::Confirm) && !self.online()
    }

    /// The seat a device's ✕ on the select takes: one held open for a device (B238), else on a local roster the
    /// first computer player's (B331).
    pub(super) fn join_seat(&self) -> Option<usize> {
        let n = self.players();
        (0..n).find(|&p| self.seats[p] == Some(Dev::Open)).or_else(|| (0..n).find(|&p| self.local_roster() && self.seats[p].is_none()))
    }

    /// B331: a local match goes straight to the roster (Smash style): `dev` is 1P, every other seat a computer player
    /// until a device joins with ✕; the Mods page's Play with puts its mod on 1P's cursor.
    pub(super) fn local_start(&mut self, dev: Dev, out: &mut Vec<Effect>) {
        self.rematch = false;
        self.doubles = false;
        self.seats = [Some(dev), None, None, None];
        self.bots = [false; 4];
        self.players = [Player::fresh(); 4];
        self.recall(0);
        self.scroll = [0; 4];
        self.go(Screen::Chars, out);
    }

    /// B331: Singles ↔ Doubles on the roster (B361: on its own, as devices join and leave). Singles' 2P becomes 1P's
    /// partner (doubles' 2P, user 2026-10-21); going to singles keeps 1P and the first other human (opponents
    /// first). Picks follow their seats; `keep`: a human's ready pick stays ready, else every card picks again.
    pub(super) fn swap_mode(&mut self, keep: bool) {
        let (seats, players, scroll) = (self.seats, self.players, self.scroll);
        // a ready human mid-pick for a computer player: that pick stays on the computer card it drives after the swap
        let editing = seats.iter().flatten().find_map(|&d| self.driven(d).filter(|&q| self.bot(q)).map(|q| (d, players[q])));
        let from = if self.doubles {
            let o = [2, 3, 1].into_iter().find(|&q| seats[q].is_some()).unwrap_or(2);
            [Some(0), Some(o), None, None]
        } else {
            [Some(0), Some(1), None, None]
        };
        self.doubles = !self.doubles;
        for (p, q) in from.into_iter().enumerate() {
            self.seats[p] = q.and_then(|q| seats[q]);
            let ready = keep && q.is_some_and(|q| seats[q].is_some() && players[q].ready);
            self.players[p] = Player { ready, ..q.map_or_else(Player::fresh, |q| players[q]) };
            self.scroll[p] = q.map_or(0, |q| scroll[q]);
        }
        if let Some((d, pick)) = editing
            && let Some(r) = self.driven(d).filter(|&r| self.bot(r))
        {
            self.players[r] = pick;
            self.skip_taken();
        }
        // the columns change width (and tiles per row): every column scrolls back onto its tile
        self.followed = [None; 4];
        self.focus = 0;
    }

    /// One device's presses on the current screen.
    pub(super) fn step(&mut self, dev: Dev, k: Press) -> Vec<Effect> {
        use Effect::*;
        let mut out = Vec::new();
        // B437: left the assignment: its seats stand, 1P's device drives from here
        if self.screen != Screen::Assign {
            (self.assign_lead, self.held, self.assign_was, self.keep) = (None, false, None, None);
        } else if self.assign_was.is_none() {
            self.assign_was = Some((self.seats, self.bots));
        }
        // M127: the pad takeover prompt takes every press while it's up
        if let Some(fx) = self.takeover_step(dev, k) {
            return fx;
        }
        // concept: the keyboard with no seat of its own backs out of the online select / lobby as 1P would
        let dev = match self.lead() {
            Some(lead) if k.back && dev == Dev::Keys && self.online() && !self.seats.contains(&Some(dev)) && matches!(self.screen, Screen::Chars | Screen::Lobby) => lead,
            _ => dev,
        };
        // concept: whoever works the online menus goes into the lobby as 1P; on Join by Code the device that opened it
        // keeps 1P, so the keyboard typing the code (and its Enter) doesn't take it from that pad
        let typing = self.screen == Screen::Code && dev == Dev::Keys && self.seats[0].is_some();
        if k.ok && !typing && matches!(self.screen, Screen::Online | Screen::Lobbies | Screen::Code) && matches!(dev, Dev::Keys | Dev::Pad(_)) && self.seats[0] != Some(dev) && (dev == Dev::Keys || self.p1 == Some(dev)) {
            (self.seats[0], self.p1) = (Some(dev), Some(dev));
        }
        // a lobby link's start (`online::linked`): the first device to press anything is this machine's player
        if self.screen == Screen::Press {
            if self.update_ask_step(k, &mut out) {
                return out;
            }
            if !self.splash_quit(k, &mut out) && (self.splash_step(dev, k.ok) || self.splash_update(k.card)) {
                out.push(Effect::Sound(2));
            }
            return out;
        }
        if self.screen == Screen::Assign && self.online() && self.seats[0].is_none() {
            self.seats[0] = Some(dev);
            self.p1 = Some(dev);
            // B392: and straight into the lobby, no controllers screen
            self.online_enter(&mut out);
            return out;
        }
        // F54: player 2's presses on a Friends here Daily page (it seats them; no character select does)
        if self.p1.is_some_and(|p| p != dev) && self.daily_duo_press(dev, k, &mut out) {
            return out;
        }
        // B516: the splash's 1P (and the keyboard) works the menus; another pad only joins the screens that seat players
        // B558: the pages opened over them too, by any seated device
        let joins = matches!(self.screen, Screen::Assign | Screen::Chars | Screen::Confirm | Screen::Lobby) || self.over.is_some();
        if !self.paused && !joins && matches!(dev, Dev::Pad(_)) && self.p1.is_some_and(|p| p != dev) {
            return out;
        }
        let host = self.lead();
        if self.ask_step(k, &mut out) || self.screen == Screen::Main && (self.stale_step(dev, k, &mut out) || self.update_ask_step(k, &mut out)) {
            return out;
        }
        // B484: the other side's mod asked about over the select / the confirm (drawn over everything)
        if self.mod_ask_step(k, &mut out) {
            return out;
        }
        // M171: the note on a lobby's other rules, over the lobby's screens
        if self.rules_note_step(k, &mut out) {
            return out;
        }
        // F105b: the handicap sheet takes every press while it's open
        if self.sheet_step(dev, k, &mut out) {
            return out;
        }
        if self.switch_step(k, &mut out) || self.reset_step(k, &mut out) {
            return out;
        }
        if self.settings_step(dev, k, &mut out) {
            return out;
        }
        // concept: another pad here joins the online lobby with ✕, into the open seat its card prompts
        if k.ok && matches!(dev, Dev::Pad(_)) && self.p1 != Some(dev) && !self.seats.contains(&Some(dev)) && self.lobby_join(dev, &mut out) {
            return out;
        }
        // concept: on the lobby another local player's ○ leaves its seat (held open here for another pad), not the lobby
        if k.back && self.screen == Screen::Lobby && self.online() && let Some(p) = (0..4).find(|&p| self.seats[p] == Some(dev)).filter(|&p| self.droppable(p)) {
            self.names.set(dev, None);
            self.seats[p] = Some(Dev::Open);
            self.unready(p);
            out.push(Sound(LEAVE_SOUND));
            return out;
        }
        // F10: a cup's select (its two entrants only)
        if self.tour_pick_step(dev, k, &mut out) {
            return out;
        }
        // concept: the local select is one screen; the strip under it is the confirm rows, the others keep picking
        let screen = if self.screen == Screen::Confirm && !self.online() && !self.drives_foot(dev) { Screen::Chars } else { self.screen };
        match screen {
            Screen::Main => self.main_step(dev, k, &mut out),
            Screen::Display | Screen::Graphics | Screen::Advanced | Screen::Sound | Screen::ModSettings | Screen::TouchControls | Screen::Gameplay => {
                // (an open dropdown takes ↑ ↓ even on a row that's never picked: Base Disc)
                let was = self.sel;
                if self.editing.is_none() && self.listing.is_none() {
                    step_rows(k, options::page(self.screen).len(), &mut self.sel, &mut out);
                }
                self.step_page(k, &mut out);
                // B840: the cursor moved: its row centred; else (a tap, a value stepped) the rows stay put
                self.rows_top = if self.sel != was { options::page_top(self) } else { options::page_view(self) };
            }
            Screen::Controls => self.controls_step(k, &mut out),
            // F8: Local's mode list: Singles, Doubles, Tournament
            Screen::Mode if !self.online() => self.local_mode_step(dev, k, &mut out),
            Screen::Tournament => self.tour_step(dev, k, &mut out),
            Screen::Gauntlet => self.gauntlet_step(k, &mut out),
            Screen::Challenge => self.challenge_step(k, &mut out),
            // B906: online Match's Singles / Doubles pick
            Screen::Mode if self.quick_picking() && self.hosts(dev) => self.quick_pick_step(k, &mut out),
            Screen::Mode if self.hosts(dev) => {
                if k.up || k.down || k.left || k.right {
                    self.doubles = !self.doubles;
                    out.push(Sound(0));
                }
                if k.ok {
                    self.bots = [false; 4];
                    self.go(Screen::Assign, &mut out);
                } else if k.back && self.online() {
                    self.back_to_online(&mut out);
                } else if k.back {
                    self.sel = self.main_at(home::Row::Local);
                    self.screen = Screen::Main;
                    out.push(Sound(1));
                }
            }
            Screen::Assign => self.assign_step(dev, k, host, &mut out),
            Screen::Chars => self.chars_step(dev, k, &mut out),
            // B451: the umpire picker's rows
            Screen::Confirm if self.drives_foot(dev) && self.picking.is_some() && self.sel == 4 => umpire_picker::step(self, k, &mut out),
            Screen::Confirm if self.drives_foot(dev) && self.picking.is_some() => self.venue_step(k, &mut out),
            Screen::Confirm if self.drives_foot(dev) => self.confirm_rows_step(dev, k, &mut out),
            Screen::Online | Screen::Lobbies | Screen::Lobby | Screen::Code => self.online_step(k, &mut out),
            Screen::Mods => {
                // B383: the search box's ✕ types in place from the keyboard, a pad gets the keyboard on screen
                self.add.pad = matches!(dev, Dev::Pad(_));
                self.mods_step(k, &mut out)
            }
            Screen::Extras => self.extras_step(k, &mut out),
            // a launch waiting on the picks' faces (`previews::picks_drawn`): Back (or the Starting… button) calls it off
            Screen::Playing if k.back => {
                (self.screen, self.sel) = (Screen::Confirm, 0);
                out.push(Sound(1));
            }
            _ => {}
        }
        out
    }
}
