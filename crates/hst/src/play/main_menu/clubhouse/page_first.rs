//! F87: with Online on, a mode tile opens its own page first, as it does with Online off: Challenge its match list,
//! Gauntlet its Setup or Ladder, Daily the day's page (Match already opens its Singles / Doubles pick, Tournament the
//! cup's Who's playing?). The lobby, with its code, seats and join bars, opens only where the page would go on to the
//! character select: Challenge and Gauntlet open to online as their △ does, the Daily page hosts a lobby teaming up
//! on the Daily challenge. A lobby kept open still opens again straight from the tile.

use super::*;
use crate::net::{TEAM_CHALLENGE, TEAM_GAUNTLET, daily::TEAM_DAILY};

impl Menu {
    /// Whether ✕ on mode tile `r` with Online on opens the mode's own page (`club_page_open`) rather than a lobby.
    pub(super) fn club_page_first(&self, r: Row) -> bool {
        matches!(r, Row::Challenge | Row::Gauntlet | Row::Daily) && !self.lobby_kept()
    }

    /// The mode's own page, opened as with Online off; its way on to the character select opens the lobby
    /// (`club_lobby_at_select`).
    pub(super) fn club_page_open(&mut self, r: Row, out: &mut Vec<Effect>) {
        self.club.alone = false;
        match r {
            Row::Challenge => self.challenge_open(out),
            Row::Gauntlet => self.gauntlet_open(out),
            Row::Daily => {
                out.push(Effect::Online(super::super::online::Fx::Load));
                self.club.came = Some(Row::Daily);
                self.daily_open(out);
                self.screen = Screen::Online;
            }
            _ => {}
        }
    }

    /// On a mode's page opened with Online on, the step that would open the character select for team-up mode
    /// `mode` (Challenge, Gauntlet or Daily) opens the lobby instead: the roster there is the select. Not once the
    /// host has played alone from such a lobby (nobody joined): the run goes on here until home. True: the lobby's
    /// opening.
    pub(in crate::play::main_menu) fn club_lobby_at_select(&mut self, mode: u8, out: &mut Vec<Effect>) -> bool {
        if !on() || self.club.party != Party::Online || self.online() || self.club.alone {
            return false;
        }
        match mode {
            TEAM_CHALLENGE | TEAM_GAUNTLET => {
                if !self.reopen_kept(out) {
                    self.open_to_online(mode, out);
                }
            }
            TEAM_DAILY => {
                // the page left for the lobby, as its Back leaves it
                self.net.daily.open = false;
                self.online_prep(self.p1.unwrap_or(Dev::Keys), out);
                self.club.came = Some(Row::Daily);
                self.club_online(Row::Daily, out);
            }
            _ => return false,
        }
        true
    }

    /// The host played alone from a lobby a page opened to online (nobody joined): the page's next character
    /// selects stay here, until home.
    pub(in crate::play::main_menu) fn club_played_alone(&mut self) {
        self.club.alone = true;
    }
}
