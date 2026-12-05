//! F81: the Mode menu on the local Match roster: 1P's L3 (keyboard: M) or a tap on the roster's Mode button opens the
//! same menu the online lobby's Mode button opens (`online::mode_menu`: Match Singles / Doubles, Tournament Singles /
//! Doubles, Team up Gauntlet / Challenge / Daily challenge, Cancel; the mode now carries the dot). Match Singles /
//! Doubles swaps the roster's format as devices joining do (picks follow their seats); another mode goes to its setup
//! page with the seats kept; ○, Cancel or a press off the box leaves the roster as it was.

use super::online::mode_menu::{self, Choice};
use super::pointer::{Act, OK};
use super::{Dev, Draw, Effect, Menu, Press, Screen};

impl Menu {
    /// Whether this is a local Match roster (not a Challenge, Gauntlet, Daily or Tournament pick, not online).
    pub(super) fn match_roster(&self) -> bool {
        self.screen == Screen::Chars && !self.online() && self.contest.is_none() && self.tour.pick.is_none()
    }

    /// Whether `dev`'s L3 opens the Mode menu here: 1P's device on a local Match roster, the menu not up yet.
    pub(super) fn mode_local_opens(&self, dev: Dev) -> bool {
        self.match_roster() && self.mode_local.is_none() && self.lead() == Some(dev)
    }

    /// The roster's mode now, as the Mode menu marks it.
    fn mode_local_now(&self) -> Choice {
        Choice::Match(self.doubles)
    }

    /// L3 on the local Match roster: the Mode menu, its cursor on the mode now (true: taken).
    pub(super) fn mode_local_open(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !k.mode || !self.mode_local_opens(dev) {
            return false;
        }
        self.mode_local = Some(mode_menu::place(self.mode_local_now()));
        (self.card_hover, self.carry) = (None, None);
        out.push(Effect::Sound(2));
        true
    }

    /// A press while the local Mode menu is up (true: it is up, and takes every device's presses): 1P's arrows move,
    /// ✕ picks, ○ cancels; the other devices wait.
    pub(super) fn mode_local_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(mut row) = self.mode_local else { return false };
        if !self.match_roster() {
            // the roster left under it (a match, a dropped device): nothing stays up
            self.mode_local = None;
            return false;
        }
        if self.lead() != Some(dev) {
            return true;
        }
        mode_menu::move_cursor(k, &mut row, out);
        self.mode_local = Some(row);
        if !k.ok && !k.back {
            return true;
        }
        let pick = if k.back { Choice::Cancel } else { mode_menu::choice(row).unwrap_or(Choice::Cancel) };
        self.mode_local = None;
        self.mode_local_pick(pick, out);
        true
    }

    /// The Mode menu's pick on the local roster.
    fn mode_local_pick(&mut self, pick: Choice, out: &mut Vec<Effect>) {
        use super::home::Row;
        match pick {
            Choice::Cancel => out.push(Effect::Sound(1)),
            Choice::Match(d) if d == self.doubles => out.push(Effect::Sound(1)),
            Choice::Match(_) => {
                // as before Play's mode list (B375): the picks follow their seats
                self.swap_mode(true);
                out.push(Effect::Sound(2));
            }
            Choice::Tour(d) => {
                self.club_chose(Row::Tournament);
                self.tour_open(out);
                // a fresh cup's format as picked (a saved cup keeps its own; too many people for singles keep doubles)
                if self.tour.cup.is_none() && self.tour.entry.rules.doubles != d {
                    self.tour.entry.toggle_doubles();
                }
                out.push(Effect::Sound(2));
            }
            Choice::Team(m) if m == crate::net::TEAM_GAUNTLET => {
                self.club_chose(Row::Gauntlet);
                self.gauntlet_open(out);
                out.push(Effect::Sound(2));
            }
            Choice::Team(m) if m == crate::net::TEAM_CHALLENGE => {
                self.club_chose(Row::Challenge);
                self.challenge_open(out);
                out.push(Effect::Sound(2));
            }
            Choice::Team(_) => {
                // the Daily challenge's page, as the Clubhouse's Daily tile opens it (the day's board fetched online)
                self.club_chose(Row::Daily);
                out.push(Effect::Online(super::online::Fx::Load));
                self.club.came = Some(Row::Daily);
                self.daily_open(out);
                self.daily_duo_open();
                self.screen = Screen::Online;
            }
        }
    }

    /// The pointer over the local Mode menu (none: not up): a choice hovered takes the cursor, tapped picks it.
    pub(super) fn mode_local_point(&mut self, dev: Dev, act: Act, tap: bool) -> Option<Vec<Effect>> {
        self.mode_local.filter(|_| self.match_roster())?;
        let mut out = Vec::new();
        match act {
            Act::Row(i, k) if mode_menu::choice(i).is_some() => {
                if self.mode_local != Some(i) {
                    self.mode_local = Some(i);
                    out.push(Effect::Sound(0));
                }
                if tap {
                    out.extend(self.step(self.lead().unwrap_or(dev), k));
                }
            }
            Act::Press(k) if tap => out = self.step(self.lead().unwrap_or(dev), k),
            _ => {}
        }
        Some(out)
    }
}

/// The Mode menu over the local roster while it's up, dimming the roster under it.
pub(super) fn draw(d: &mut Draw, m: &Menu) {
    let Some(row) = m.mode_local.filter(|_| m.match_roster()) else { return };
    d.anchor = super::Anchor::Span;
    d.q(super::Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = super::Anchor::Centre;
    let [_, top, _, bottom] = m.grid.view;
    mode_menu::draw_menu_help(d, [top, bottom], row, Some(m.mode_local_now()), "The dot is the mode now. Your players come along.");
}

/// The tap on the roster's Mode button: L3, as 1P's.
pub(super) const TAP: Press = Press { ok: false, mode: true, ..OK };

#[cfg(test)]
#[path = "mode_local_tests.rs"]
mod tests;
