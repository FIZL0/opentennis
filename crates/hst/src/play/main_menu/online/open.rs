//! F27: Open to online (user 2026-12-01). △ on Gauntlet's Setup or Ladder page, or on Challenge's match list, hosts a
//! team-up lobby of that mode (the room code and invite as any Online lobby has), so a buddy who joins plays on your
//! side against the computer. The run stays the host's own: Gauntlet's run under way and its best, Challenge's
//! progress; a guest's save is left alone. With a buddy in, a Gauntlet rung (a singles run's too) and a Challenge
//! singles match are played as doubles: the rung's second computer player is another of that rung, a singles match's
//! computer player plays twice. Nobody joined when the host plays: the lobby is left and the match is played alone,
//! as before. Leaving the lobby goes back to the page it was opened from.
//!
//! B838 (user 2026-12-02): a Gauntlet lobby opened to online seats the next rung's two computer players in 3P and 4P
//! (their characters and costumes as the match plays them), so only 2P is open: one buddy joins, and the lobby is full.
//! Nobody takes 3P or 4P: a guest's Swap team and the host's edits there are turned away, and a person carried there
//! goes back to 2P.
//!
//! B839 (user 2026-12-02): a Challenge lobby opened to online does the same with the match chosen on the list: its two
//! computer players in 3P and 4P (a singles match's one in both, as the team match plays it), only 2P open.

use super::super::gauntlet::{Char, Page, Run, Rung};
use super::super::{COSTUMES, Dev, Effect, Menu, Press, Screen};
use super::team::Team;
use super::{Fx, Go};
use crate::net::{Cmd, Pick, Room, Seat, TEAM_CHALLENGE, TEAM_GAUNTLET};
use super::super::challenge_match::cpu_pick;
use crate::play::challenge::{Cpu, Setup};
use crate::play::tournament::Dice;

/// The legend's word for △ on the pages that open to online.
pub(in crate::play::main_menu) const OPEN_TO_ONLINE: &str = "Open to online";

impl Menu {
    /// △ on a Gauntlet or Challenge page: the lobby opens once `online.txt` is read (`Fx::Open`, `open_host`).
    pub(in crate::play::main_menu) fn open_to_online(&mut self, mode: u8, out: &mut Vec<Effect>) {
        out.extend([Effect::Sound(2), Effect::Online(Fx::Open(mode))]);
    }

    /// `Fx::Open`: a team-up lobby of `mode` hosted as the Online menu's Team up hosts one, its runs the host's own:
    /// the online select, then the lobby with its code and invite. The lobby's Start opens the page again for the team.
    pub(super) fn open_host(&mut self, mode: u8, out: &mut Vec<Effect>) {
        self.rematch = false;
        self.seats = [Some(self.p1.unwrap_or(Dev::Keys)), None, None, None];
        self.net.status.clear();
        self.net.host_save = false;
        self.net.team = Team { open: mode, own: true, ..Team::default() };
        (self.net.go, self.net.fit, self.doubles) = (Some(Go::Host), 0, true);
        self.online_enter(out);
    }

    /// Out of a lobby opened to online (`back_to_online`): back on the page it was opened from.
    pub(super) fn open_back(&mut self, mode: u8, out: &mut Vec<Effect>) {
        match mode {
            TEAM_GAUNTLET => self.gauntlet_open(out),
            TEAM_CHALLENGE => self.challenge_open(out),
            _ => return,
        }
        out.push(Effect::Online(Fx::Off));
    }

    /// The host's Start on a Gauntlet lobby opened to online: its own run's pages for the team (the kept run of the
    /// format it was on, and its best). A computer player who's a mod character is drawn again from the rung's disc
    /// characters (every machine has those); a doubles run's partner plays for a buddy who leaves.
    pub(super) fn open_gauntlet_pages(&mut self) {
        let s = super::super::gauntlet::saved();
        let g = &mut self.gauntlet;
        (g.team, g.over) = (true, None);
        if g.run.is_none() {
            g.run = s.of(g.doubles).0;
        }
        g.best = g.best.or(s.of(g.doubles).1);
        let l = self.gauntlet_ladder();
        let g = &mut self.gauntlet;
        if let Some(r) = g.run.as_mut()
            && (r.foe.0.disc().is_none() || r.pair.as_ref().is_some_and(|p| p.0.disc().is_none()))
        {
            r.draw_foe(&l);
        }
        g.page = if g.run.is_some() { Page::Ladder } else { Page::Setup };
        let mate = g.run.as_ref().and_then(|r| r.mate.as_ref()).and_then(|(c, k)| Some(Pick::disc(c.disc()?, *k)));
        self.net.team.partner = mate;
    }

    /// The host's Play on a lobby opened to online that nobody joined: the lobby left, back on the page as it was, and
    /// the match played alone as before (true: done here).
    pub(super) fn open_alone(&mut self, out: &mut Vec<Effect>) -> bool {
        if !(self.net.team.own && self.net.hosting) {
            return false;
        }
        let Some(r) = self.net.room.as_ref() else { return false };
        if r.names.keys().any(|p| p != "host") || r.seats.iter().flatten().any(|s| s.peer != "host" && s.human()) {
            return false;
        }
        let mode = r.team;
        let (sel, class, at) = (self.sel, self.challenge.class, self.challenge.at);
        let page = self.challenge.page;
        let g = &self.gauntlet;
        let (run, best, doubles, g_page) = (g.run.clone(), g.best, g.doubles, g.page);
        self.net.team.open = mode;
        out.push(Effect::Online(Fx::Net(Cmd::Leave)));
        let mut back = Vec::new();
        self.back_to_online(&mut back);
        out.extend(back.into_iter().filter(|e| !matches!(e, Effect::Sound(_))));
        // F87: Online on, the page goes on to its own character select, not a lobby again
        self.club_played_alone();
        let ok = Press { ok: true, ..Press::default() };
        match mode {
            TEAM_GAUNTLET => {
                // the run as the pages had it (the kept one is the same, saved as it went)
                let g = &mut self.gauntlet;
                (g.run, g.best, g.doubles, g.page) = (run, best, doubles, g_page);
                self.sel = sel;
                self.gauntlet_step(ok, out);
            }
            TEAM_CHALLENGE => {
                let c = &mut self.challenge;
                (c.class, c.at, c.page) = (class, at, page);
                self.sel = sel;
                self.challenge_step(ok, out);
            }
            _ => self.screen = Screen::Main,
        }
        true
    }
}

impl Menu {
    /// B838: the computer players a Gauntlet lobby opened to online (the host's) seats in 3P and 4P: the run's next
    /// match's two, as the lobby's Start will play them (a mod character drawn again from the rung's disc characters,
    /// a singles run's second one of the same rung). No run yet: the Setup page's start rung, drawn as a run from it
    /// would be (the run's own draw replaces them once it starts).
    /// B839: a Challenge lobby's, the chosen match's (`open_challenge_foes`).
    pub(super) fn open_foes(&self) -> Option<[Pick; 2]> {
        if !(self.net.hosting && self.net.team.own) {
            return None;
        }
        match self.net.room.as_ref()?.team {
            TEAM_GAUNTLET => Some(self.open_gauntlet_foes()),
            TEAM_CHALLENGE => self.open_challenge_foes(),
            _ => None,
        }
    }

    /// B839: the computer players of the Challenge match chosen on the list when it was opened to online, as the team
    /// match plays them (a singles match's one computer player twice, the second in its next costume; a costume left
    /// open is one that doesn't clash with the people in 1P and 2P).
    fn open_challenge_foes(&self) -> Option<[Pick; 2]> {
        let c = &self.challenge;
        c.table.get(c.at)?;
        let mut p = c.progress.clone()?;
        // the court and umpire draws aren't wanted here: only the computer players, which are the match's own
        let mut s = p.setup(&c.table, c.at, |_| 0);
        as_doubles(&mut s);
        let r = self.net.room.as_ref()?;
        let side: Vec<(usize, usize)> = r.seats.iter().take(2).flatten().filter(|s| s.human()).map(|s| (s.pick.char, s.pick.costume)).collect();
        challenge_foes(&s, &side, true)
    }

    fn open_gauntlet_foes(&self) -> [Pick; 2] {
        let l = self.gauntlet_open_ladder();
        let g = &self.gauntlet;
        let mut r = match g.run.clone() {
            Some(r) => r,
            None => {
                let you = g.you.and_then(|w| self.gauntlet_char(w));
                if g.doubles { Run::doubles(&l, g.start, you, None, 4, 0) } else { Run::new(&l, g.start, you, 4, 0) }
            }
        };
        if r.foe.0.disc().is_none() || r.pair.as_ref().is_some_and(|p| p.0.disc().is_none()) {
            r.draw_foe(&l);
        }
        let disc = |p: &(Char, usize)| Pick::disc(p.0.disc().unwrap_or(0), p.1);
        [disc(&r.foe), r.pair.as_ref().map_or_else(|| disc(&second_foe(&l, &r)), disc)]
    }

    /// B838: 3P or 4P of the host's Gauntlet (B839: or Challenge) lobby opened to online, held by the computer: nobody edits or takes it.
    pub(super) fn open_held(&self, i: usize) -> bool {
        i >= 2 && self.open_foes().is_some()
    }

    /// B838, every frame on the host while the lobby is up: 3P and 4P on the next rung's computer players, sent again
    /// when the run moves on or someone changed them; a person carried into one goes back to 2P.
    pub(super) fn open_seat_foes(&mut self, out: &mut Vec<Effect>) {
        if self.net.team.lined.is_some() {
            return;
        }
        let Some(foes) = self.open_foes() else { return };
        let Some(r) = self.net.room.as_ref() else { return };
        if r.seats.len() != 4 || self.net.team.seated.is_some_and(|v| r.ver <= v) {
            return;
        }
        let mut cmds = Vec::new();
        let person = |i: usize| r.seats[i].as_ref().is_some_and(Seat::human);
        if let Some(i) = (2..4).find(|&i| person(i)).filter(|&i| !person(1) && r.can_swap(i, 1)) {
            cmds.push(Cmd::Swap(i, 1));
        } else {
            for (i, f) in (2..4).zip(foes) {
                let same = r.seats[i].as_ref().is_some_and(|s| {
                    !s.human() && (s.pick.char, s.pick.costume) == (f.char, f.costume) && s.pick.r#mod.is_none() && !s.pick.random
                });
                if !same && !person(i) {
                    cmds.push(Cmd::Bot(i, Some(f)));
                }
            }
        }
        if !cmds.is_empty() {
            self.net.team.seated = Some(r.ver);
            out.extend(cmds.into_iter().map(|c| Effect::Online(Fx::Net(c))));
        }
    }
}

/// A Challenge (or Daily challenge) match's two computer players as room picks, `people` the human side's looks: a
/// singles match's one twice, never in one look when it's the host's own match (`as_doubles`).
pub(super) fn challenge_foes(s: &Setup, people: &[(usize, usize)], own: bool) -> Option<[Pick; 2]> {
    let v: Vec<Pick> = s.cpus.iter().map(|c| cpu_pick(c, people)).map(|(ch, co)| Pick::disc(ch, co)).collect();
    let (first, mut second) = (v.first()?.clone(), v.get(1).or(v.first())?.clone());
    if second == first && own {
        second.costume = (second.costume + 1) % COSTUMES;
    }
    Some([first, second])
}

/// B838: the lobby's word for a Gauntlet (B839: or Challenge) lobby whose 3P and 4P are the computer's (opened to
/// online): full once a buddy has 2P, else the one seat it has open.
pub(super) fn gauntlet_seats_word(r: &Room) -> Option<&'static str> {
    let cpu = |i: usize| r.seats.get(i).is_some_and(|s| s.as_ref().is_some_and(|s| !s.human()));
    if !held_mode(r.team) || r.seats.len() != 4 || !(cpu(2) && cpu(3)) {
        return None;
    }
    Some(match &r.seats[1] {
        Some(s) if s.human() => "Lobby full",
        None => "1 seat open",
        _ => return None,
    })
}

/// B838, B839: the team-up modes whose lobby opened to online holds 3P and 4P for the match's computer players.
pub(super) fn held_mode(team: u8) -> bool {
    matches!(team, TEAM_GAUNTLET | TEAM_CHALLENGE)
}

/// B838: `HST_MENU=lobby-gauntlet` (`online::sample`'s lobby): opened to online from a Gauntlet run, Sunny Day in 2P,
/// 3P and 4P seated as the host seats them. B839: `lobby-challenge` (`mode` TEAM_CHALLENGE), opened from the match
/// list on class 1's first singles match.
pub(super) fn sample(m: &mut Menu, mode: u8) {
    let Some(r) = m.net.room.as_mut() else { return };
    r.team = mode;
    r.picking.clear();
    let gone: Vec<String> = r.seats[2..].iter().flatten().map(|s| s.peer.clone()).collect();
    for p in gone {
        r.names.remove(&p);
    }
    (r.seats[2], r.seats[3]) = (None, None);
    m.net.team = Team { open: mode, own: true, ..Team::default() };
    if mode == TEAM_CHALLENGE {
        let t = super::super::challenge_screen::table();
        let c = &mut m.challenge;
        c.at = t.iter().position(|x| x.rank == 1 && !x.doubles).unwrap_or(0);
        c.progress = Some(crate::play::challenge::Progress::new(&t));
        c.table = t;
    } else {
        m.gauntlet.run = Some(Run::new(&m.gauntlet_open_ladder(), 2, Some(Char::Disc(6)), 4, 7));
    }
    let mut out = Vec::new();
    m.open_seat_foes(&mut out);
    let r = m.net.room.as_mut().unwrap();
    for e in out {
        if let Effect::Online(Fx::Net(Cmd::Bot(i, Some(pick)))) = e {
            r.seats[i] = Some(Seat { peer: crate::net::CPU.into(), pick });
        }
    }
    m.align();
}

/// A singles run's rung played as doubles: the second computer player, another character of the run's rung (yours and
/// the first one's avoided where it can), drawn from the run's seed so it's the same each time it's asked for.
pub(in crate::play::main_menu) fn second_foe(l: &[Rung], r: &Run) -> (Char, usize) {
    let fallback = (r.foe.0.clone(), (r.foe.1 + 1) % COSTUMES);
    let Some(rung) = l.iter().find(|x| x.rank == r.rank) else { return fallback };
    let disc: Vec<&(Char, usize)> = rung.picks.iter().filter(|p| p.0.disc().is_some()).collect();
    let apart: Vec<&(Char, usize)> = disc.iter().copied().filter(|p| p.0 != r.foe.0 && p.0 != r.you.0).collect();
    let from = if apart.is_empty() { disc.into_iter().filter(|p| **p != r.foe).collect() } else { apart };
    let mut d = Dice::new(r.seed ^ (r.wins() as u64 + 7).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    from.get(d.below(from.len().max(1))).map_or(fallback, |p| (*p).clone())
}

/// A Challenge singles match played as doubles with the buddy: its computer player twice, the second in its next
/// costume. A doubles match is left as it is.
pub(in crate::play::main_menu) fn as_doubles(s: &mut Setup) {
    if s.doubles {
        return;
    }
    let Some(&first) = s.cpus.first() else { return };
    s.doubles = true;
    let costume = first.costume.map_or(1, |c| (usize::from(c) + 1) % COSTUMES) as u8;
    s.cpus.push(Cpu { costume: Some(costume), ..first });
}

#[cfg(test)]
#[path = "open_tests.rs"]
mod tests;
