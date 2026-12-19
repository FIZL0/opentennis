//! F22: Challenge and Gauntlet pick on the normal character select (the roster, B368) instead of their own flat
//! Character / Costume rows. 1P's column picks; in a doubles Challenge 2P is your computer partner, picked by 1P after
//! its own pick (as the original's Challenge does); the opponents' columns are the match's, locked and ready. The strip
//! under the columns shows the match's conditions instead of the local match settings. A character the match doesn't
//! allow (not owned yet, past the match's grade limit; a mod in Challenge or Gauntlet) is greyed and can't be readied.
//!
//! `HST_MENU=challenge-roster` / `challenge-roster-doubles` / `gauntlet-roster` (for `--shot`s).

use bevy::prelude::*;

use super::frame::{self, CAPTION, Geo, PANEL, RULE};
use super::{CHARS, COSTUMES, Dev, Draw, Effect, GRID, Menu, Player, Press, Screen, Text, WHITE, Who, dice};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Contest {
    Challenge,
    Gauntlet,
    /// F58: a Daily challenge tier (`daily_challenge::pick`).
    Daily,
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
        // F87: a page opened with Online on: the lobby is its character select
        if self.club_lobby_at_select(crate::net::TEAM_CHALLENGE, out) {
            return;
        }
        let c = &self.challenge;
        let Some(t) = c.table.get(c.at).cloned() else { return };
        let (you, partner, swaps, partner_picked) = (c.you, c.partner, c.swaps, c.partner_picked);
        // F54: Friends here plays every match as doubles, player 2 your partner
        let co_op = self.co_op();
        let t = if co_op { super::challenge_screen::co_op_match(t) } else { t };
        self.contest_seat(t.doubles);
        self.contest_put(0, you, false);
        self.players[0].swap = swaps[0];
        let mut q = 1;
        if t.doubles {
            // a partner never picked starts as any seat entering the select does: on the Random card
            if partner_picked {
                self.contest_put(1, partner, false);
            } else {
                self.players[1] = Player::fresh();
            }
            self.players[1].swap = swaps[1];
            q = 2;
        }
        for o in &t.opponents {
            if q < 4 {
                self.contest_put(q, (o.character() as usize, o.costume.map_or(0, usize::from)), true);
                q += 1;
            }
        }
        if co_op {
            self.co_op_reseat();
        }
        self.contest = Some(Contest::Challenge);
        self.go(Screen::Chars, out);
        out.push(Effect::Sound(2));
    }

    /// Opens the roster for a Gauntlet run: singles, 1P picks (Random allowed), the opponent a Random card (drawn at
    /// each rung).
    pub(super) fn contest_gauntlet(&mut self, out: &mut Vec<Effect>) {
        // F87: a page opened with Online on: the lobby is its character select
        if self.club_lobby_at_select(crate::net::TEAM_GAUNTLET, out) {
            return;
        }
        // F37: a doubles run seats your partner beside you
        let doubles = self.gauntlet.doubles && !self.gauntlet.team;
        self.contest_seat(doubles);
        match self.gauntlet.you {
            Some(Who::Disc(c)) => self.contest_put(0, (c, self.gauntlet.costume), false),
            // F30: a mod character, on its costume
            Some(w @ Who::Mod(_)) => {
                self.players[0] = Player::default();
                self.put(0, Some(w));
                self.players[0].costume = self.gauntlet.costume.min(self.costumes(w).saturating_sub(1));
            }
            None => self.players[0] = Player { random: true, ..default() },
        }
        self.players[0].swap = self.gauntlet.swap;
        self.players[1] = Player { random: true, ready: true, ..default() };
        if doubles {
            self.gauntlet_partner_seat();
        }
        self.contest = Some(Contest::Gauntlet);
        self.go(Screen::Chars, out);
        out.push(Effect::Sound(2));
    }

    pub(super) fn contest_seat(&mut self, doubles: bool) {
        self.contest_was = Some(Was { doubles: self.doubles, seats: self.seats, bots: self.bots, players: self.players, rematch: self.rematch });
        self.doubles = doubles;
        self.players = [Player::default(); 4];
        self.seats = [Some(self.p1.unwrap_or(Dev::Keys)), None, None, None];
        self.bots = [false, true, true, true];
        self.scroll = default();
    }

    pub(super) fn contest_put(&mut self, p: usize, (ch, costume): (usize, usize), ready: bool) {
        let cursor = GRID.iter().position(|g| g.0 == ch).unwrap_or(0);
        self.players[p] = Player { cursor, costume, ready, tab: self.players[p].tab, ..default() };
    }

    /// The seats the match fixes (the opponents): no one moves or unreadies them.
    pub(super) fn contest_locked(&self, p: usize) -> bool {
        match self.contest {
            Some(Contest::Challenge) => p >= if self.doubles { 2 } else { 1 },
            Some(Contest::Gauntlet | Contest::Daily) => p >= if self.doubles { 2 } else { 1 },
            None => false,
        }
    }

    /// B1172: whether a second player may take seat `p` on the select: no opponent's locked seat (B1172a), nor a Challenge
    /// partner's without Friends here, the only way player 2 gets that seat (B1173, `co_op_seat_step`).
    pub(super) fn contest_joinable(&self, p: usize) -> bool {
        !self.contest_locked(p) && (self.contest != Some(Contest::Challenge) || self.co_op())
    }

    /// Whether tile `cell` (a character, `None` the Random card) is closed to seat `p` in this pick: greyed on the
    /// roster and refused on ✕.
    pub(super) fn contest_barred(&self, p: usize, cell: Option<Who>) -> bool {
        match self.contest {
            _ if self.contest_locked(p) => false,
            // the partner's Random card draws from the characters the match allows
            Some(Contest::Challenge) if cell.is_none() => p == 0,
            Some(Contest::Challenge) => !matches!(cell, Some(Who::Disc(ch)) if self.challenge.allowed(ch)),
            // F30: any of this machine's mod characters (not a team-up's: the lobby's other machines may not have it)
            Some(Contest::Gauntlet) => matches!(cell, Some(Who::Mod(i)) if self.gauntlet.team || i >= self.own_mods() || self.mods[i].costume_of.is_some()),
            Some(Contest::Daily) => self.daily_barred(cell),
            None => false,
        }
    }

    /// A press on the roster while it is a Challenge / Gauntlet pick; true when it is handled here.
    pub(super) fn contest_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(kind) = self.contest else { return false };
        // nobody joins, no Singles / Doubles swap, no strip to move down to
        if kind == Contest::Gauntlet && self.gauntlet_partner_join(dev, k, out) {
            return true;
        }
        if kind == Contest::Daily && self.daily_partner_join(dev, k, out) {
            return true;
        }
        // F54: a Friends here Challenge: player 2's ✕ takes the partner's card, ○ leaves it
        if kind == Contest::Challenge && self.co_op_seat_step(dev, k, out) {
            return true;
        }
        if !self.seats.contains(&Some(dev)) || k.page {
            return true;
        }
        let Some(p) = self.driven(dev) else { return true };
        if k.down && self.players[p].ready {
            return true;
        }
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
        if kind == Contest::Challenge && k.ok && p > 0 && self.players[p].random && !self.players[p].ready {
            // the partner's Random card: an allowed character drawn onto the card, readied below as a picked one
            let Some(pick) = self.contest_partner_draw(dice()) else {
                out.push(Effect::Sound(1));
                return true;
            };
            let swap = self.players[p].swap;
            self.contest_put(p, pick, false);
            self.players[p].swap = swap;
        }
        let pl = self.players[p];
        let cell = if pl.random { None } else { Some(self.who(p)) };
        if kind == Contest::Challenge && !pl.ready && (k.prev || k.next) {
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
        if kind != Contest::Challenge && p == 0 && k.ok && !k.name && !pl.ready && self.doubles {
            self.gauntlet_you_ready(out);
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
                self.challenge.swaps[0] = self.players[0].swap;
                if self.doubles {
                    self.challenge.partner = pick(1);
                    self.challenge.swaps[1] = self.players[1].swap;
                    self.challenge.partner_picked = true;
                }
                self.contest = None;
                self.challenge_start_picked(out);
            }
            Contest::Gauntlet => {
                let you = (!self.players[0].random).then(|| (self.who(0), self.players[0].costume));
                // F30: a mod character plays as itself
                self.gauntlet.you = you.map(|y| y.0);
                // a mod's costume on a disc character (a costume pack) stays out of the Gauntlet
                self.gauntlet.costume = you.map_or(0, |y| if matches!(y.0, Who::Mod(_)) || y.1 < COSTUMES { y.1 } else { 0 });
                self.gauntlet.swap = self.players[0].swap;
                if self.doubles {
                    self.gauntlet_partner_picked();
                }
                self.contest = None;
                self.gauntlet_begin_picked(out);
            }
            Contest::Daily => {
                self.contest = None;
                self.daily_picked(out);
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
            Some(Contest::Daily) => self.daily_pick_left(),
            None => {}
        }
        out.push(Effect::Sound(1));
    }

    /// The partner's Random card in a doubles Challenge: a character the match allows, another than yours where there
    /// is one, on a costume this save owns.
    fn contest_partner_draw(&self, seed: u64) -> Option<(usize, usize)> {
        let c = &self.challenge;
        let allowed: Vec<usize> = (0..CHARS).filter(|&ch| c.allowed(ch)).collect();
        let you = self.players[0].char();
        let others: Vec<usize> = allowed.iter().copied().filter(|&ch| ch != you).collect();
        let from = if others.is_empty() { &allowed } else { &others };
        let ch = *from.get((seed % from.len().max(1) as u64) as usize)?;
        let own = c.owned_costumes(ch);
        let n = own.len().max(1) as u64;
        Some((ch, own.get((seed / from.len() as u64 % n) as usize).copied().unwrap_or(0)))
    }

    /// Whether the legend offers Costume (L1 / R1) to seat `p` in this pick (`None`: not a pick, the roster's own
    /// rule): in a Challenge only a character with more than one costume owned.
    #[cfg(test)]
    pub(super) fn contest_costume_hint(&self, p: usize) -> Option<bool> {
        match self.contest? {
            Contest::Challenge => Some(match self.cell(p) {
                Some(Who::Disc(ch)) => self.challenge.owned_costumes(ch).len() > 1,
                _ => false,
            }),
            Contest::Gauntlet | Contest::Daily => None,
        }
    }

    /// The top bar's title on the roster.
    pub(super) fn contest_title(&self) -> Option<String> {
        match self.contest? {
            Contest::Challenge => Some(self.challenge.title()),
            Contest::Gauntlet => Some("Gauntlet - pick your player".into()),
            Contest::Daily => Some(self.daily_pick_title()),
        }
    }

    /// A computer card's header in this pick: who it is to you ("Opponent", "Partner") and what sets it.
    pub(super) fn contest_owner(&self, p: usize) -> Option<(&'static str, &'static str)> {
        let kind = self.contest?;
        Some(match (kind, self.contest_locked(p)) {
            (Contest::Gauntlet, true) => ("Opponent", "Drawn at each rung"),
            (Contest::Gauntlet, false) => ("Partner", "Computer partner"),
            (Contest::Daily, true) => ("Opponent", "Set by today's tier"),
            (_, true) => ("Opponent", "Set by the match"),
            (_, false) => ("Partner", "Computer partner"),
        })
    }

    /// The strip's cells: the match's conditions.
    pub(super) fn contest_cells(&self, text: &Text) -> Vec<(&'static str, String)> {
        match self.contest {
            Some(Contest::Challenge) => self.challenge.strip_rows(self, text),
            Some(Contest::Gauntlet) => self.gauntlet_strip_rows(),
            Some(Contest::Daily) => self.daily_strip_rows(text),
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

/// B794: a Challenge pick open on the roster for tests: a one-match table (doubles or singles) on a new save (Bea and
/// Cody owned, four costumes each), 1P on Bea.
#[cfg(test)]
pub(super) fn challenge_sample(m: &mut Menu, doubles: bool) {
    use crate::play::challenge::Progress;
    use hst_data::challenge::{Match, Opponent};
    let foe = |ai_row| Opponent { ai_row, formation: 0, costume: Some(1), handicap: None, weak_row: None };
    let mut opponents = vec![foe(4)];
    if doubles {
        opponents.push(foe(5));
    }
    let t = vec![Match { id: 0, rank: 0, wins_needed: 1, needs: [None, None], doubles, court: None, sets: 1, games: 4, grade: None, handicap: None, reward: None, fixed_camera: false, markers_off: false, opponents }];
    m.challenge.progress = Some(Progress::new(&t));
    m.challenge.table = std::sync::Arc::new(t);
    (m.challenge.at, m.challenge.you) = (0, (0, 0));
    m.contest_challenge(&mut Vec::new());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(m: &mut Menu, out: &mut Vec<Effect>) {
        out.extend(m.step(Dev::Keys, Press { ok: true, ..default() }));
    }

    /// B794: a costume (L1 / R1) and a hand (Select) picked on the roster reach the launched match's players, for a
    /// Challenge and a Gauntlet run; the Gauntlet keeps them for the run's next match and for Try again.
    #[test]
    fn contest_picks_keep_costume_and_hand() {
        let mut m = Menu::default();
        challenge_sample(&mut m, false);
        m.step(Dev::Keys, Press { next: true, ..default() });
        m.step(Dev::Keys, Press { hand: true, ..default() });
        let costume = m.players[0].costume;
        assert_ne!(costume, 0);
        assert!(m.players[0].swap);
        let mut out = Vec::new();
        ready(&mut m, &mut out);
        assert!(out.contains(&Effect::Launch), "{out:?}");
        assert_eq!((m.players[0].char(), m.players[0].costume, m.players[0].swap), (0, costume, true));
        // the next pick starts on them again
        m.challenge.playing = false;
        m.contest_challenge(&mut Vec::new());
        assert_eq!((m.players[0].costume, m.players[0].swap), (costume, true));

        let mut m = Menu::default();
        m.gauntlet.you = Some(Who::Disc(3));
        m.contest_gauntlet(&mut Vec::new());
        assert_eq!(m.players[0].char(), 3);
        m.step(Dev::Keys, Press { next: true, ..default() });
        m.step(Dev::Keys, Press { hand: true, ..default() });
        let costume = m.players[0].costume;
        assert_ne!(costume, 0);
        let mut out = Vec::new();
        ready(&mut m, &mut out);
        let run = m.gauntlet.run.clone().expect("a run");
        assert_eq!((run.you.clone(), run.swap), ((super::super::gauntlet::Char::Disc(3), costume), true));
        m.sel = 0;
        m.gauntlet_step(Press { ok: true, ..default() }, &mut out);
        // F26: the rung's character select opens on the kept pick
        assert_eq!((m.players[0].char(), m.players[0].costume, m.players[0].swap), (3, costume, true));
        ready(&mut m, &mut out);
        assert!(out.contains(&Effect::Launch));
        assert_eq!((m.players[0].char(), m.players[0].swap), (3, true));
        // the picked costume, unless the computer player wears it on the same character
        let want = if run.foe == run.you { (costume + 1) % COSTUMES } else { costume };
        assert_eq!(m.players[0].costume, want);
        // the run over: Try again starts on the same pick
        (m.screen, m.sel) = (Screen::Gauntlet, 1);
        m.gauntlet.playing = false;
        m.gauntlet_step(Press { ok: true, ..default() }, &mut out);
        assert_eq!((m.gauntlet.you, m.gauntlet.costume, m.gauntlet.swap), (Some(Who::Disc(3)), costume, true));
    }

    /// B794: a doubles Challenge's partner never picked starts on the Random card, which draws a character the match
    /// allows (not yours); once picked, the next pick starts on it.
    #[test]
    fn challenge_partner_starts_fresh() {
        let mut m = Menu::default();
        challenge_sample(&mut m, true);
        assert!(m.players[1].random && !m.players[1].ready);
        assert!(!m.contest_barred(1, None) && m.contest_barred(0, None));
        let mut out = Vec::new();
        m.step(Dev::Keys, Press { ok: true, ..default() });
        assert!(m.players[0].ready);
        // the partner's hand too
        m.step(Dev::Keys, Press { hand: true, ..default() });
        assert!(m.players[1].swap);
        ready(&mut m, &mut out);
        assert!(m.players[1].swap && !m.players[0].swap, "the partner's hand in the match");
        assert!(out.contains(&Effect::Launch), "{out:?}");
        assert_eq!(m.players[1].char(), 1, "Cody, the one other owned character");
        assert!(m.challenge.partner_picked && m.challenge.partner.0 == 1);
        m.challenge.playing = false;
        m.contest_challenge(&mut Vec::new());
        assert!(!m.players[1].random && m.players[1].char() == 1);
    }

    /// B794: the legend's Costume hint in a Challenge follows the costumes owned: none on a character not owned.
    #[test]
    fn challenge_costume_hint_follows_owned() {
        let mut m = Menu::default();
        challenge_sample(&mut m, false);
        assert_eq!(m.contest_costume_hint(0), Some(true));
        m.players[0].cursor = GRID.iter().position(|g| g.0 == 7).unwrap();
        assert_eq!(m.contest_costume_hint(0), Some(false));
        // one costume owned (costume 9 alone): nothing for L1 / R1 to step to
        let ch = 7;
        m.challenge.progress.as_mut().unwrap().owned[hst_data::challenge::Item::Costume9(ch as u8).number()] = true;
        assert_eq!(m.challenge.owned_costumes(ch), [9]);
        assert_eq!(m.contest_costume_hint(0), Some(false));
        m.players[0].random = true;
        assert_eq!(m.contest_costume_hint(0), Some(false));
        assert_eq!(Menu::default().contest_costume_hint(0), None);
    }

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
