//! F37: a doubles Gauntlet's partner on the character select: a computer player 1P picks after its own pick (as a
//! doubles Challenge's), or a second human on this machine, whose ✕ takes the seat and ○ (before its pick) leaves it.

use super::*;

impl Menu {
    /// The select opened for a doubles run: the partner on its last pick (never picked: the Random card), the second
    /// human seated again if one played the last match, both opponents locked Random cards (drawn at each rung).
    pub(in crate::play::main_menu) fn gauntlet_partner_seat(&mut self) {
        let g = &self.gauntlet;
        let (partner, costume, swap, dev) = (g.partner, g.partner_costume, g.partner_swap, g.partner_dev);
        match partner {
            Some(w) => {
                self.players[1] = Player::default();
                self.put(1, Some(w));
                self.players[1].costume = costume.min(self.costumes(w).saturating_sub(1));
            }
            None => self.players[1] = Player::fresh(),
        }
        self.players[1].swap = swap;
        self.seats[1] = dev.filter(|&d| self.seats[0] != Some(d));
        for p in 2..4 {
            self.players[p] = Player { random: true, ready: true, ..default() };
        }
    }

    /// A press on a doubles run's select that seats or unseats the second human (true: taken).
    pub(in crate::play::main_menu) fn gauntlet_partner_join(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !self.doubles {
            return false;
        }
        if k.ok && !self.seats.contains(&Some(dev)) && self.seats[1].is_none() {
            self.seats[1] = Some(dev);
            self.players[1].ready = false;
            self.gauntlet.partner_dev = Some(dev);
            out.push(Effect::Sound(1));
            return true;
        }
        if k.back && self.seats[1] == Some(dev) && !self.players[1].ready {
            // back to a computer partner, picked by 1P
            self.seats[1] = None;
            self.gauntlet.partner_dev = None;
            out.push(Effect::Sound(1));
            return true;
        }
        false
    }

    /// 1P's ✕ on its own card in a doubles run: readied as on any select, but the partner's card keeps its own pick
    /// (the roster would move it onto yours) for 1P to keep or change next.
    pub(in crate::play::main_menu) fn gauntlet_you_ready(&mut self, out: &mut Vec<Effect>) {
        // B66: off a costume someone is ready on, as the roster's own ✕ does
        self.skip_taken();
        if (self.players[0].random && !self.roll_random(0)) || self.blocked(0) {
            return out.push(Effect::Sound(1));
        }
        self.players[0].ready = true;
        self.skip_taken();
        (self.last, self.last_tab) = (Some(self.cell(0)), self.players[0].tab);
        out.push(Effect::Sound(2));
        self.chars_done(out);
    }

    /// Every card ready: the partner's pick kept for the run (Random: drawn at the run's start, another than yours).
    /// B833: a computer partner on Random at a picked difficulty keeps what its ✕ drew there, a character and costume
    /// that play at that difficulty.
    pub(in crate::play::main_menu) fn gauntlet_partner_picked(&mut self) {
        let pl = self.players[1];
        let at_rank = pl.random && self.random_rank(1).is_some();
        let w = (!pl.random || at_rank).then(|| self.who(1));
        let g = &mut self.gauntlet;
        g.partner = w;
        // a mod's costume on a disc character (a costume pack) stays out of the Gauntlet
        g.partner_costume = match w {
            Some(Who::Mod(_)) => pl.costume,
            Some(Who::Disc(_)) if pl.costume < COSTUMES => pl.costume,
            _ => 0,
        };
        g.partner_swap = pl.swap;
        g.partner_dev = self.seats[1];
    }
}

impl Menu {
    /// B904: back from a doubles run's match: the second human's controller as the match left it (the pause menu's
    /// controller assignment may have moved them onto another), for the next rung to seat again. No other controller
    /// on their seat: their last one kept, for the launch to seat again or, gone or now 1P's, to open the select.
    pub(in crate::play::main_menu) fn gauntlet_partner_back(&mut self) {
        if !self.doubles || !self.gauntlet.doubles || self.gauntlet.team {
            return;
        }
        let first = self.seats[0];
        if let Some(d) = self.seats[1].filter(|&d| matches!(d, Dev::Keys | Dev::Pad(_)) && Some(d) != first) {
            self.gauntlet.partner_dev = Some(d);
        }
    }

    /// B904: a doubles run's match about to start (`pads`: the controllers plugged in) with its second human's
    /// controller gone (unplugged or flat, or now 1P's): not a computer partner in their place but the character select,
    /// the partner's seat open for a controller to join (nobody joins: 1P picks a computer partner). true: opened.
    pub(in crate::play::main_menu) fn gauntlet_partner_gone(&mut self, pads: &[Entity], out: &mut Vec<Effect>) -> bool {
        if !self.gauntlet.playing || !self.doubles || self.gauntlet.team {
            return false;
        }
        let p1 = self.p1.unwrap_or(Dev::Keys);
        let gone = match self.gauntlet.partner_dev {
            Some(d) if d == p1 => true,
            Some(Dev::Pad(e)) => !pads.contains(&e),
            _ => false,
        };
        if !gone {
            return false;
        }
        self.gauntlet.partner_dev = None;
        self.gauntlet.playing = false;
        self.gauntlet_rules_restore();
        self.gauntlet_rung_pick(out);
        true
    }
}

impl Menu {
    /// B838: the ladder a run opened to online climbs once its lobby starts (its own format's, disc characters only),
    /// for the lobby to show the next rung's computer players before the pages are up.
    pub(in crate::play::main_menu) fn gauntlet_open_ladder(&self) -> Vec<Rung> {
        ladder_with(&RANKS.lock().unwrap_or_else(|e| e.into_inner()), &[], self.gauntlet.doubles)
    }
}

/// F95: a computer team's play styles. A team pairs a net player with an all-rounder or a baseliner, two all-rounders, or
/// a baseliner with an all-rounder: never two baseliners or two net players. A big server pairs as an all-rounder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::play::main_menu) enum TeamStyle {
    AllRound,
    Baseline,
    Net,
}

impl TeamStyle {
    /// The play style as the character data numbers it (0 all-round, 1 baseline, 2 net, 3 big server).
    pub(in crate::play::main_menu) fn of(style: usize) -> Self {
        match style {
            1 => TeamStyle::Baseline,
            2 => TeamStyle::Net,
            _ => TeamStyle::AllRound,
        }
    }
}

/// F95: whether two players of styles `a` and `b` may make up a computer team.
pub(in crate::play::main_menu) fn team_allowed(a: TeamStyle, b: TeamStyle) -> bool {
    a != b || a == TeamStyle::AllRound
}

/// F95: the play styles computer teams are drawn by: the disc characters' (TParam.csv's, the same on every copy of the
/// disc) and mod characters' by id. Empty (a test's default): every character an all-rounder, so any pair is allowed.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::play::main_menu) struct TeamStyles {
    pub disc: Vec<usize>,
    pub mods: Vec<(String, usize)>,
}

impl TeamStyles {
    /// Disc character `c`'s team style.
    pub(in crate::play::main_menu) fn disc(&self, c: usize) -> TeamStyle {
        TeamStyle::of(self.disc.get(c).copied().unwrap_or(0))
    }

    /// A character's team style (a mod character not listed: an all-rounder).
    pub(in crate::play::main_menu) fn of(&self, c: &Char) -> TeamStyle {
        match c {
            Char::Disc(c) => self.disc(*c),
            Char::Mod(id) => TeamStyle::of(self.mods.iter().find(|(m, _)| m == id).map_or(0, |(_, st)| *st)),
        }
    }

    /// Whether two characters may make up a computer team.
    pub(in crate::play::main_menu) fn fits(&self, a: &Char, b: &Char) -> bool {
        team_allowed(self.of(a), self.of(b))
    }
}

/// F95: this machine's team styles, read with the menu's text (`read_text`): the disc's and its mod characters'.
static STYLES: Mutex<Option<TeamStyles>> = Mutex::new(None);

pub(in crate::play::main_menu) fn set_team_styles(disc: &[usize], mods: impl IntoIterator<Item = (String, usize)>) {
    *STYLES.lock().unwrap_or_else(|e| e.into_inner()) = Some(TeamStyles { disc: disc.to_vec(), mods: mods.into_iter().collect() });
}

/// F95: this machine's team styles (none read yet: empty, any pair allowed).
pub(in crate::play::main_menu) fn team_styles() -> TeamStyles {
    STYLES.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

impl Run {
    /// F95: of a doubles rung's computer players `from`, those with an allowed partner on the rung (none has one: all
    /// of them, the partner then drawn from the nearest rung that has one).
    pub(super) fn team_foes(&self, rung: &Rung, from: &[(Char, usize)], styles: &TeamStyles) -> Vec<(Char, usize)> {
        let with: Vec<_> = from.iter().filter(|f| rung.picks.iter().any(|p| p.0 != f.0 && styles.fits(&f.0, &p.0))).cloned().collect();
        if with.is_empty() { from.to_vec() } else { with }
    }

    /// F34: the foe's partner, another character of the foe's rung `at` (yours and the foe's avoided where it can);
    /// F95: only one whose play style pairs with the foe's: none on the rung, another character of the nearest rung
    /// that has one, and only then the foe's character in another costume.
    pub(super) fn team_partner(&self, l: &[Rung], at: usize, styles: &TeamStyles, d: &mut Dice) -> (Char, usize) {
        let fits = |p: &&(Char, usize)| styles.fits(&self.foe.0, &p.0);
        let rung = &l[at];
        let apart: Vec<_> = rung.picks.iter().filter(|p| p.0 != self.foe.0 && !self.ours(&p.0)).filter(fits).cloned().collect();
        let apart = if apart.is_empty() { rung.picks.iter().filter(|p| p.0 != self.foe.0).filter(fits).cloned().collect() } else { apart };
        let apart = if apart.is_empty() { self.near_partners(l, at, styles) } else { apart };
        let apart = if apart.is_empty() { rung.picks.iter().filter(|p| **p != self.foe).filter(fits).cloned().collect() } else { apart };
        apart.get(d.below(apart.len().max(1))).cloned().unwrap_or_else(|| self.foe.clone())
    }

    /// F95: the allowed partners of the nearest rung to `at` that has any (the lower first at the same distance).
    fn near_partners(&self, l: &[Rung], at: usize, styles: &TeamStyles) -> Vec<(Char, usize)> {
        for dist in 1..l.len() {
            for i in [at.checked_sub(dist), Some(at + dist)].into_iter().flatten() {
                let Some(r) = l.get(i) else { continue };
                let v: Vec<_> = r.picks.iter().filter(|p| p.0 != self.foe.0 && !self.ours(&p.0) && styles.fits(&self.foe.0, &p.0)).cloned().collect();
                if !v.is_empty() {
                    return v;
                }
            }
        }
        Vec::new()
    }
}
