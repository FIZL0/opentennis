//! F58: the Daily challenge's player pick on the normal roster (`Contest::Daily`): before each tier you pick any
//! character (a disc character or one of this machine's mod characters) in any costume, on your last pick; the
//! tier's computer players sit locked in the other team's seats. On the Doubles daily the partner's card is beside
//! yours: a computer partner you pick for after your own pick, or a second human here (their ✕ takes the seat, their
//! ○ before their pick leaves it), Friends here's player 2 already in it.

use super::super::gauntlet::{Char, rank_name};
use super::super::{COSTUMES, Dev, Player, Text, dice};
use super::*;

impl Menu {
    /// ✕ on the next tier: the roster opened for it, you (and the partner) on the last picks, the tier's computer
    /// players locked; F92: a run under way launches it on the run's locked pick instead.
    pub(in crate::play::main_menu) fn daily_pick(&mut self, out: &mut Vec<Effect>) {
        self.daily_today();
        // F59: the tier's mod characters not here yet: downloaded first (the page says so), the roster opened after
        if self.daily_fetch_start(out) {
            return out.push(Effect::Sound(2));
        }
        let Some(s) = self.daily_next_setup() else { return out.push(Effect::Sound(1)) };
        // F92: a run under way plays every tier on the pick its first tier made
        if let Some(lock) = self.daily_locked_pick(s.doubles) {
            return self.daily_play_locked(&s, lock, out);
        }
        let d = &self.net.daily;
        let you = d.you.or_else(|| d.shown().and_then(|r| Some((self.gauntlet_who(&r.you_char())?, r.costume))));
        let mate = d.mate.or_else(|| d.shown().and_then(|r| Some((self.gauntlet_who(&r.partner_char()?)?, 0))));
        let (swap, mate_swap, mate_dev) = (d.swap, d.mate_swap, d.mate_dev);
        self.contest_seat(s.doubles);
        self.daily_seat(0, you);
        self.players[0].swap = swap;
        if s.doubles {
            self.daily_seat(1, mate);
            self.players[1].swap = mate_swap;
            let p1 = self.seats[0];
            self.seats[1] = self.co_op_mate().or(mate_dev).filter(|&m| Some(m) != p1);
        }
        let first = if s.doubles { 2 } else { 1 };
        for (q, c) in s.cpus.iter().enumerate() {
            if first + q < 4 {
                self.contest_put(first + q, (c.character as usize, c.costume.map_or(0, usize::from)), true);
            }
        }
        self.daily_seat_store_foes(first);
        self.contest = Some(super::super::contest::Contest::Daily);
        self.go(Screen::Chars, out);
        out.push(Effect::Sound(2));
    }

    /// F92: the shown run's locked pick, once its first tier was launched: each human's character, costume and hand
    /// (`None`: no run yet, or one of its characters can't be seated here any more, a mod character uninstalled: the
    /// roster opens on what's left).
    fn daily_locked_pick(&self, doubles: bool) -> Option<Vec<(Who, usize, bool)>> {
        let r = self.net.daily.shown()?;
        let mut picks = vec![(r.you_char(), r.costume, r.swap)];
        if doubles {
            picks.push((r.partner_char()?, r.partner_costume, r.partner_swap));
        }
        picks
            .into_iter()
            .map(|(c, k, swap)| {
                let w = self.gauntlet_who(&c)?;
                let ok = match w {
                    Who::Disc(ch) => ch < CHARS,
                    Who::Mod(i) => i < self.own_mods() && !self.daily_barred(Some(w)),
                };
                ok.then_some((w, k.min(self.costumes(w).saturating_sub(1)), swap))
            })
            .collect()
    }

    /// F92: the next tier launched straight on the run's locked pick, no roster: the humans' seats as a pick would
    /// leave them (a second human's device in the partner's seat), the tier's computer players drawn as usual.
    fn daily_play_locked(&mut self, s: &Setup, lock: Vec<(Who, usize, bool)>, out: &mut Vec<Effect>) {
        let mate_dev = self.net.daily.mate_dev;
        self.contest_seat(s.doubles);
        for (p, &(w, costume, swap)) in lock.iter().enumerate() {
            self.players[p] = Player { ready: true, ..Player::default() };
            self.put(p, Some(w));
            (self.players[p].costume, self.players[p].swap) = (costume, swap);
        }
        if s.doubles {
            let p1 = self.seats[0];
            self.seats[1] = self.co_op_mate().or(mate_dev).filter(|&m| Some(m) != p1);
        }
        let d = &mut self.net.daily;
        d.you = Some((lock[0].0, lock[0].1));
        d.swap = lock[0].2;
        if let Some(&(w, k, swap)) = lock.get(1) {
            (d.mate, d.mate_swap) = (Some((w, k)), swap);
        }
        self.daily_launch(out);
    }

    /// Seat `p` on a kept pick (gone, or none: the Random card).
    fn daily_seat(&mut self, p: usize, pick: Option<(Who, usize)>) {
        let pick = pick.filter(|&(w, _)| match w {
            Who::Disc(ch) => ch < CHARS,
            Who::Mod(i) => i < self.own_mods() && !self.daily_barred(Some(w)),
        });
        match pick {
            Some((w, costume)) => {
                self.players[p] = Player::default();
                self.put(p, Some(w));
                self.players[p].costume = costume.min(self.costumes(w).saturating_sub(1));
            }
            None => self.players[p] = Player::fresh(),
        }
    }

    /// Whether roster tile `cell` is closed to your side: another machine's mod character, or a costume pack (it is
    /// its disc character's costumes); F70: on the Stock daily any mod character.
    pub(in crate::play::main_menu) fn daily_barred(&self, cell: Option<Who>) -> bool {
        matches!(cell, Some(Who::Mod(i)) if !self.net.daily.modded || i >= self.own_mods() || self.mods[i].costume_of.is_some())
    }

    /// A press on the Doubles daily's roster that seats or unseats the second human in the partner's seat (true:
    /// taken); Friends here's player 2 as its Challenge does.
    pub(in crate::play::main_menu) fn daily_partner_join(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !self.doubles {
            return false;
        }
        if self.co_op() {
            let taken = self.co_op_seat_step(dev, k, out);
            if taken {
                self.net.daily.mate_dev = self.seats[1];
            }
            return taken;
        }
        if k.ok && !self.seats.contains(&Some(dev)) && self.seats[1].is_none() && dev != Dev::Open {
            self.seats[1] = Some(dev);
            self.players[1].ready = false;
            self.net.daily.mate_dev = Some(dev);
            out.push(Effect::Sound(1));
            return true;
        }
        if k.back && self.seats[1] == Some(dev) && !self.players[1].ready {
            // back to a computer partner, picked by you
            self.seats[1] = None;
            self.net.daily.mate_dev = None;
            out.push(Effect::Sound(1));
            return true;
        }
        false
    }

    /// Every card ready: the picks kept (a Random card drawn now), the run started or carried on, the tier launched.
    pub(in crate::play::main_menu) fn daily_picked(&mut self, out: &mut Vec<Effect>) {
        let human = if self.doubles { 2 } else { 1 };
        for p in 0..human {
            if self.players[p].random && !self.roll_random(p) || self.daily_barred(Some(self.who(p))) {
                let swap = self.players[p].swap;
                self.contest_put(p, (Dice::new(dice()).below(CHARS), 0), true);
                self.players[p].swap = swap;
            }
            self.players[p].random = false;
        }
        let pick = |m: &Self, p: usize| (m.who(p), m.players[p].costume);
        let (you, mate) = (pick(self, 0), (human == 2).then(|| pick(self, 1)));
        let d = &mut self.net.daily;
        (d.you, d.swap) = (Some(you), self.players[0].swap);
        if let Some(m) = mate {
            (d.mate, d.mate_swap, d.mate_dev) = (Some(m), self.players[1].swap, self.seats[1]);
        }
        self.daily_launch(out);
    }

    /// The picks on the roster's seats: the shown run started (its first tier) or carried on with them, the tier's
    /// match launched with them, each human clear of the computer players' looks and of each other's.
    pub(super) fn daily_launch(&mut self, out: &mut Vec<Effect>) {
        let Some(s) = self.daily_next_setup() else { return out.push(Effect::Sound(1)) };
        let human = if s.doubles { 2 } else { 1 };
        let picks: Vec<(Who, usize, bool)> = (0..human).map(|p| (self.who(p), self.players[p].costume, self.players[p].swap)).collect();
        // F70: the Stock daily never starts on a mod character
        if picks.iter().any(|&(w, ..)| self.daily_barred(Some(w))) {
            return out.push(Effect::Sound(1));
        }
        let chars: Vec<Option<Char>> = picks.iter().map(|&(w, ..)| self.gauntlet_char(w)).collect();
        let names: Vec<String> = picks.iter().map(|&(w, ..)| self.daily_char_name(w)).collect();
        let modded = picks.iter().any(|&(w, ..)| matches!(w, Who::Mod(_)));
        let (you_name, mate_dev) = (self.daily_name(), self.seats.get(1).copied().flatten());
        let d = &mut self.net.daily;
        let kind = d.kind();
        let team = match mate_dev {
            Some(_) => team_name(&you_name, "Player 2"),
            None => team_name(&you_name, "Computer"),
        };
        let run = d.run_mut(kind).get_or_insert_with(Run::default);
        let disc = |c: &Option<Char>| match c {
            Some(Char::Disc(ch)) => (*ch, None),
            Some(Char::Mod(id)) => (0, Some(id.clone())),
            None => (0, None),
        };
        (run.you, run.you_mod) = disc(&chars[0]);
        (run.costume, run.swap) = (picks[0].1, picks[0].2);
        if human == 2 {
            let (ch, id) = disc(&chars[1]);
            (run.partner, run.partner_mod, run.team) = (Some(ch), id, Some(team));
            (run.partner_costume, run.partner_swap) = (picks[1].1, picks[1].2);
        }
        run.names = modded.then(|| names.join(" & "));
        run.playing = true;
        save(&d.saved);
        (d.playing, d.setup) = (true, Some(s.clone()));
        // the launch seats the disc characters (a mod character's place held by the first one), then the picks
        let disc_pick = |&(w, k, _): &(Who, usize, bool)| match w {
            Who::Disc(ch) => (ch, k.min(COSTUMES - 1)),
            Who::Mod(_) => (0, 0),
        };
        let (a, b) = (disc_pick(&picks[0]), picks.get(1).map_or(disc_pick(&picks[0]), disc_pick));
        self.challenge_launch(&s, a, b, out);
        self.daily_seat_store_foes(human);
        for (p, &(w, k, swap)) in picks.iter().enumerate() {
            self.players[p] = Player { ready: true, ..Player::default() };
            self.put(p, Some(w));
            self.players[p].costume = k;
            self.players[p].swap = swap;
        }
        // a pick on a computer player's look, or on yours (the partner): its next costume
        let foes = human..human + s.cpus.len();
        for p in 0..human {
            let n = self.costumes(self.who(p)).max(1);
            for _ in 0..n {
                let look = self.pick(p);
                if !foes.clone().chain(0..p).any(|q| self.pick(q) == look) {
                    break;
                }
                self.players[p].costume = (self.players[p].costume + 1) % n;
            }
        }
        let p1 = self.p1.unwrap_or(Dev::Keys);
        self.seats = [Some(p1), mate_dev.filter(|&m| m != p1 && human == 2), None, None];
    }

    /// A character's name as the board shows it (a mod character's own).
    fn daily_char_name(&self, w: Who) -> String {
        match w {
            Who::Disc(ch) => char_name(ch).to_string(),
            Who::Mod(i) => self.mods.get(i).map_or("?".to_string(), |m| m.name.clone()),
        }
    }

    /// ○ on your own card: back to the Daily challenge's page.
    pub(in crate::play::main_menu) fn daily_pick_left(&mut self) {
        self.screen = Screen::Online;
        let d = &mut self.net.daily;
        d.open = true;
        self.sel = d.first_row();
    }

    /// The roster's top bar.
    pub(in crate::play::main_menu) fn daily_pick_title(&self) -> String {
        let t = self.net.daily.next_tier().map_or(TIERS, |t| t + 1);
        let what = if self.net.daily.duo { "doubles daily" } else { "daily" };
        format!("{} {what} - tier {t} - pick your player", self.daily_kind_name())
    }

    /// The conditions strip under the cards: the next tier's.
    pub(in crate::play::main_menu) fn daily_strip_rows(&self, text: &Text) -> Vec<(&'static str, String)> {
        let d = &self.net.daily;
        let (Some(t), Some(s)) = (d.next_tier(), self.daily_next_setup()) else { return vec![] };
        tier_rows(self, text, t, &s)
    }
}

/// Tier `t`'s match conditions as rows (label, value): the page's panel and the roster's strip.
pub(super) fn tier_rows(m: &Menu, text: &Text, t: usize, s: &Setup) -> Vec<(&'static str, String)> {
    let format = if s.doubles { "Doubles" } else { "Singles" };
    let mut v = vec![
        ("FORMAT", format!("{format} - tier {} of {TIERS}", t + 1)),
        ("LENGTH", format!("1 set, {} games", s.games)),
        ("COURT", m.court_short(text, s.court as usize)),
        ("UMPIRE", m.umpire_name(text, s.umpire as usize)),
        ("RANK", s.cpus.first().and_then(|c| c.over.rank).map_or("-".to_string(), |r| rank_name(r).to_string())),
    ];
    // F93: the tier's fixed rule, as Challenge's conditions name it
    if s.markers_off {
        v.push(("RULES", "Shot markers off".into()));
    }
    v
}
