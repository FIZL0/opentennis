//! The Gauntlet's menu behaviour: opening, the pages' presses, the run's steps, the sample pages for shots.

use super::*;
use super::draw::{best_line, value};
use super::super::online::OPEN_TO_ONLINE;

impl Menu {
    /// The main menu's Gauntlet: the kept run's Ladder, else the Setup page.
    pub(in crate::play::main_menu) fn gauntlet_open(&mut self, out: &mut Vec<Effect>) {
        let s = saved();
        // F54: Friends here: the doubles run, player 2 your partner (they join on the select)
        let co_op = self.co_op();
        if co_op && !self.gauntlet.doubles {
            (self.gauntlet.doubles, self.gauntlet.run, self.gauntlet.best, self.gauntlet.over) = (true, None, None, None);
        }
        if self.gauntlet.run.is_none() {
            // F37: the last format's kept run, else the other's (a run under way is never hidden behind a Setup page)
            let d = self.gauntlet.doubles;
            if !co_op && s.of(d).0.is_none() && s.of(!d).0.is_some() {
                self.gauntlet.doubles = !d;
                self.gauntlet.best = None;
            }
            self.gauntlet.run = s.of(self.gauntlet.doubles).0;
        }
        self.gauntlet.best = self.gauntlet.best.or(s.of(self.gauntlet.doubles).1);
        // F30: a kept run's mod character removed since: the run carries on without it
        self.gauntlet_heal();
        self.gauntlet.page = if self.gauntlet.run.is_some() { Page::Ladder } else { Page::Setup };
        self.go(Screen::Gauntlet, out);
    }

    pub(super) fn gauntlet_home(&mut self, out: &mut Vec<Effect>, sound: u8) {
        (self.screen, self.sel) = (Screen::Main, self.main_at(home::Row::Gauntlet));
        out.push(Effect::Sound(sound));
    }

    pub(in crate::play::main_menu) fn gauntlet_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        // F34: a team-up run's pages answer to the lobby (only the host moves them)
        if self.gauntlet.team && self.team_gauntlet_step(k, out) {
            return;
        }
        // B832a: the Quit the run? pop-up over the Ladder takes every press while it's up
        if self.gauntlet.quit.is_some() {
            return self.gauntlet_quit_step(k, out);
        }
        // F28: the Offbeat Rules box over the Setup page takes every press while it's up
        if self.gauntlet.page == Page::Setup && self.gauntlet_rules_step(k, out) {
            return;
        }
        // F27: △ on Setup or the Ladder: Open to online, a buddy joining as your partner
        if k.card && !self.gauntlet.team && self.gauntlet.page != Page::Over {
            return self.open_to_online(crate::net::TEAM_GAUNTLET, out);
        }
        match self.gauntlet.page {
            Page::Setup => self.gauntlet_setup_step(k, out),
            // F37: □ / Tab on the Ladder: the other format's run (or its Setup page)
            Page::Ladder if k.page && !self.gauntlet.team => self.gauntlet_format(!self.gauntlet.doubles, out),
            // B832c: Select / C on the Ladder: the character select again, to change your picks for the run
            Page::Ladder if k.hand && !self.gauntlet.team => self.gauntlet_rung_pick(out),
            Page::Ladder => {
                super::super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..default() }, 2, &mut self.sel, out);
                if k.back {
                    // B832a: Quit asks first: keep the run, end it and delete its save, or stay
                    self.gauntlet_quit_open(out);
                } else if k.ok && self.sel == 0 {
                    self.gauntlet_rung_play(out);
                } else if k.ok {
                    self.gauntlet_end(None, out);
                }
            }
            Page::Over => {
                super::super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..default() }, 3, &mut self.sel, out);
                if k.back || k.ok && self.sel == 2 {
                    self.gauntlet.over = None;
                    self.gauntlet_home(out, if k.ok { 2 } else { 1 });
                } else if k.ok && self.sel == 0 {
                    // the same start, character and length again
                    self.gauntlet_begin(out);
                } else if k.ok {
                    self.gauntlet.page = Page::Setup;
                    self.go(Screen::Gauntlet, out);
                }
            }
        }
    }

    fn gauntlet_setup_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        if !self.gauntlet.team {
            return self.gauntlet_local_setup_step(k, out);
        }
        if k.name {
            return self.gauntlet_play(out);
        }
        super::super::step_rows(k, self.gauntlet_setup_rows().len(), &mut self.sel, out);
        if k.back {
            return self.gauntlet_home(out, 1);
        }
        let row = self.gauntlet_setup_row();
        // ←→ (✕ or a tap: the next) change a row's value; ✕ on Start starts; □ / Tab: Singles / Doubles (F37)
        let step = if k.left { -1 } else if k.right || k.ok && row != SetupRow::Go { 1 } else { 0 };
        if !self.gauntlet.team && (k.page || step != 0 && row == SetupRow::Format) {
            return self.gauntlet_format(!self.gauntlet.doubles, out);
        }
        let n = self.gauntlet_ladder().len().max(1);
        let g = &mut self.gauntlet;
        if step != 0 && row != SetupRow::Go {
            let turn = |v: usize, n: usize| ((v + n) as i64 + step).rem_euclid(n as i64) as usize;
            match row {
                SetupRow::Start => g.start = turn(g.start.min(n - 1), n),
                _ => g.games = turn(g.games, GAMES.len()),
            }
            out.push(Effect::Sound(0));
        } else if k.ok {
            // F22: the player is picked on the normal roster
            self.contest_gauntlet(out);
        }
    }

    /// F28: a local run's Setup page: ↑↓ go between Format, Start rank, the strip and Start; in the strip ←→ go
    /// between its cells and ✕ (or a tap) steps the chosen one (Offbeat Rules: opens its box, as Select / C does
    /// anywhere on the page); on Format and Start rank ←→ (or ✕) change it; ✕ on Start picks your player.
    fn gauntlet_local_setup_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        if k.back {
            return self.gauntlet_home(out, 1);
        }
        if k.hand {
            return self.gauntlet_rules_open(out);
        }
        if k.name {
            return self.gauntlet_play(out);
        }
        let row = self.gauntlet_setup_row();
        let along = row.in_strip() || row == SetupRow::Go;
        if (k.up || k.down) || along && (k.left || k.right) {
            // B858: the focus follows the page as drawn at this width
            if let Some(to) = self.gauntlet_setup_focus(k).filter(|&t| t != self.sel) {
                self.sel = to;
                out.push(Effect::Sound(0));
            }
            return;
        }
        match row {
            SetupRow::Rules if k.ok => self.gauntlet_rules_open(out),
            SetupRow::Go if k.ok => self.contest_gauntlet(out),
            SetupRow::Format if k.ok || k.left || k.right || k.page => self.gauntlet_format(!self.gauntlet.doubles, out),
            _ if k.page => self.gauntlet_format(!self.gauntlet.doubles, out),
            SetupRow::Start if k.ok || k.left || k.right => {
                let n = self.gauntlet_ladder().len().max(1);
                let g = &mut self.gauntlet;
                g.start = ((g.start.min(n - 1) + n) as i64 + if k.left { -1 } else { 1 }).rem_euclid(n as i64) as usize;
                out.push(Effect::Sound(0));
            }
            r if r.in_strip() && k.ok => {
                self.gauntlet_rule_step(r, false);
                out.push(Effect::Sound(0));
            }
            _ => {}
        }
    }

    /// B858: where ←→↑↓ take the local Setup page's focus, by its lines as drawn (`draw::setup_geo`): ←→ along a line
    /// (the strip's, Play's at its end where it stands beside it), stopping at its ends; ↑↓ to the line above or below
    /// (round from the last to the first, or from the top to Play), onto the cell nearest across, or the strip's first
    /// cell from the list's rows above it. `None`: no move.
    pub(super) fn gauntlet_setup_focus(&self, k: Press) -> Option<usize> {
        let geo = self.gauntlet_setup_geo();
        let sel = self.sel.min(geo.rects.len().checked_sub(1)?);
        let at = geo.lines.iter().position(|l| l.contains(&sel))?;
        let line = &geo.lines[at];
        let col = line.iter().position(|&i| i == sel)?;
        if k.left || k.right {
            let to = if k.left { col.checked_sub(1)? } else { col + 1 };
            return line.get(to).copied();
        }
        if !(k.up || k.down) {
            return None;
        }
        let rows = self.gauntlet_setup_rows();
        let go = rows.iter().position(|r| r.0 == SetupRow::Go);
        if k.down && sel != go? && line.contains(&go?) {
            // the strip's last line with Play beside it: ↓ goes on to Play, the page's last stop
            return go;
        }
        let n = geo.lines.len();
        let next = &geo.lines[if k.up { (at + n - 1) % n } else { (at + 1) % n }];
        let listed = rows.get(sel).is_some_and(|r| !r.0.in_strip() && r.0 != SetupRow::Go);
        if listed && k.down {
            // down from the list's rows: onto the strip's first cell
            return next.first().copied();
        }
        if at == 0 && k.up {
            // up from the top: round to the bottom right, Play
            return next.last().copied();
        }
        let mid = |i: usize| geo.rects[i][0] + geo.rects[i][2] / 2.0;
        let from = mid(sel);
        next.iter().copied().min_by(|&a, &b| (mid(a) - from).abs().total_cmp(&(mid(b) - from).abs()))
    }

    /// B832b: the Setup page's Play button pressed (✕ on it, a tap, or Start anywhere on the page): on to the
    /// player pick, with Play focused.
    fn gauntlet_play(&mut self, out: &mut Vec<Effect>) {
        if let Some(i) = self.gauntlet_setup_rows().iter().position(|r| r.0 == SetupRow::Go) {
            self.sel = i;
        }
        self.contest_gauntlet(out);
    }

    /// F28: the Offbeat Rules box up over the Setup page, on its first rule.
    fn gauntlet_rules_open(&mut self, out: &mut Vec<Effect>) {
        self.rules = Some(0);
        out.push(Effect::Sound(2));
    }

    /// F37: Singles / Doubles: the pages show that format's kept run (its Ladder) or its Setup page, and its best.
    pub(in crate::play::main_menu) fn gauntlet_format(&mut self, doubles: bool, out: &mut Vec<Effect>) {
        let s = saved();
        let g = &mut self.gauntlet;
        let page = g.page;
        (g.doubles, g.over) = (doubles, None);
        (g.run, g.best) = s.of(doubles);
        self.gauntlet_heal();
        let g = &mut self.gauntlet;
        g.page = if g.run.is_some() { Page::Ladder } else { Page::Setup };
        if g.page != page {
            self.sel = 0;
        }
        out.push(Effect::Sound(0));
    }

    /// The roster's pick made: a new run from the Setup page, or (a run under way) this rung's match on it.
    pub(in crate::play::main_menu) fn gauntlet_begin_picked(&mut self, out: &mut Vec<Effect>) {
        if self.gauntlet.run.is_some() {
            return self.gauntlet_rung_picked(out);
        }
        self.gauntlet_begin(out);
    }

    /// B832c: Play on the Ladder: this rung's match straight away, on the characters the run already has (picked once
    /// when it began, or changed since with Select on the Ladder).
    fn gauntlet_rung_play(&mut self, out: &mut Vec<Effect>) {
        // F30: a mod character uninstalled while the menu was up
        self.gauntlet_heal();
        self.gauntlet_launch(out);
    }

    /// F26: Select on the Ladder (B832c; Play before it): the normal character select on the run's latest pick (keep it or change it), the
    /// opponent this rung's computer player, locked.
    pub(super) fn gauntlet_rung_pick(&mut self, out: &mut Vec<Effect>) {
        // F30: a mod character uninstalled while the menu was up
        self.gauntlet_heal();
        let Some(r) = self.gauntlet.run.as_ref() else { return };
        let (you, swap, foe, mate, mate_swap) = (r.you.clone(), r.swap, r.foe.clone(), r.mate.clone(), r.mate_swap);
        let pair = r.pair.clone();
        (self.gauntlet.you, self.gauntlet.costume, self.gauntlet.swap) = (self.gauntlet_who(&you.0), you.1, swap);
        if let Some(m) = &mate {
            // F37: the partner as the run last had it
            (self.gauntlet.partner, self.gauntlet.partner_costume, self.gauntlet.partner_swap) = (self.gauntlet_who(&m.0), m.1, mate_swap);
        }
        self.contest_gauntlet(out);
        match (mate, pair) {
            (Some(_), Some(pair)) => {
                self.gauntlet_put(2, &foe);
                self.gauntlet_put(3, &pair);
            }
            _ => self.gauntlet_put(1, &foe),
        }
    }

    /// F30: seat `p` on a run's character and costume, ready (a disc character or a mod character).
    fn gauntlet_put(&mut self, p: usize, (c, costume): &(Char, usize)) {
        let w = self.gauntlet_face(c);
        self.players[p] = Player { ready: true, tab: self.players[p].tab, ..default() };
        self.put(p, Some(w));
        self.players[p].costume = (*costume).min(self.costumes(w).saturating_sub(1));
    }

    /// F26: this rung's pick readied: the run keeps it (Random: drawn now), the computer player drawn again if it was
    /// on your new character, the run saved, the match launched.
    fn gauntlet_rung_picked(&mut self, out: &mut Vec<Effect>) {
        let l = self.gauntlet_ladder();
        let ch = self.gauntlet.you.and_then(|w| self.gauntlet_char(w));
        let mate = self.gauntlet.partner.and_then(|w| self.gauntlet_char(w));
        let g = &mut self.gauntlet;
        let Some(r) = g.run.as_mut() else { return };
        let costume = if ch.is_some() { g.costume } else { 0 };
        let ch = ch.unwrap_or_else(|| Char::Disc(Dice::new(dice()).below(CHARS)));
        r.you = (ch, costume);
        r.swap = g.swap;
        let mut clash = r.foe.0 == r.you.0;
        if r.mate.is_some() {
            // F37: the partner as picked (Random: another than yours, drawn now); a computer player on your side's
            // characters is drawn again
            let k = if mate.is_some() { g.partner_costume } else { 0 };
            r.mate = Some((mate.unwrap_or_else(|| r.other_char(dice())), k));
            r.mate_swap = g.partner_swap;
            clash = r.ours(&r.foe.0) || r.pair.as_ref().is_some_and(|p| r.ours(&p.0));
        }
        if clash {
            r.draw_foe(&l);
        }
        out.push(Effect::GauntletSave);
        self.gauntlet_launch(out);
    }

    /// F22: the roster strip's cells for a Gauntlet run.
    pub(in crate::play::main_menu) fn gauntlet_strip_rows(&self) -> Vec<(&'static str, String)> {
        let l = self.gauntlet_ladder();
        let g = &self.gauntlet;
        let top = l.last().map_or("-".to_string(), |r| rank_name(r.rank).to_string());
        let format = ("FORMAT", if g.doubles && !g.team { "Doubles ladder" } else { "Singles ladder" }.into());
        if !g.team {
            // F28: the run's rules, as Play's confirm strip has them (no Court or Umpire: random at each rung)
            let r = g.run.as_ref().map_or(g.rules, |r| r.rules);
            let n = self.gauntlet_court_players();
            return vec![
                format,
                ("START RANK", value(self, &l, 0)),
                ("SETS", SETS[r.sets.min(SETS.len() - 1)].to_string()),
                ("GAMES", value(self, &l, 1)),
                ("OFFBEAT RULES", r.rules_list(n)),
                (run_rules::MARKERS_CELL.0, run_rules::MARKERS_CELL.1.into()),
            ];
        }
        vec![
            format,
            ("START RANK", value(self, &l, 0)),
            ("GAMES", value(self, &l, 1)),
            ("OPPONENTS", format!("{} rungs to {top}", l.len().saturating_sub(g.start))),
            ("RULE", "One loss ends the run".into()),
            ("BEST", best_line(g.best.as_ref()).trim_start_matches("Best run: ").to_string()),
            (run_rules::MARKERS_CELL.0, run_rules::MARKERS_CELL.1.into()),
        ]
    }

    /// A new run from the Setup page's picks: its Ladder up.
    pub(in crate::play::main_menu) fn gauntlet_begin(&mut self, out: &mut Vec<Effect>) {
        let l = self.gauntlet_ladder();
        let you = self.gauntlet.you.and_then(|w| self.gauntlet_char(w));
        let g = &mut self.gauntlet;
        let games = GAMES[g.games.min(GAMES.len() - 1)];
        // F34: a team-up run's rungs are computer pairs (disc characters)
        let mate = g.partner.and_then(|w| self.gauntlet_char(w));
        // F27: a run opened to online is the host's own: of its format, as alone
        let own = self.net.team.own;
        let g = &mut self.gauntlet;
        let mut run = if g.team && !own {
            Run::team(&l, g.start, (you.as_ref().and_then(Char::disc).unwrap_or(0), g.costume), games, dice())
        } else if g.doubles {
            // F37: you and your partner against the rung's computer pairs
            Run::doubles(&l, g.start, you, mate.clone(), games, dice())
        } else {
            Run::new(&l, g.start, you, games, dice())
        };
        // B794: your costume (a drawn character starts on its first) and hand
        if g.you.is_some() {
            run.you.1 = g.costume;
        }
        run.swap = g.swap;
        if let (Some(m), true) = (run.mate.as_mut(), mate.is_some()) {
            m.1 = g.partner_costume;
        }
        run.mate_swap = g.partner_swap && run.mate.is_some();
        // F28: the Setup page's rules, kept for the whole run (a team-up run's lobby carries none)
        if !g.team {
            run.rules = g.rules;
        }
        g.run = Some(run);
        (g.over, g.page) = (None, Page::Ladder);
        self.go(Screen::Gauntlet, out);
        out.push(Effect::GauntletSave);
    }

    /// The run over: lost by `lost` (yours first), or given up (`None`); the best kept if it beat it.
    pub(in crate::play::main_menu) fn gauntlet_end(&mut self, lost: Option<[i32; 2]>, out: &mut Vec<Effect>) {
        let l = self.gauntlet_ladder();
        let you = self.gauntlet.run.as_ref().and_then(|r| self.gauntlet_who(&r.you.0));
        let mate = self.gauntlet.run.as_ref().and_then(|r| r.mate.as_ref()).map(|m| (self.gauntlet_who(&m.0), m.1));
        let g = &mut self.gauntlet;
        let Some(run) = g.run.take() else { return };
        // F37: Try again keeps the partner too
        if let Some((w, k)) = mate {
            (g.partner, g.partner_costume, g.partner_swap) = (w, k, run.mate_swap);
        }
        // Try again and New start rank begin from this run's picks (a resumed run's too)
        (g.start, g.you, g.costume, g.swap) = (rung_of(&l, run.start), you, run.you.1, run.swap);
        g.games = GAMES.iter().position(|&n| n == run.games).unwrap_or(g.games);
        // F28: and its rules
        if !g.team {
            g.rules = run.rules;
        }
        let b = Best::of(&run, lost.is_some());
        let new_best = b.beats(g.best.as_ref());
        if new_best {
            g.best = Some(b);
        }
        (g.over, g.page) = (Some(Over { run, lost, new_best }), Page::Over);
        self.sel = 0;
        out.extend([Effect::Sound(2), Effect::GauntletSave]);
    }

    /// The next match: you on 1P's controller against the computer player, a random court, one set.
    pub(super) fn gauntlet_launch(&mut self, out: &mut Vec<Effect>) {
        let Some(r) = self.gauntlet.run.as_ref() else { return };
        if r.mate.is_some() && !self.gauntlet.team {
            return self.gauntlet_launch_doubles(out);
        }
        let (picks, swap, games) = (r.match_picks(), r.swap, r.games);
        (self.doubles, self.rematch, self.bots) = (false, false, [false; 4]);
        self.players = [Player::default(); 4];
        for (p, pick) in picks.iter().enumerate() {
            self.gauntlet_put(p, pick);
        }
        // F30: you and the computer player on one mod in one costume: yours its next (a disc character's is in the run)
        if let ((w @ Who::Mod(_), k), true) = (self.pick(0), self.pick(0) == self.pick(1)) {
            self.players[0].costume = (k + 1) % self.costumes(w).max(1);
        }
        self.players[0].swap = swap;
        self.seats = [Some(self.p1.unwrap_or(Dev::Keys)), None, None, None];
        (self.court, self.sets, self.games) = (COURTS, 0, games);
        self.roll = dice();
        if self.umpire as usize > UMPIRES {
            self.umpire = UMPIRES as u8;
        }
        self.gauntlet_rules_apply();
        self.gauntlet.playing = true;
        self.screen = Screen::Playing;
        out.extend([Effect::Sound(2), Effect::Launch]);
    }

    /// F37: a doubles run's match: you and your partner (a computer player, or the second human on its device) against
    /// the rung's computer pair, a random court, one set.
    fn gauntlet_launch_doubles(&mut self, out: &mut Vec<Effect>) {
        let Some(r) = self.gauntlet.run.as_ref() else { return };
        let (picks, swaps, games) = (r.doubles_picks(), [r.swap, r.mate_swap], r.games);
        (self.doubles, self.rematch, self.bots) = (true, false, [false; 4]);
        self.players = [Player::default(); 4];
        for (p, pick) in picks.iter().enumerate() {
            self.gauntlet_put(p, pick);
        }
        // a mod character twice in one costume: the later one's next
        for p in 1..4 {
            if let (w @ Who::Mod(_), k) = self.pick(p)
                && (0..p).any(|q| self.pick(q) == (w, k))
            {
                self.players[p].costume = (k + 1) % self.costumes(w).max(1);
            }
        }
        (self.players[0].swap, self.players[1].swap) = (swaps[0], swaps[1]);
        let p1 = self.p1.unwrap_or(Dev::Keys);
        let mate_dev = self.gauntlet.partner_dev.filter(|&d| d != p1);
        self.seats = [Some(p1), mate_dev, None, None];
        (self.court, self.sets, self.games) = (COURTS, 0, games);
        self.roll = dice();
        if self.umpire as usize > UMPIRES {
            self.umpire = UMPIRES as u8;
        }
        self.gauntlet_rules_apply();
        self.gauntlet.playing = true;
        self.screen = Screen::Playing;
        out.extend([Effect::Sound(2), Effect::Launch]);
    }

    /// At the launch: a run's match starts with no earlier result waiting.
    pub(in crate::play::main_menu) fn gauntlet_flags(&self, a: Vec<String>) -> Vec<String> {
        // B834: an offline run's match ends on Next Match / Return to the Menu (a team-up's keeps the online pills)
        crate::play::match_stats::next::set_run(self.gauntlet.playing && !self.gauntlet.team);
        if self.gauntlet.playing {
            save_game::clear_result();
        }
        // F91: past the top rung, the computer players on the climb's override
        let a = self.gauntlet_raised_flags(a);
        // F93: a run's matches play with shot markers off
        self.gauntlet_markers_off(a)
    }

    /// Every frame (`after_result`): back from a run's match, its result taken: a win is a rung up and the Ladder, a
    /// loss the Run over page; a match left before its end ends the run too, as given up (no replaying a match that was
    /// going badly). `true`: it was a run's match.
    pub(in crate::play::main_menu) fn gauntlet_frame(&mut self, out: &mut Vec<Effect>) -> bool {
        if !self.gauntlet.playing || matches!(self.screen, Screen::Playing | Screen::Gauntlet) {
            return false;
        }
        self.gauntlet.playing = false;
        crate::play::match_stats::next::set_run(false);
        let pick = crate::play::match_stats::next::take();
        let result = save_game::take_result().map(|r| (r.winner, [r.games[0].iter().sum(), r.games[1].iter().sum()]));
        self.gauntlet_back(pick, result, out);
        true
    }

    /// B834: back from a run's match with the result screen's `pick` and the match's `result` (winner, each side's
    /// games; none: left before its end): the result goes into the run (saved) as before, then Next Match (or anything
    /// else) goes on to the Ladder or the Run over page, Return to the Menu home with the run left as it is.
    pub(in crate::play::main_menu) fn gauntlet_back(&mut self, pick: Option<crate::play::match_stats::next::Next>, result: Option<(usize, [i32; 2])>, out: &mut Vec<Effect>) {
        self.gauntlet_rules_restore();
        // B904: the second human kept for the next rung, on the controller the match left them on
        self.gauntlet_partner_back();
        // F75: a partner handed back to the computer during the match (or on its end screen) stays a computer partner
        if self.doubles && self.bots[1] && self.seats[1].is_none() {
            self.gauntlet.partner_dev = None;
        }
        (self.screen, self.gauntlet.page, self.sel) = (Screen::Gauntlet, Page::Ladder, 0);
        match result {
            Some((winner, games)) => self.gauntlet_record(winner, games, out),
            None => self.gauntlet_end(None, out),
        }
        if pick == Some(crate::play::match_stats::next::Next::Menu) {
            self.gauntlet_home(out, 2);
        }
    }

    /// A run's match ended: side `winner` won (0: yours), by `games` (each side's).
    pub(in crate::play::main_menu) fn gauntlet_record(&mut self, winner: usize, games: [i32; 2], out: &mut Vec<Effect>) {
        if winner != 0 {
            return self.gauntlet_end(Some(games), out);
        }
        let l = self.gauntlet_ladder();
        let Some(r) = self.gauntlet.run.as_mut() else { return };
        r.won(&l, games);
        (self.gauntlet.page, self.sel) = (Page::Ladder, 0);
        out.push(Effect::GauntletSave);
    }

    pub(in crate::play::main_menu) fn gauntlet_legend(&self) -> Vec<(super::super::legend::Act, &'static str)> {
        if let Some(v) = self.gauntlet_quit_legend() {
            return v;
        }
        use super::super::legend::Act as L;
        match self.gauntlet.page {
            Page::Setup if self.gauntlet.team => vec![(L::UpDown, "Move"), (L::Ok, "Start"), (L::Back, "Back")],
            // F28: the rules box up
            Page::Setup if self.rules.is_some() => vec![(L::UpDown, "Move"), (L::Ok, "Change"), (L::Back, "Close")],
            Page::Setup if self.gauntlet_setup_row().in_strip() => {
                let ok = if self.gauntlet_setup_row() == SetupRow::Rules { "Open" } else { "Change" };
                vec![(L::Move, "Move"), (L::Ok, ok), (L::Hand, "Rules"), (L::Card, OPEN_TO_ONLINE), (L::Back, "Back")]
            }
            Page::Setup if self.gauntlet_setup_row() != SetupRow::Go => vec![(L::UpDown, "Move"), (L::LeftRight, "Change"), (L::Card, OPEN_TO_ONLINE), (L::Back, "Back")],
            Page::Setup => vec![(L::UpDown, "Move"), (L::Ok, "Play"), (L::Card, OPEN_TO_ONLINE), (L::Back, "Back")],
            Page::Ladder if self.gauntlet.team && self.net.team.own => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Lobby")],
            Page::Ladder if self.gauntlet.team => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Give up")],
            Page::Over if self.gauntlet.team => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Lobby")],
            Page::Ladder => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Hand, "Characters"), (L::Page, "Singles / Doubles"), (L::Card, OPEN_TO_ONLINE), (L::Back, "Quit")],
            Page::Over => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Main menu")],
        }
    }
}

/// The faces Gauntlet's pages show: yours and the next computer player's, or the run's that ended.
pub(in crate::play::main_menu) fn faces(m: &Menu) -> Vec<Who> {
    let g = &m.gauntlet;
    let r = match g.page {
        Page::Over => g.over.as_ref().map(|o| &o.run),
        _ => g.run.as_ref(),
    };
    let mut v: Vec<Who> = r.map(|r| [&r.you.0, &r.foe.0].into_iter().chain(r.pair.as_ref().map(|p| &p.0)).chain(r.mate.as_ref().map(|p| &p.0)).map(|c| m.gauntlet_face(c)).collect()).unwrap_or_default();
    if g.page == Page::Setup {
        v.extend(g.you);
        v.extend(g.partner.filter(|_| g.doubles));
    }
    v
}

/// `HST_MENU=gauntlet-…` shots: `-setup`, `-ladder` (three wins in), `-over` (lost the fourth, a new best); F30:
/// `-roster-mods` (1P on the first mod character) and `-ladder-mods` (the next computer player a mod character); F37:
/// `-setup-doubles`, `-roster-doubles`, `-ladder-doubles` and `-over-doubles`, a doubles run's (partner Kaito); F28:
/// `-rules` after any of them, the run with rules set (3 sets, Bounce and Turbo), on Setup the
/// Offbeat Rules cell chosen, and `-rules-box` its box up.
pub(in crate::play::main_menu) fn sample(m: &mut Menu, screen: &str) {
    let rules = screen.contains("-rules");
    let boxed = screen.ends_with("-rules-box");
    let screen = &*screen.replace("-rules-box", "").replace("-rules", "");
    if rules {
        let offbeat = crate::play::offbeat::Offbeat { irregular: true, turbo: true, ..default() };
        m.gauntlet.rules = RunRules { sets: 1, offbeat, first_serve: 0, mods: true };
    }
    sample_page(m, screen);
    if rules && m.gauntlet.page == Page::Setup && m.contest.is_none() {
        m.sel = m.gauntlet_setup_rows().iter().position(|r| r.0 == SetupRow::Rules).unwrap_or(0);
        m.rules = boxed.then_some(0);
    }
}

fn sample_page(m: &mut Menu, screen: &str) {
    let doubles = screen.ends_with("-doubles");
    let screen = &*screen.replace("-doubles", "");
    m.gauntlet.doubles = doubles;
    if doubles {
        (m.gauntlet.partner, m.gauntlet.partner_costume) = (Some(Who::Disc(3)), 0);
    }
    let mut l = m.gauntlet_ladder();
    if l.len() < 6 {
        // no disc table (a test): a ladder of five ranks
        l = (0..5u8).map(|r| Rung { rank: r * 2, picks: vec![(Char::Disc(r as usize * 2), 0), (Char::Disc(r as usize * 2 + 1), 5)] }).collect();
    }
    let g = &mut m.gauntlet;
    (g.start, g.you, g.games) = (2.min(l.len() - 1), Some(Who::Disc(6)), 1);
    if screen == "gauntlet-setup" || screen.starts_with("gauntlet-roster") {
        g.best = Some(Best { wins: 5, start: l[0].rank, top: l[5.min(l.len() - 1)].rank });
        if screen == "gauntlet-roster-mods" {
            let first = m.gauntlet_mods().first().and_then(|f| m.gauntlet_who(&Char::Mod(f.id.clone())));
            m.gauntlet.you = first.or(m.gauntlet.you);
        }
        if screen.starts_with("gauntlet-roster") {
            m.contest_gauntlet(&mut Vec::new());
        }
        return;
    }
    let mut r = if doubles { Run::doubles(&l, 2, Some(Char::Disc(6)), Some(Char::Disc(3)), 4, 11) } else { Run::new(&l, 2, Some(Char::Disc(6)), 4, 11) };
    r.rules = m.gauntlet.rules;
    for score in [[4, 2], [4, 3], [5, 3]] {
        r.won(&l, score);
    }
    if screen == "gauntlet-ladder-mods" {
        let modded = |p: &&(Char, usize)| matches!(p.0, Char::Mod(_));
        if let Some(p) = l[rung_of(&l, r.rank)].picks.iter().find(modded).or(l.iter().flat_map(|x| &x.picks).find(modded)) {
            r.foe = p.clone();
        }
    }
    let g = &mut m.gauntlet;
    g.best = Some(Best { wins: 2, start: l[0].rank, top: l[2].rank });
    if screen == "gauntlet-over" {
        let b = Best::of(&r, true);
        (g.best, g.over, g.page) = (Some(b), Some(Over { run: r, lost: Some([2, 4]), new_best: true }), Page::Over);
    } else {
        (g.run, g.page) = (Some(r), Page::Ladder);
    }
}

