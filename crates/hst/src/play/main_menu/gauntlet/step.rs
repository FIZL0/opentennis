//! The Gauntlet's menu behaviour: opening, the pages' presses, the run's steps, the sample pages for shots.

use super::*;
use super::draw::{best_line, value};

impl Menu {
    /// The main menu's Gauntlet: the kept run's Ladder, else the Setup page.
    pub(in crate::play::main_menu) fn gauntlet_open(&mut self, out: &mut Vec<Effect>) {
        let s = saved();
        if self.gauntlet.run.is_none() {
            self.gauntlet.run = s.run;
        }
        self.gauntlet.best = self.gauntlet.best.or(s.best);
        // F30: a kept run's mod character removed since: the run carries on without it
        self.gauntlet_heal();
        self.gauntlet.page = if self.gauntlet.run.is_some() { Page::Ladder } else { Page::Setup };
        self.go(Screen::Gauntlet, out);
    }

    fn gauntlet_home(&mut self, out: &mut Vec<Effect>, sound: u8) {
        (self.screen, self.sel) = (Screen::Main, self.main_at(home::Row::Gauntlet));
        out.push(Effect::Sound(sound));
    }

    pub(in crate::play::main_menu) fn gauntlet_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        // F34: a team-up run's pages answer to the lobby (only the host moves them)
        if self.gauntlet.team && self.team_gauntlet_step(k, out) {
            return;
        }
        match self.gauntlet.page {
            Page::Setup => self.gauntlet_setup_step(k, out),
            Page::Ladder => {
                super::super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..default() }, 2, &mut self.sel, out);
                if k.back {
                    // the run stays kept: Gauntlet goes on from here
                    self.gauntlet_home(out, 1);
                } else if k.ok && self.sel == 0 {
                    self.gauntlet_rung_pick(out);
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
        super::super::step_rows(k, SETUP_ROWS.len(), &mut self.sel, out);
        if k.back {
            return self.gauntlet_home(out, 1);
        }
        let n = self.gauntlet_ladder().len().max(1);
        let g = &mut self.gauntlet;
        // ←→ (✕ or a tap: the next) change a row's value; ✕ on Start starts
        let step = if k.left { -1 } else if k.right || k.ok && self.sel < 2 { 1 } else { 0 };
        if step != 0 && self.sel < 2 {
            let turn = |v: usize, n: usize| ((v + n) as i64 + step).rem_euclid(n as i64) as usize;
            match self.sel {
                0 => g.start = turn(g.start.min(n - 1), n),
                _ => g.games = turn(g.games, GAMES.len()),
            }
            out.push(Effect::Sound(0));
        } else if k.ok {
            // F22: the player is picked on the normal roster
            self.contest_gauntlet(out);
        }
    }

    /// The roster's pick made: a new run from the Setup page, or (a run under way) this rung's match on it.
    pub(in crate::play::main_menu) fn gauntlet_begin_picked(&mut self, out: &mut Vec<Effect>) {
        if self.gauntlet.run.is_some() {
            return self.gauntlet_rung_picked(out);
        }
        self.gauntlet_begin(out);
    }

    /// F26: Play on the Ladder: the normal character select on the run's latest pick (keep it or change it), the
    /// opponent this rung's computer player, locked.
    fn gauntlet_rung_pick(&mut self, out: &mut Vec<Effect>) {
        // F30: a mod character uninstalled while the menu was up
        self.gauntlet_heal();
        let Some(r) = self.gauntlet.run.as_ref() else { return };
        let (you, swap, foe) = (r.you.clone(), r.swap, r.foe.clone());
        (self.gauntlet.you, self.gauntlet.costume, self.gauntlet.swap) = (self.gauntlet_who(&you.0), you.1, swap);
        self.contest_gauntlet(out);
        self.gauntlet_put(1, &foe);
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
        let g = &mut self.gauntlet;
        let Some(r) = g.run.as_mut() else { return };
        let costume = if ch.is_some() { g.costume } else { 0 };
        let ch = ch.unwrap_or_else(|| Char::Disc(Dice::new(dice()).below(CHARS)));
        r.you = (ch, costume);
        r.swap = g.swap;
        if r.foe.0 == r.you.0 {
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
        vec![
            ("FORMAT", "Singles ladder".into()),
            ("START RANK", value(self, &l, 0)),
            ("GAMES", value(self, &l, 1)),
            ("OPPONENTS", format!("{} rungs to {top}", l.len().saturating_sub(g.start))),
            ("RULE", "One loss ends the run".into()),
            ("BEST", best_line(g.best.as_ref()).trim_start_matches("Best run: ").to_string()),
        ]
    }

    /// A new run from the Setup page's picks: its Ladder up.
    pub(in crate::play::main_menu) fn gauntlet_begin(&mut self, out: &mut Vec<Effect>) {
        let l = self.gauntlet_ladder();
        let you = self.gauntlet.you.and_then(|w| self.gauntlet_char(w));
        let g = &mut self.gauntlet;
        let games = GAMES[g.games.min(GAMES.len() - 1)];
        // F34: a team-up run's rungs are computer pairs (disc characters)
        let mut run = if g.team { Run::team(&l, g.start, (you.as_ref().and_then(Char::disc).unwrap_or(0), g.costume), games, dice()) } else { Run::new(&l, g.start, you, games, dice()) };
        // B794: your costume (a drawn character starts on its first) and hand
        if g.you.is_some() {
            run.you.1 = g.costume;
        }
        run.swap = g.swap;
        g.run = Some(run);
        (g.over, g.page) = (None, Page::Ladder);
        self.go(Screen::Gauntlet, out);
        out.push(Effect::GauntletSave);
    }

    /// The run over: lost by `lost` (yours first), or given up (`None`); the best kept if it beat it.
    pub(in crate::play::main_menu) fn gauntlet_end(&mut self, lost: Option<[i32; 2]>, out: &mut Vec<Effect>) {
        let l = self.gauntlet_ladder();
        let you = self.gauntlet.run.as_ref().and_then(|r| self.gauntlet_who(&r.you.0));
        let g = &mut self.gauntlet;
        let Some(run) = g.run.take() else { return };
        // Try again and New start rank begin from this run's picks (a resumed run's too)
        (g.start, g.you, g.costume, g.swap) = (rung_of(&l, run.start), you, run.you.1, run.swap);
        g.games = GAMES.iter().position(|&n| n == run.games).unwrap_or(g.games);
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
        self.gauntlet.playing = true;
        self.screen = Screen::Playing;
        out.extend([Effect::Sound(2), Effect::Launch]);
    }

    /// At the launch: a run's match starts with no earlier result waiting.
    pub(in crate::play::main_menu) fn gauntlet_flags(&self, a: Vec<String>) -> Vec<String> {
        if self.gauntlet.playing {
            save_game::clear_result();
        }
        a
    }

    /// Every frame (`after_result`): back from a run's match, its result taken: a win is a rung up and the Ladder, a
    /// loss the Run over page; a match left before its end ends the run too, as given up (no replaying a match that was
    /// going badly). `true`: it was a run's match.
    pub(in crate::play::main_menu) fn gauntlet_frame(&mut self, out: &mut Vec<Effect>) -> bool {
        if !self.gauntlet.playing || matches!(self.screen, Screen::Playing | Screen::Gauntlet) {
            return false;
        }
        self.gauntlet.playing = false;
        // the result screen's choice: the run goes on from its own pages whatever it was
        crate::play::match_stats::next::take();
        (self.screen, self.gauntlet.page, self.sel) = (Screen::Gauntlet, Page::Ladder, 0);
        match save_game::take_result() {
            Some(r) => self.gauntlet_record(r.winner, [r.games[0].iter().sum(), r.games[1].iter().sum()], out),
            None => self.gauntlet_end(None, out),
        }
        true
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
        use super::super::legend::Act as L;
        match self.gauntlet.page {
            Page::Setup if self.sel < 2 => vec![(L::UpDown, "Move"), (L::LeftRight, "Change"), (L::Back, "Back")],
            Page::Setup => vec![(L::UpDown, "Move"), (L::Ok, "Start"), (L::Back, "Back")],
            Page::Ladder if self.gauntlet.team => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Give up")],
            Page::Over if self.gauntlet.team => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Lobby")],
            Page::Ladder => vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Save & quit")],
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
    let mut v: Vec<Who> = r.map(|r| [&r.you.0, &r.foe.0].into_iter().chain(r.pair.as_ref().map(|p| &p.0)).map(|c| m.gauntlet_face(c)).collect()).unwrap_or_default();
    if g.page == Page::Setup {
        v.extend(g.you);
    }
    v
}

/// `HST_MENU=gauntlet-…` shots: `-setup`, `-ladder` (three wins in), `-over` (lost the fourth, a new best); F30:
/// `-roster-mods` (1P on the first mod character) and `-ladder-mods` (the next computer player a mod character).
pub(in crate::play::main_menu) fn sample(m: &mut Menu, screen: &str) {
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
    let mut r = Run::new(&l, 2, Some(Char::Disc(6)), 4, 11);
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

