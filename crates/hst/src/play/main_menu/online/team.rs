//! F34: an online lobby's Team up (concept K5, option A): the lobby's people play doubles together against the
//! computer, sharing one run of Gauntlet or Challenge. The host picks the mode (the Online menu's Team up bar, or the
//! lobby's mode pill on from Tournament or once in team-up: a small menu of Gauntlet, Challenge, or Singles, the party
//! kept; F42) and
//! drives the run's pages; the room carries the run to every machine (`Room::run`), which follows it.
//!
//! Each match is a line-up as the online cup's are (`Cmd::Lineup`): the first two players (the host's first, a
//! machine's second local player too) on one side
//! on their lobby picks, the run's two computer players on the other; a third person watches. A teammate who leaves
//! is played by the computer and the run goes on; the host leaving closes the lobby, which ends it.
//!
//! Saves: a Gauntlet run ends as a team best on every machine in it (`gauntlet::Saved::team`), never touching the solo
//! run. In Challenge the host's progress picks the match and takes its result; a guest's save takes a win only on a
//! match already open there. Only Challenge's doubles matches are offered (the singles ones read "Play it on your own").
//!
//! F43: the Daily challenge is a third mode: the day's tiers as a doubles run (`daily_challenge`), its page the host's
//! alone over the lobby; each tier's match and its CPU overrides go out in the run like a Challenge match, and the
//! host keeps the team's run and puts it on the day's board.

use serde::{Deserialize, Serialize};
use web_time::Instant;

use super::super::challenge_match::{challenge_rules, cpu_pick};
use super::super::gauntlet::{self, Page, Run};
use super::super::pointer::Act;
use super::super::{COURTS, Draw, Effect, Menu, Press, SETS, Screen, dice, step_rows};
use super::Fx;
use crate::net::daily::TEAM_DAILY;
use crate::net::{CPU, Cmd, Net, Pick, Room, Seat, TEAM_CHALLENGE, TEAM_GAUNTLET};
use crate::play::challenge::{Cpu, Setup};
use crate::play::save_game;
use crate::play::tournament::Dice;

/// The lobby's name for the host's machine.
const HOST: &str = "host";

/// The Team up menu's rows from the Online menu, and from a lobby (whose Singles leaves team-up, the party kept).
const MENU_ROWS: [&str; 4] = ["Gauntlet", "Challenge", "Daily challenge", "Cancel"];
const LOBBY_ROWS: [&str; 5] = ["Gauntlet", "Challenge", "Daily challenge", "Singles", "Cancel"];
const SINGLES_ROW: usize = 3;

/// Team up's state on this machine (`View::team`).
#[derive(Clone, Debug, Default)]
pub struct Team {
    /// The Team up menu is up: opened over the lobby (true) or the Online menu.
    pub ask: Option<bool>,
    /// F42: the screen (and its row) the lobby's Team up menu was opened from, where closing it goes back: the online
    /// character select's Tab opens it over the lobby.
    pub from: Option<(Screen, usize)>,
    /// The host has the run's pages up (its run goes out to the lobby).
    pub on: bool,
    /// The host's next try at starting the line-up's match, and the room version the line-up went out after.
    pub start_at: Option<Instant>,
    pub lined: Option<u32>,
    /// The run's text last sent (the host) or followed (a guest).
    pub wire: String,
    /// The computer partner's pick once a teammate has left, kept from match to match.
    pub partner: Option<Pick>,
    /// F27: the lobby was opened to online from a Gauntlet or Challenge page (`open`: its mode, the host's), so its runs
    /// are the host's own: the host's solo run and progress, a guest's save left alone (`own`, a guest's from the run).
    pub open: u8,
    pub own: bool,
}

/// A team-up run as the room carries it: the Gauntlet's pages, or the Challenge (or Daily challenge) match being lined
/// up.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Wire {
    /// Gauntlet: the page (0 Setup, 1 Ladder, 2 Run over), the Setup page's start rung and games, the run, and a
    /// finished run with its loss (none: given up).
    #[serde(default)]
    page: u8,
    #[serde(default)]
    start: usize,
    #[serde(default)]
    games: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    run: Option<Run>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    over: Option<(Run, Option<[i32; 2]>)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    challenge: Option<Match>,
    /// F27: the host's own run (opened to online from its page), and a Gauntlet run's format (its ladder).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    own: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    doubles: bool,
}

/// A Challenge match as the host's start built it: every machine plays it under the same rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Match {
    id: usize,
    court: u8,
    umpire: u8,
    sets: u8,
    games: u8,
    grade: Option<u8>,
    handicap: Option<u8>,
    fixed_camera: bool,
    markers_off: bool,
    /// Each computer player: character, costume (none: any), setup word.
    cpus: Vec<(u8, Option<u8>, u32)>,
    /// F40/F41: each computer player's CPU override (its stats and skill level), so every machine plays the same one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    overs: Vec<crate::play::cpu_override::Override>,
}

impl Match {
    fn of(s: &Setup) -> Match {
        Match {
            id: s.entry.id,
            court: s.court,
            umpire: s.umpire,
            sets: s.sets,
            games: s.games,
            grade: s.grade,
            handicap: s.handicap,
            fixed_camera: s.fixed_camera,
            markers_off: s.markers_off,
            cpus: s.cpus.iter().map(|c| (c.character, c.costume, c.setup)).collect(),
            overs: if s.cpus.iter().all(|c| c.over.is_none()) { Vec::new() } else { s.cpus.iter().map(|c| c.over).collect() },
        }
    }

    /// The setup on this machine: its own save's record of the match (`entry`), the host's rules.
    fn setup(&self, entry: crate::play::challenge::Entry) -> Setup {
        Setup {
            entry,
            doubles: true,
            court: self.court,
            umpire: self.umpire,
            sets: self.sets,
            games: self.games,
            grade: self.grade,
            handicap: self.handicap,
            fixed_camera: self.fixed_camera,
            markers_off: self.markers_off,
            cpus: self.cpus.iter().enumerate().map(|(i, &(character, costume, setup))| Cpu { character, costume, setup, over: self.overs.get(i).copied().unwrap_or_default() }).collect(),
        }
    }
}

impl Menu {
    fn team_mode(&self) -> u8 {
        self.net.room.as_ref().map_or(0, |r| r.team)
    }

    /// The Online menu's Team up bar, or the host's mode pill on a team-up lobby: the Team up menu.
    pub(super) fn team_ask(&mut self, lobby: bool, out: &mut Vec<Effect>) {
        self.net.team.from = None;
        if lobby && self.screen != Screen::Lobby {
            self.net.team.from = Some((self.screen, self.sel));
        }
        (self.net.team.ask, self.sel) = (Some(lobby), 0);
        if lobby {
            self.screen = Screen::Lobby;
        }
        out.push(Effect::Sound(2));
    }

    /// The host's mode pill (□, Tab or a tap): Singles → Doubles → Tournament as before; from Tournament (F42) or on a
    /// team-up lobby, the Team up menu (Gauntlet, Challenge, or on to Singles), the party kept. From Tournament its
    /// Singles row is chosen already, so ✕ goes on round the cycle as before.
    pub(super) fn mode_next(&mut self, sound: u8, out: &mut Vec<Effect>) {
        let Some(r) = self.net.room.as_ref() else { return };
        if r.team != 0 || r.tour {
            let tour = r.tour;
            self.team_ask(true, out);
            if tour {
                self.sel = SINGLES_ROW;
            }
            return;
        }
        let c = Menu::mode_cmd(r);
        out.extend([Effect::Sound(sound), Effect::Online(Fx::Net(c))]);
    }

    /// A press on the Team up menu: ↑↓ a row, ✕ chooses, ○ cancels. From the Online menu a mode hosts a lobby already
    /// in it; from a lobby the lobby changes mode for everyone (Singles: out of team-up), its people kept.
    pub(super) fn team_ask_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let Some(lobby) = self.net.team.ask else { return };
        let rows = if lobby { LOBBY_ROWS.len() } else { MENU_ROWS.len() };
        step_rows(k, rows, &mut self.sel, out);
        if !k.ok && !k.back {
            return;
        }
        self.net.team.ask = None;
        // back where it was opened: the Online menu's Team up bar, the lobby, or (F42) the online character select
        let back = |m: &mut Self| match m.net.team.from.take() {
            Some((screen, sel)) => (m.screen, m.sel) = (screen, sel),
            None => m.sel = if lobby { 0 } else { super::TEAM_ROW },
        };
        if k.back || self.sel + 1 == rows {
            back(self);
            return out.push(Effect::Sound(1));
        }
        let tour = self.net.room.as_ref().is_some_and(|r| r.tour);
        let cmd = match self.sel {
            0 => Cmd::TeamUp(TEAM_GAUNTLET),
            1 => Cmd::TeamUp(TEAM_CHALLENGE),
            2 => Cmd::TeamUp(TEAM_DAILY),
            // from Tournament, on round the cycle as its pill always went
            _ if tour => Cmd::Tour(false),
            _ => Cmd::Doubles(false),
        };
        back(self);
        if lobby && cmd == Cmd::TeamUp(self.team_mode()) {
            // the mode it's in already: nothing changes, a run under way kept
            return out.push(Effect::Sound(1));
        }
        if lobby {
            // the lobby's pages close on a mode change (a run under way with them)
            self.team_pages_off();
            self.net.team.on = false;
            return out.extend([Effect::Sound(2), Effect::Online(Fx::Net(cmd))]);
        }
        self.team_host(cmd, out);
    }

    /// A lobby hosted already in the team-up mode `cmd` (Team up's menu; F53: the Clubhouse's Challenge, Gauntlet and
    /// Daily tiles with Online on the switch).
    pub(super) fn team_host(&mut self, cmd: Cmd, out: &mut Vec<Effect>) {
        (self.net.go, self.net.fit, self.doubles) = (Some(super::Go::Host), 0, true);
        self.online_enter(out);
        out.push(Effect::Online(Fx::Net(cmd)));
    }

    /// The Team up menu drawn over the Online menu or the lobby (true: it's up).
    pub(super) fn draw_team_ask(d: &mut Draw, m: &Menu) -> bool {
        let Some(lobby) = m.net.team.ask else { return false };
        let rows: &[&str] = if lobby { &LOBBY_ROWS } else { &MENU_ROWS };
        let help = if lobby { "Everyone stays in the lobby." } else { "Play doubles with friends against the computer." };
        super::rows_popup(d, "Team up", rows, help, m.sel, Some(Act::Press(Press { back: true, ..Default::default() })));
        true
    }

    /// The lobby's mode pill word over Singles / Doubles: Tournament, or the team-up mode.
    pub(super) fn mode_word(&self) -> Option<&'static str> {
        let r = self.net.room.as_ref()?;
        match r.team {
            TEAM_GAUNTLET => Some("Gauntlet"),
            TEAM_CHALLENGE => Some("Challenge"),
            TEAM_DAILY => Some("Daily"),
            _ => r.tour.then_some("Tournament"),
        }
    }

    /// The host's Start in a team-up lobby: the mode's own pages for the team (Gauntlet's Setup or the run under way,
    /// Challenge's match list). `false`: not a team-up lobby.
    pub(super) fn team_setup(&mut self, out: &mut Vec<Effect>) -> bool {
        let mode = self.team_mode();
        if mode == 0 || !self.net.hosting {
            return false;
        }
        self.net.team.on = true;
        out.push(Effect::Sound(2));
        if mode == TEAM_GAUNTLET {
            let host = self.net.room.as_ref().and_then(|r| r.seats.iter().flatten().find(|s| s.peer == HOST)).map(|s| (s.pick.char, s.pick.costume));
            if !self.gauntlet.team && self.net.team.own {
                // F27: the host's own run, played as doubles with the lobby
                self.open_gauntlet_pages();
            }
            let g = &mut self.gauntlet;
            if !g.team {
                (g.team, g.run, g.over, g.page, g.best) = (true, None, None, Page::Setup, gauntlet::saved().team);
            }
            if let Some((ch, co)) = host.filter(|p| p.0 < super::super::CHARS) {
                (g.you, g.costume) = (Some(crate::play::main_menu::Who::Disc(ch)), co);
            }
            self.go(Screen::Gauntlet, out);
        } else if mode == TEAM_DAILY {
            self.daily_team_open();
        } else {
            (self.challenge.team, self.challenge.guest, self.challenge.own) = (true, false, self.net.team.own);
            self.challenge_open(out);
        }
        true
    }

    /// The pages back to their solo selves (the lobby left, or out of team-up).
    pub(super) fn team_pages_off(&mut self) {
        let g = &mut self.gauntlet;
        if std::mem::take(&mut g.team) {
            (g.run, g.over, g.best, g.page, g.playing) = (None, None, None, Page::Setup, false);
        }
        let c = &mut self.challenge;
        if std::mem::take(&mut c.team) {
            (c.guest, c.own, c.setup, c.done, c.playing) = (false, false, None, None, false);
        }
        let d = &mut self.net.daily;
        if std::mem::take(&mut d.team) {
            (d.setup, d.playing) = (None, false);
        }
    }

    /// F43: the host's Lobby (or ○) on the team's Daily challenge page: back in the lobby, its guests too.
    pub(in super::super) fn team_close(&mut self, out: &mut Vec<Effect>) {
        self.team_to_lobby(out);
    }

    /// The team's match rules as the host's pages built them: the Challenge match, or the Daily challenge's tier.
    fn team_rules(&self) -> Option<&Setup> {
        if self.team_mode() == TEAM_DAILY { self.net.daily.setup.as_ref() } else { self.challenge.setup.as_ref() }
    }

    /// The host closes the run's pages: back in the lobby (its guests too), the run dropped.
    fn team_to_lobby(&mut self, out: &mut Vec<Effect>) {
        self.net.team.on = false;
        (self.net.team.lined, self.net.team.start_at) = (None, None);
        self.team_pages_off();
        (self.screen, self.sel) = (Screen::Lobby, 0);
        out.push(Effect::Sound(1));
    }

    /// A press on a team-up Gauntlet's pages (true: taken here). A guest only watches (○ asks to leave); the host's
    /// Play starts the team's match, ○ on the Ladder gives the run up, and Lobby (or ○) on Setup or Run over goes back.
    pub(in super::super) fn team_gauntlet_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        if !self.net.hosting {
            if k.back && !self.ask_leave(out) {
                self.chars_back(out);
            }
            return true;
        }
        match self.gauntlet.page {
            Page::Setup if k.back => self.team_to_lobby(out),
            Page::Setup if k.ok && self.sel + 1 == gauntlet::SETUP_ROWS.len() => self.gauntlet_begin(out),
            // F27: the host's own run stays kept: back to the lobby
            Page::Ladder if k.back && self.net.team.own => self.team_to_lobby(out),
            Page::Ladder if k.back => self.gauntlet_end(None, out),
            Page::Ladder if k.ok && self.sel == 0 => {
                if !self.open_alone(out) {
                    self.team_match(out);
                }
            }
            Page::Over if k.back || k.ok && self.sel == 2 => self.team_to_lobby(out),
            _ => return false,
        }
        true
    }

    /// A press on a team-up Challenge's pages (true: taken here). A guest's result page goes back to the lobby; the
    /// host's ○ on the list goes back to the lobby, and Play again lines the same match up for the team.
    pub(in super::super) fn team_challenge_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        use super::super::challenge_screen::Page as C;
        if self.challenge.guest {
            if k.ok || k.back {
                self.challenge.done = None;
                (self.screen, self.sel) = (Screen::Lobby, 0);
                out.push(Effect::Sound(1));
            }
            return true;
        }
        match self.challenge.page {
            C::List if k.back => self.team_to_lobby(out),
            C::Result if k.ok && self.sel == 0 => {
                self.challenge.done = None;
                self.team_challenge_pick(out);
            }
            _ => return false,
        }
        true
    }

    /// The host's ✕ on a team-up match list: a doubles match open on its save starts for the team (its setup built,
    /// the save written); a singles one is for playing alone.
    pub(in super::super) fn team_challenge_pick(&mut self, out: &mut Vec<Effect>) {
        // F27: opened to online and nobody joined: the match is played alone, as before
        if self.open_alone(out) {
            return;
        }
        let c = &mut self.challenge;
        let (id, t) = (c.at, c.table.clone());
        if !c.playable(id) {
            if t.get(id).is_some_and(|m| !m.doubles) {
                self.net.status = "A singles match: play it on your own.".into();
            }
            return out.push(Effect::Sound(1));
        }
        let Some(p) = c.progress.as_mut() else { return };
        let mut d = Dice::new(dice());
        let mut s = p.setup(&t, id, |n| d.below(n));
        // F27: a singles match on the host's own progress is played as doubles with the buddy
        super::open::as_doubles(&mut s);
        c.setup = Some(s);
        out.push(Effect::ChallengeSave);
        self.team_match(out);
    }

    /// The run's two computer players, as room picks (none: no match ready).
    fn team_foes(&self, people: &[(usize, usize)]) -> Option<[Pick; 2]> {
        match self.team_mode() {
            TEAM_GAUNTLET => {
                let r = self.gauntlet.run.as_ref()?;
                let disc = |p: &(gauntlet::Char, usize)| Pick::disc(p.0.disc().unwrap_or(0), p.1);
                // F27: a singles run's rung, played as doubles: a second computer player of the same rung
                Some([disc(&r.foe), r.pair.as_ref().map_or_else(|| disc(&super::open::second_foe(&self.gauntlet_ladder(), r)), disc)])
            }
            TEAM_CHALLENGE | TEAM_DAILY => {
                let s = self.team_rules()?;
                let v: Vec<Pick> = s.cpus.iter().map(|c| cpu_pick(c, people)).map(|(ch, co)| Pick::disc(ch, co)).collect();
                let (first, mut second) = (v.first()?.clone(), v.get(1).or(v.first())?.clone());
                // F27: a singles match's computer player twice (`open::as_doubles`): never in one look
                if second == first && self.net.team.own {
                    second.costume = (second.costume + 1) % super::super::COSTUMES;
                }
                Some([first, second])
            }
            _ => None,
        }
    }

    /// The host starts the team's next match: everyone back from the last one first, then the line-up (the first two
    /// people on their lobby picks, the computer for a teammate who left; the run's computer players across the net)
    /// and the run's text, then Start once the lobby has them. Tried again each second while it waits.
    pub(in super::super) fn team_match(&mut self, out: &mut Vec<Effect>) {
        let again = |m: &mut Self| m.net.team.start_at = Some(Instant::now() + std::time::Duration::from_secs(1));
        if let Some(ver) = self.net.team.lined {
            let Some(r) = self.net.room.as_ref() else { return };
            if r.ver <= ver || !self.cup_waiting().is_empty() {
                return again(self);
            }
            (self.net.team.lined, self.net.team.start_at) = (None, None);
            if self.team_mode() == TEAM_GAUNTLET {
                self.gauntlet.playing = true;
            }
            return out.extend([Effect::Online(Fx::Net(Cmd::Start)), Effect::Sound(2)]);
        }
        let waiting = self.cup_waiting();
        if !waiting.is_empty() {
            self.net.status = format!("Waiting for {} to come back...", waiting.join(", "));
            return again(self);
        }
        let Some(r) = self.net.room.as_ref() else { return };
        let mut d = Dice::new(dice());
        // the host's teammate: the guest seated first in the lobby (the earliest to sit), then anyone else in it
        let seat_of = |p: &str| r.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.peer == p)).unwrap_or(usize::MAX);
        let mut guests: Vec<&str> = r.names.keys().map(String::as_str).filter(|p| *p != HOST).collect();
        guests.sort_by_key(|p| seat_of(p));
        // F42: each machine's first player, then a machine's second local player in a seat still free
        let (mut people, mut more): (Vec<Seat>, Vec<Seat>) = (Vec::new(), Vec::new());
        for peer in std::iter::once(HOST).chain(guests) {
            let mut mine = r.seats.iter().flatten().filter(|s| s.peer == peer && s.human()).cloned();
            people.push(mine.next().unwrap_or_else(|| Seat { peer: peer.into(), pick: Pick::disc(d.below(super::super::CHARS), 0) }));
            more.extend(mine);
        }
        people.extend(more);
        people.truncate(2);
        if people.len() < 2 {
            // the teammate left: the computer plays their side from here on
            let pick = self.net.team.partner.clone().unwrap_or_else(|| Pick::disc(d.below(super::super::CHARS), 0));
            people.push(Seat { peer: CPU.into(), pick });
        }
        self.net.team.partner = people.get(1).filter(|s| !s.human()).map(|s| s.pick.clone()).or(self.net.team.partner.take());
        let side: Vec<(usize, usize)> = people.iter().map(|s| (s.pick.char, s.pick.costume)).collect();
        let Some(foes) = self.team_foes(&side) else { return };
        // a person wearing a computer player's very look changes costume (the computer's look is its rank)
        for s in &mut people {
            while foes.iter().any(|f| f.char == s.pick.char && f.costume == s.pick.costume && f.r#mod.is_none() && s.pick.r#mod.is_none()) {
                s.pick.costume = (s.pick.costume + 1) % super::super::COSTUMES;
            }
        }
        // F43: the team as a Daily challenge run's board names it
        let who: Vec<(String, usize)> = people.iter().map(|s| (r.names.get(&s.peer).cloned().unwrap_or_else(|| "CPU".into()), s.pick.char)).collect();
        let ver = r.ver;
        let seats: Vec<Option<Seat>> = people.into_iter().chain(foes.into_iter().map(|pick| Seat { peer: CPU.into(), pick })).map(Some).collect();
        match self.team_mode() {
            TEAM_GAUNTLET => {
                let games = self.gauntlet.run.as_ref().map_or(4, |r| r.games);
                (self.court, self.sets, self.games) = (COURTS, 0, games);
            }
            mode => {
                let Some(s) = self.team_rules().cloned() else { return };
                (self.court, self.umpire) = (s.court as usize, s.umpire);
                self.sets = SETS.iter().position(|&n| n == s.sets as i32).unwrap_or(0);
                self.games = s.games as i32;
                if mode == TEAM_DAILY {
                    self.daily_team_lined(&who);
                }
            }
        }
        self.roll = dice();
        self.send_venue(out);
        out.push(Effect::Online(Fx::Net(Cmd::Lineup(true, seats))));
        let wire = self.team_wire();
        self.net.team.wire = wire.clone();
        out.push(Effect::Online(Fx::Net(Cmd::TeamRun(wire))));
        self.net.team.lined = Some(ver);
        again(self);
    }

    /// The host's run as the room carries it (empty: its pages aren't up).
    pub(super) fn team_wire(&self) -> String {
        if !self.net.hosting || !self.net.team.on {
            return String::new();
        }
        let g = &self.gauntlet;
        let w = match self.team_mode() {
            TEAM_GAUNTLET => Wire {
                page: match g.page {
                    Page::Setup => 0,
                    Page::Ladder => 1,
                    Page::Over => 2,
                },
                start: g.start,
                games: g.games,
                run: g.run.clone(),
                over: g.over.as_ref().map(|o| (o.run.clone(), o.lost)),
                challenge: None,
                own: self.net.team.own,
                doubles: self.net.team.own && g.doubles,
            },
            TEAM_CHALLENGE | TEAM_DAILY => Wire { challenge: self.team_rules().map(Match::of), own: self.net.team.own, ..Wire::default() },
            _ => return String::new(),
        };
        serde_json::to_string(&w).unwrap_or_default()
    }

    /// Every frame (`poll`): the host's run out to the lobby and its waiting match started; a guest follows the run,
    /// says it's back, and keeps a team best.
    pub(super) fn team_sync(&mut self, net: &Net) {
        let mut out = Vec::new();
        self.team_tick(&mut out);
        for e in out {
            match e {
                Effect::Online(Fx::Net(c)) => net.send(c),
                Effect::GauntletSave => gauntlet::save(self),
                Effect::ChallengeSave => {
                    if let Some(p) = self.challenge.progress.as_ref() {
                        crate::play::challenge::save(p);
                    }
                }
                _ => {}
            }
        }
    }

    /// `team_sync`'s work, its effects in `out`.
    fn team_tick(&mut self, out: &mut Vec<Effect>) {
        if self.net.started || self.net.room.is_none() {
            return;
        }
        let mode = self.team_mode();
        if mode == 0 {
            // out of team-up (the host's mode pill): the pages go back to their solo selves
            if self.gauntlet.team || self.challenge.team || self.net.daily.team {
                self.team_pages_off();
                self.net.team.on = false;
                if matches!(self.screen, Screen::Gauntlet | Screen::Challenge) {
                    (self.screen, self.sel) = (Screen::Lobby, 0);
                }
            }
            return;
        }
        if self.net.hosting {
            let wire = self.team_wire();
            if wire != self.net.team.wire && self.net.room.as_ref().is_some_and(|r| r.run != wire) {
                self.net.team.wire = wire.clone();
                out.push(Effect::Online(Fx::Net(Cmd::TeamRun(wire))));
            }
            if self.net.team.start_at.is_some_and(|t| Instant::now() >= t) {
                self.net.team.start_at = None;
                self.team_match(out);
            }
            return;
        }
        if mode == TEAM_GAUNTLET || mode == TEAM_DAILY {
            // a guest's Gauntlet (or Daily challenge) result is the host's to record (it comes back in the run): none left lying here
            save_game::take_result();
        }
        self.team_follow(out);
        let here = !self.net.prepared && matches!(self.screen, Screen::Lobby | Screen::Gauntlet | Screen::Challenge);
        if here && self.net.room.as_ref().is_some_and(|r| !r.ready.contains(&self.net.me)) {
            self.net.prepared = true;
            out.push(Effect::Online(Fx::Net(Cmd::Prepared(true))));
        }
    }

    /// A guest follows the host's run: Gauntlet's pages as the host has them (a finished run kept as a team best here
    /// too), shown over the lobby while the run is up; Challenge's pages are the host's alone.
    pub(super) fn team_follow(&mut self, out: &mut Vec<Effect>) {
        let Some(r) = self.net.room.as_ref() else { return };
        if r.team == TEAM_CHALLENGE {
            (self.challenge.team, self.challenge.guest) = (true, true);
            return;
        }
        if r.team != TEAM_GAUNTLET {
            return;
        }
        if r.run.is_empty() {
            self.net.team.wire.clear();
            if self.screen == Screen::Gauntlet {
                (self.screen, self.sel) = (Screen::Lobby, 0);
            }
            return;
        }
        if r.run != self.net.team.wire {
            let text = r.run.clone();
            let Ok(w) = serde_json::from_str::<Wire>(&text) else { return };
            self.net.team.wire = text;
            // F27: the host's own run: its ladder's format; this machine's own bests aren't its
            self.net.team.own = w.own;
            let g = &mut self.gauntlet;
            if !g.team {
                (g.team, g.best) = (true, if w.own { None } else { gauntlet::saved().team });
            }
            g.doubles = w.doubles;
            (g.start, g.games) = (w.start, w.games);
            match w.over {
                Some((run, lost)) if w.page == 2 => {
                    if g.over.as_ref().is_none_or(|o| o.run != run) {
                        g.run = Some(run);
                        self.gauntlet_end(lost, out);
                    }
                }
                _ => {
                    g.page = if w.run.is_some() { Page::Ladder } else { Page::Setup };
                    (g.run, g.over) = (w.run, None);
                }
            }
        }
        if self.screen == Screen::Lobby && !self.lobby_asking() {
            (self.screen, self.sel) = (Screen::Gauntlet, 0);
        }
    }

    /// At a team-up match's launch, on every machine: the menu kept for the way back knows the match (the host's
    /// Gauntlet run takes its result; Challenge's result goes to this machine's own save by its rules), no earlier
    /// result waiting, and a Challenge match's rules in the flags.
    pub(super) fn team_kept(&mut self, room: &Room, flags: Vec<String>) -> Vec<String> {
        if room.team == 0 || room.run.is_empty() {
            return flags;
        }
        save_game::clear_result();
        let Ok(w) = serde_json::from_str::<Wire>(&room.run) else { return flags };
        if room.team == TEAM_GAUNTLET {
            self.gauntlet.playing = self.net.hosting && self.gauntlet.team && self.gauntlet.run.is_some();
            return flags;
        }
        let Some(m) = w.challenge else { return flags };
        if room.team == TEAM_DAILY {
            // F43: the tier as the host sent it, on every machine; its result is the host's team run's
            if self.net.hosting {
                self.daily_team_kept();
            }
            let entry = crate::play::challenge::Entry { id: m.id, rank: 0, wins_needed: 0, reward: None, was_cleared: false, cleared_count: 0 };
            return challenge_rules(flags, &m.setup(entry));
        }
        if !self.net.hosting {
            self.net.team.own = w.own;
        }
        let c = &mut self.challenge;
        if c.table.is_empty() {
            c.table = super::super::challenge_screen::table();
        }
        if c.progress.is_none() {
            c.progress = Some(super::super::challenge_screen::saved(&c.table));
        }
        let Some(entry) = c.progress.as_ref().filter(|_| m.id < c.table.len()).map(|p| p.entry(&c.table, m.id)) else { return flags };
        let s = m.setup(entry);
        let flags = challenge_rules(flags, &s);
        (c.team, c.guest, c.at, c.done) = (true, !self.net.hosting, m.id, None);
        // F27: the host's own progress: a guest's save is left alone
        c.own = w.own;
        if c.guest || c.setup.is_none() {
            c.setup = Some(s);
        }
        c.playing = true;
        flags
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::Dev;
    use super::super::View;
    use super::*;
    use crate::net::Pick;

    fn lobby(mode: u8, hosting: bool) -> Menu {
        let mut r = Room { doubles: true, team: mode, seats: vec![None; 4], ..Room::default() };
        r.names.extend([(HOST.to_string(), "Ann".to_string()), ("g".into(), "Bo".into())]);
        r.seats[0] = Some(Seat { peer: HOST.into(), pick: Pick::disc(3, 1) });
        r.seats[1] = Some(Seat { peer: "g".into(), pick: Pick::disc(5, 0) });
        r.ready.insert("g".into());
        let me = if hosting { HOST } else { "g" };
        let net = View { room: Some(r), hosting, me: me.into(), go: Some(super::super::Go::Host), ..View::default() };
        Menu { screen: Screen::Lobby, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() }
    }

    fn net(fx: &[Effect]) -> Vec<Cmd> {
        fx.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
    }

    fn ladder() -> Vec<gauntlet::Rung> {
        (0..5u8).map(|r| gauntlet::Rung { rank: r, picks: vec![(gauntlet::Char::Disc(r as usize * 2), 0), (gauntlet::Char::Disc(r as usize * 2 + 1), 5), (gauntlet::Char::Disc(13), r as usize % 4)] }).collect()
    }

    /// The mode pill cycles Singles / Doubles / Tournament as before; on a team-up lobby it opens the Team up menu,
    /// whose rows change the lobby's mode for everyone; Singles leaves team-up, Cancel changes nothing.
    #[test]
    fn mode_pill_opens_the_team_menu() {
        let mut m = lobby(0, true);
        let mut out = Vec::new();
        m.mode_next(2, &mut out);
        assert_eq!(net(&out), [Cmd::Tour(true)], "plain doubles: on to Tournament as before");
        m.net.room.as_mut().unwrap().tour = true;
        out.clear();
        m.mode_next(2, &mut out);
        assert_eq!((m.net.team.ask, m.sel, net(&out).len()), (Some(true), SINGLES_ROW, 0), "Tournament: the Team up menu, on Singles");
        m.team_ask_step(Press { ok: true, ..Default::default() }, &mut out);
        assert_eq!((m.net.team.ask, net(&out)), (None, vec![Cmd::Tour(false)]), "✕: back to Singles as before");
        m.net.room.as_mut().unwrap().tour = false;
        m.net.room.as_mut().unwrap().team = TEAM_GAUNTLET;
        out.clear();
        m.mode_next(2, &mut out);
        assert_eq!((m.net.team.ask, net(&out).len()), (Some(true), 0));
        let down = Press { down: true, ..Default::default() };
        let ok = Press { ok: true, ..Default::default() };
        m.team_ask_step(down, &mut out);
        out.clear();
        m.team_ask_step(ok, &mut out);
        assert_eq!((m.net.team.ask, net(&out)), (None, vec![Cmd::TeamUp(TEAM_CHALLENGE)]));
        let mut m = lobby(TEAM_GAUNTLET, true);
        m.mode_next(2, &mut out);
        for _ in 0..3 {
            m.team_ask_step(down, &mut out);
        }
        out.clear();
        m.team_ask_step(ok, &mut out);
        assert_eq!(net(&out), [Cmd::Doubles(false)], "Singles: out of team-up, the party kept");
        m.mode_next(2, &mut out);
        out.clear();
        m.team_ask_step(Press { back: true, ..Default::default() }, &mut out);
        assert_eq!((m.net.team.ask, net(&out).len(), m.screen), (None, 0, Screen::Lobby));
    }

    /// B807: ↑↓ in the Team up menu over the Online menu move only the popup: on a view short enough that the page
    /// scrolls, its rows are drawn where they were before the popup opened, and Cancel puts its hand back on Team up.
    #[test]
    fn team_menu_leaves_the_online_page_still() {
        use super::super::super::{Anchor, Draw, Grid, Text};
        let text = Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
        // the page's rows as drawn (which rows, and their tap rects), without the popup over it
        let rows = |m: &Menu| {
            let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
            super::super::online_screen(&mut d, m, 0.0);
            d.hits.iter().filter_map(|h| if let Act::Row(i, _) = h.act { Some((i, h.rect)) } else { None }).collect::<Vec<_>>()
        };
        let team = super::super::TEAM_ROW;
        let mut m = Menu { screen: Screen::Online, sel: team, grid: Grid::fit_at(32.0 / 9.0, 2.0), ..Menu::default() };
        let page = rows(&m);
        let singles = Menu { sel: 0, ..Menu { screen: Screen::Online, grid: m.grid, ..Menu::default() } };
        assert_ne!(page, rows(&singles), "the view must be short enough to scroll");
        let mut out = Vec::new();
        m.team_ask(false, &mut out);
        let down = Press { down: true, ..Default::default() };
        let up = Press { up: true, ..Default::default() };
        for k in [up, down, down, down, up, down, down, down] {
            m.team_ask_step(k, &mut out);
            assert_eq!(rows(&m), page, "popup on row {}", m.sel);
        }
        m.team_ask_step(Press { back: true, ..Default::default() }, &mut out);
        assert_eq!((m.net.team.ask, m.sel, rows(&m)), (None, team, page));
    }

    /// F42: an ordinary lobby goes into Team up without re-hosting: Doubles → Tournament → the Team up menu, whose
    /// Gauntlet, Challenge or (F43) Daily challenge changes the lobby's mode for everyone.
    #[test]
    fn ordinary_lobby_into_team_up() {
        let up = Press { up: true, ..Default::default() };
        let ok = Press { ok: true, ..Default::default() };
        for (ups, mode) in [(3, TEAM_GAUNTLET), (2, TEAM_CHALLENGE), (1, TEAM_DAILY)] {
            let mut m = lobby(0, true);
            m.net.room.as_mut().unwrap().tour = true;
            let mut out = Vec::new();
            m.mode_next(2, &mut out);
            for _ in 0..ups {
                m.team_ask_step(up, &mut out);
            }
            out.clear();
            m.team_ask_step(ok, &mut out);
            assert_eq!((m.net.team.ask, m.screen, net(&out)), (None, Screen::Lobby, vec![Cmd::TeamUp(mode)]));
        }
    }

    /// F42: the Team up menu opened by Tab on the online character select goes back there on Cancel (or ○), and after
    /// a mode change too; from the lobby it stays in the lobby.
    #[test]
    fn team_menu_from_chars_goes_back() {
        let back = Press { back: true, ..Default::default() };
        let ok = Press { ok: true, ..Default::default() };
        let down = Press { down: true, ..Default::default() };
        let mut m = lobby(TEAM_GAUNTLET, true);
        (m.screen, m.sel) = (Screen::Chars, 5);
        let mut out = Vec::new();
        m.mode_next(0, &mut out);
        assert_eq!((m.net.team.ask, m.screen), (Some(true), Screen::Lobby), "drawn over the lobby");
        m.team_ask_step(back, &mut out);
        assert_eq!((m.net.team.ask, m.screen, m.sel), (None, Screen::Chars, 5), "○: the select again");
        m.mode_next(0, &mut out);
        for _ in 0..4 {
            m.team_ask_step(down, &mut out);
        }
        out.clear();
        m.team_ask_step(ok, &mut out);
        assert_eq!((m.screen, net(&out).len()), (Screen::Chars, 0), "Cancel: the select again");
        m.mode_next(0, &mut out);
        m.team_ask_step(down, &mut out);
        out.clear();
        m.team_ask_step(ok, &mut out);
        assert_eq!((m.screen, net(&out)), (Screen::Chars, vec![Cmd::TeamUp(TEAM_CHALLENGE)]), "a mode change: the select too");
        m.screen = Screen::Lobby;
        m.mode_next(0, &mut out);
        m.team_ask_step(back, &mut out);
        assert_eq!((m.screen, m.sel, m.net.team.from), (Screen::Lobby, 0, None));
    }

    /// F42: a machine's second local player joins the team in a seat no other machine's player takes: the host's two
    /// players on side one when alone; with a guest in, the host and the guest's first player.
    #[test]
    fn second_local_player_joins() {
        let mut m = lobby(TEAM_GAUNTLET, true);
        let r = m.net.room.as_mut().unwrap();
        r.seats[1] = Some(Seat { peer: HOST.into(), pick: Pick::disc(7, 2) });
        r.names.remove("g");
        m.gauntlet = gauntlet::Gauntlet { team: true, run: Some(Run::team(&ladder(), 0, (3, 1), 4, 9)), page: Page::Ladder, ..Default::default() };
        let mut out = Vec::new();
        m.team_match(&mut out);
        let cmds = net(&out);
        let Some(Cmd::Lineup(true, seats)) = cmds.iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{cmds:?}") };
        let side: Vec<(&str, usize)> = seats[..2].iter().map(|s| s.as_ref().map(|s| (s.peer.as_str(), s.pick.char)).unwrap()).collect();
        assert_eq!(side, [(HOST, 3), (HOST, 7)]);
        assert!(seats[2..].iter().all(|s| s.as_ref().is_some_and(|s| !s.human())));
        // two players on each machine: the host's first and the guest's first
        let mut m = lobby(TEAM_GAUNTLET, true);
        m.net.room.as_mut().unwrap().seats[2] = Some(Seat { peer: "g".into(), pick: Pick::disc(9, 0) });
        m.net.room.as_mut().unwrap().seats[3] = Some(Seat { peer: HOST.into(), pick: Pick::disc(7, 2) });
        m.gauntlet = gauntlet::Gauntlet { team: true, run: Some(Run::team(&ladder(), 0, (3, 1), 4, 9)), page: Page::Ladder, ..Default::default() };
        out.clear();
        m.team_match(&mut out);
        let cmds = net(&out);
        let Some(Cmd::Lineup(true, seats)) = cmds.iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{cmds:?}") };
        let side: Vec<(&str, usize)> = seats[..2].iter().map(|s| s.as_ref().map(|s| (s.peer.as_str(), s.pick.char)).unwrap()).collect();
        assert_eq!(side, [(HOST, 3), ("g", 5)]);
    }

    /// The host's Gauntlet: Start opens the team's Setup (its best the team best), a run is a doubles ladder of
    /// computer pairs, Play lines the match up (the two people on side one, the pair across) and starts it once the
    /// lobby has the line-up.
    #[test]
    fn gauntlet_lineup_and_start() {
        let mut m = lobby(TEAM_GAUNTLET, true);
        let mut out = Vec::new();
        assert!(m.team_setup(&mut out));
        assert_eq!((m.screen, m.gauntlet.team, m.gauntlet.you, m.gauntlet.costume), (Screen::Gauntlet, true, Some(crate::play::main_menu::Who::Disc(3)), 1));
        let l = ladder();
        m.gauntlet.run = Some(Run::team(&l, 1, (3, 1), 4, 7));
        m.gauntlet.page = Page::Ladder;
        let r = m.gauntlet.run.clone().unwrap();
        let pair = r.pair.clone().unwrap();
        assert!(pair.0 != r.foe.0, "two characters across the net");
        out.clear();
        m.team_match(&mut out);
        let cmds = net(&out);
        let Some(Cmd::Lineup(true, seats)) = cmds.iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{cmds:?}") };
        let peers: Vec<&str> = seats.iter().map(|s| s.as_ref().unwrap().peer.as_str()).collect();
        assert_eq!(peers, [HOST, "g", CPU, CPU]);
        assert_eq!((seats[2].as_ref().unwrap().pick.char, seats[3].as_ref().unwrap().pick.char), (r.foe.0.disc().unwrap(), pair.0.disc().unwrap()));
        assert!(cmds.iter().any(|c| matches!(c, Cmd::TeamRun(w) if !w.is_empty())));
        assert!(!cmds.contains(&Cmd::Start), "not before the lobby has the line-up");
        m.net.room.as_mut().unwrap().ver += 1;
        out.clear();
        m.team_match(&mut out);
        assert!(net(&out).contains(&Cmd::Start) && m.gauntlet.playing);
    }

    /// A teammate gone: the computer plays their side and the run goes on; someone still on a result screen holds the
    /// next match.
    #[test]
    fn partner_left_and_waiting() {
        let mut m = lobby(TEAM_GAUNTLET, true);
        m.gauntlet = gauntlet::Gauntlet { team: true, run: Some(Run::team(&ladder(), 0, (3, 1), 4, 9)), page: Page::Ladder, ..Default::default() };
        m.net.room.as_mut().unwrap().ready.clear();
        let mut out = Vec::new();
        m.team_match(&mut out);
        assert!(net(&out).is_empty() && m.net.team.start_at.is_some() && m.net.status.contains("Bo"), "{:?}", m.net.status);
        let r = m.net.room.as_mut().unwrap();
        r.names.remove("g");
        r.seats[1] = None;
        out.clear();
        m.team_match(&mut out);
        let cmds = net(&out);
        let Some(Cmd::Lineup(true, seats)) = cmds.iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{cmds:?}") };
        assert_eq!(seats[1].as_ref().unwrap().peer, CPU);
        assert!(m.net.team.partner.is_some(), "the computer partner's pick kept for the next match");
    }

    /// A guest follows the host's Gauntlet: its pages over the lobby, a finished run kept as its own team best, and the
    /// lobby again when the host closes the pages. ○ asks to leave.
    #[test]
    fn guest_follows_gauntlet() {
        let mut host = lobby(TEAM_GAUNTLET, true);
        let mut out = Vec::new();
        host.team_setup(&mut out);
        let run = Run::team(&ladder(), 0, (3, 1), 4, 3);
        (host.gauntlet.run, host.gauntlet.page) = (Some(run.clone()), Page::Ladder);
        let wire = host.team_wire();
        let mut g = lobby(TEAM_GAUNTLET, false);
        g.net.room.as_mut().unwrap().run = wire;
        g.team_follow(&mut out);
        assert_eq!((g.screen, g.gauntlet.team, g.gauntlet.page, g.gauntlet.run.as_ref()), (Screen::Gauntlet, true, Page::Ladder, Some(&run)));
        host.gauntlet.over = Some(gauntlet::Over { run: run.clone(), lost: Some([1, 4]), new_best: false });
        (host.gauntlet.run, host.gauntlet.page) = (None, Page::Over);
        g.net.room.as_mut().unwrap().run = host.team_wire();
        out.clear();
        g.team_follow(&mut out);
        assert_eq!((g.gauntlet.page, g.gauntlet.best.is_some()), (Page::Over, true));
        assert!(out.contains(&Effect::GauntletSave), "the team best kept here too");
        g.net.room.as_mut().unwrap().run.clear();
        g.team_follow(&mut out);
        assert_eq!(g.screen, Screen::Lobby);
        g.screen = Screen::Gauntlet;
        out.clear();
        assert!(g.team_gauntlet_step(Press { ok: true, ..Default::default() }, &mut out) && out.is_empty(), "a guest only watches");
    }

    /// The rest: `save` keeps a team best apart from the solo run and best.
    #[test]
    fn team_best_kept_apart() {
        let mut m = Menu::default();
        let solo = gauntlet::Best { wins: 3, start: 0, top: 2 };
        let team = gauntlet::Best { wins: 1, start: 0, top: 0 };
        let old = gauntlet::Saved { run: None, best: Some(solo), team: None, ..Default::default() };
        m.gauntlet = gauntlet::Gauntlet { team: true, best: Some(team), ..Default::default() };
        let s = gauntlet::saved_text(&m, old.clone());
        assert_eq!((s.best, s.team), (Some(solo), Some(team)));
    }

    /// F43: the host's Start on a Daily challenge lobby opens the team run's page over the lobby; Play lines the day's
    /// first tier up (the two people against its two computer players) and the run's wire gives host and guest the
    /// same match: the same flags, the tier's override on both computer players. The host's launch takes the result.
    #[test]
    fn daily_team_same_tier_on_host_and_guest() {
        use super::super::super::daily_challenge::{team_pairs, team_setup_of, tiers};
        let mut host = lobby(TEAM_DAILY, true);
        let mut out = Vec::new();
        assert!(host.team_setup(&mut out));
        assert!(host.net.daily.team && host.screen == Screen::Lobby);
        out.clear();
        host.online_step(Press { ok: true, ..Default::default() }, &mut out);
        let day = host.net.daily.saved.day.clone();
        let (t, pair) = (tiers(&day)[0].clone(), team_pairs(&day)[0]);
        let cmds = net(&out);
        let Some(Cmd::Lineup(true, seats)) = cmds.iter().find(|c| matches!(c, Cmd::Lineup(..))) else { panic!("{cmds:?}") };
        let chars: Vec<usize> = seats.iter().map(|s| s.as_ref().unwrap().pick.char).collect();
        assert_eq!(chars, [3, 5, t.foe.0, pair.0]);
        let Some(Cmd::TeamRun(wire)) = cmds.iter().find(|c| matches!(c, Cmd::TeamRun(_))) else { panic!("{cmds:?}") };
        let team = host.net.daily.saved.team.clone().unwrap();
        assert_eq!((team.team.as_deref(), team.you, team.partner), (Some("Ann & Bo"), 3, Some(5)));

        let mut room = host.net.room.clone().unwrap();
        room.run = wire.clone();
        let mut kept = host.clone();
        let hf = kept.team_kept(&room, vec!["--play".into()]);
        let gf = lobby(TEAM_DAILY, false).team_kept(&room, vec!["--play".into()]);
        assert_eq!(hf, gf, "host and guest play the same match");
        assert_eq!(hf, challenge_rules(vec!["--play".into()], &team_setup_of(&day, 0).unwrap()));
        let f = crate::play::challenge_setup::Flags::from_args(&hf);
        assert_eq!((f.cpus[1], f.cpus[3]), (t.over, t.over));
        assert!(kept.net.daily.playing && kept.net.daily.saved.team.as_ref().unwrap().playing, "the host's launch takes the result");
        // the host closes the page: back in the lobby, the team page off
        host.online_step(Press { back: true, ..Default::default() }, &mut out);
        assert!(!host.net.daily.team && host.net.daily.setup.is_none() && host.screen == Screen::Lobby);
    }

    /// A Challenge match's launch on a guest: its own save's record of the match, the host's rules in the flags.
    #[test]
    fn challenge_wire_to_setup() {
        let m = Match { id: 4, court: 2, umpire: 1, sets: 1, games: 4, grade: None, handicap: Some(0), fixed_camera: true, markers_off: false, cpus: vec![(1, None, 7), (2, Some(3), 9)], overs: vec![] };
        let entry = crate::play::challenge::Entry { id: 4, rank: 0, wins_needed: 1, reward: None, was_cleared: false, cleared_count: 0 };
        let s = m.setup(entry);
        assert_eq!(Match::of(&s), m);
        let flags = challenge_rules(vec![], &s);
        assert!(flags.contains(&"--fixed-camera".to_string()) && flags.contains(&"--handicap".to_string()));
    }

    /// F41: a computer player's CPU override goes out with the match, so a guest's match plays it too.
    #[test]
    fn challenge_wire_carries_cpu_overrides() {
        use crate::play::cpu_override::Override;
        let over = Override { stats: Some([6; 5]), rank: Some(12) };
        let m = Match { id: 4, court: 2, umpire: 1, sets: 1, games: 4, grade: None, handicap: None, fixed_camera: false, markers_off: false, cpus: vec![(1, None, 7), (2, Some(3), 9)], overs: vec![Override::default(), over] };
        let entry = crate::play::challenge::Entry { id: 4, rank: 0, wins_needed: 1, reward: None, was_cleared: false, cleared_count: 0 };
        let back: Match = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        let s = back.setup(entry);
        assert_eq!((s.cpus[0].over, s.cpus[1].over), (Override::default(), over));
        assert_eq!(Match::of(&s), m);
        let f = crate::play::challenge_setup::Flags::from_args(&challenge_rules(vec![], &s));
        assert_eq!(f.cpus[3], over);
    }
}
