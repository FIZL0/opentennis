//! F57: the list menu's Online page (`HST_MAIN_STYLE=list`): the Clubhouse's online tiles as one column of rows —
//! Quick play, host a Singles, Doubles or Tournament lobby, team up for Challenge, Gauntlet or the Daily challenge,
//! Find a lobby, Join by code. A lobby left goes back to the row that opened it; ○ goes home.

use super::super::home::Row;
use super::super::pointer::{Act, OK};
use super::super::{Draw, Effect, Menu, Press, Screen, Tex, WHITE};
use super::{Fx, Go};
use crate::net::Cmd;

/// The page's rows, top to bottom.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::play::main_menu) enum Host {
    Quick,
    Singles,
    Doubles,
    Tournament,
    Challenge,
    Gauntlet,
    Daily,
    Find,
    Code,
}

pub(in crate::play::main_menu) const HOSTS: [Host; 9] =
    [Host::Quick, Host::Singles, Host::Doubles, Host::Tournament, Host::Challenge, Host::Gauntlet, Host::Daily, Host::Find, Host::Code];

impl Host {
    fn words(self) -> &'static str {
        match self {
            Host::Quick => "Quick play",
            Host::Singles => "Host Singles",
            Host::Doubles => "Host Doubles",
            Host::Tournament => "Host Tournament",
            Host::Challenge => "Team up: Challenge",
            Host::Gauntlet => "Team up: Gauntlet",
            Host::Daily => "Team up: Daily",
            Host::Find => "Find a lobby",
            Host::Code => "Join by code",
        }
    }

    fn help(self) -> &'static str {
        match self {
            Host::Quick => "A match now: pick Singles or Doubles, then join the fullest open lobby of it, or open one and wait.",
            Host::Singles => "Open a singles lobby: friends join by its code or the lobby list.",
            Host::Doubles => "Open a doubles lobby for up to four players: friends join by its code or the lobby list.",
            Host::Tournament => "Open a lobby for a knockout cup: friends join, you draw it and play it out match by match.",
            Host::Challenge => "Team up with friends in a doubles lobby and play Challenge together against the computer.",
            Host::Gauntlet => "Team up with friends in a doubles lobby and run the Gauntlet together against the computer.",
            Host::Daily => "Team up with a friend on today's Daily challenge, the same for every player.",
            Host::Find => "Every open lobby, on this network first (no internet needed), then over the internet.",
            Host::Code => "Join a friend's lobby by the code they give you.",
        }
    }

    /// Its pill's colour (`mode_bar`'s): Singles', Doubles', Tournament's, Team up's, Find's.
    fn fill(self) -> usize {
        match self {
            Host::Quick | Host::Singles => 0,
            Host::Doubles => 1,
            Host::Tournament => 2,
            Host::Challenge | Host::Gauntlet | Host::Daily => 4,
            Host::Find | Host::Code => 3,
        }
    }
}

/// The rows' pitch and height, and the widest a row gets.
const PITCH: f32 = 38.0;
const ROW_H: f32 = 30.0;
const ROW_W: f32 = 340.0;

impl Menu {
    /// The list menu's Online (players already set, `online_prep`): this page, on its first row.
    pub(in crate::play::main_menu) fn hosts_open(&mut self, out: &mut Vec<Effect>) {
        (self.screen, self.sel) = (Screen::Online, 0);
        self.net.hosts = Some(0);
        self.net.go = None;
        out.push(Effect::Sound(2));
    }

    /// Whether the menu is on this page (not the Daily challenge's, which shares its screen).
    pub(in crate::play::main_menu) fn on_hosts(&self) -> bool {
        self.screen == Screen::Online && self.net.hosts.is_some() && !self.net.daily.open
    }

    /// One press on the page: ↑↓ the rows, ✕ opens the chosen one, ○ home (the network let go).
    pub(in crate::play::main_menu) fn hosts_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        self.sel = self.sel.min(HOSTS.len() - 1);
        super::step_rows(k, HOSTS.len(), &mut self.sel, out);
        if k.back {
            self.net.hosts = None;
            (self.screen, self.sel) = (Screen::Main, self.main_at(Row::Online));
            out.extend([Effect::Sound(1), Effect::Online(Fx::Off)]);
        } else if k.ok {
            self.net.hosts = Some(self.sel);
            self.host_open(HOSTS[self.sel], out);
        }
    }

    /// Row `h` chosen: its lobby (or the lobby list, or the code's keyboard).
    fn host_open(&mut self, h: Host, out: &mut Vec<Effect>) {
        let team = |m: &mut Menu, kind, out: &mut Vec<Effect>| m.team_host(Cmd::TeamUp(kind), out);
        match h {
            Host::Quick => self.club_online(Row::Local, out),
            Host::Singles | Host::Doubles => {
                (self.net.go, self.net.fit, self.doubles) = (Some(Go::Host), 0, h == Host::Doubles);
                self.online_enter(out);
            }
            Host::Tournament => self.club_online(Row::Tournament, out),
            Host::Challenge => team(self, crate::net::TEAM_CHALLENGE, out),
            Host::Gauntlet => team(self, crate::net::TEAM_GAUNTLET, out),
            Host::Daily => team(self, crate::net::daily::TEAM_DAILY, out),
            Host::Find => self.club_online(Row::FindLobby, out),
            Host::Code => self.club_online(Row::JoinCode, out),
        }
    }

    /// Out of a lobby, the lobby list or the code's keyboard opened here: back on the row that opened it. Whether
    /// it was opened here.
    pub(in crate::play::main_menu) fn hosts_back(&mut self) -> bool {
        let Some(row) = self.net.hosts else { return false };
        (self.screen, self.sel) = (Screen::Online, row);
        true
    }
}

/// The page: a centred column of coloured rows (scrolled on a short view), the chosen row's words on the help line.
pub(in crate::play::main_menu) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    d.frame(8, super::super::WALL);
    d.anchor = super::super::Anchor::Span;
    d.outlined(|d| d.text("<", 10.0, 5.0, 30.0, WHITE));
    d.anchor = super::super::Anchor::Centre;
    let (top, foot) = super::super::home::span(&m.grid);
    let (top, foot) = (top, foot - 30.0);
    // a narrow view (a big Menu Size) narrows the rows so the hand still fits left of them
    let w = ROW_W.min(m.grid.view[2] - m.grid.view[0] - 2.0 * 66.0);
    let x = 320.0 - w / 2.0;
    let sel = m.sel.min(HOSTS.len() - 1);
    let hs = [PITCH; HOSTS.len()];
    // B1113: a finger's drag scrolls it pixel for pixel, the cursor staying put (`pointer::pull`)
    let at = super::super::home::scrolled_on(d, Some(m.screen), &hs, sel, top, foot - top, x + w + 8.0);
    for (i, h) in HOSTS.iter().enumerate() {
        let Some(y) = at[i] else { continue };
        let r = [x, y, w, ROW_H];
        super::super::mode_bar(d, h.fill(), i == sel, r, h.words());
        d.hit(r, Act::Row(i, OK));
        if i == sel {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [x - 60.0 + hand_x, y + ROW_H / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    let words = HOSTS[sel].help();
    d.info(if m.net.status.is_empty() { words } else { &m.net.status });
}

#[cfg(test)]
#[path = "hosts_tests.rs"]
mod tests;
