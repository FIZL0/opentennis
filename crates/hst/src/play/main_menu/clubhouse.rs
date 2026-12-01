//! F22: the Clubhouse main menu (concept K3, round 2, approved 2026-11-30; F25: concept K4 round 3, approved 2026-12-01). A sky that follows
//! the local hour (morning, day, sunset, night) behind the disc's court photo, softened and slowly panning; the main
//! rows as big colour tiles in two columns, Online top right, each with its tagline wrapped under its name; the chosen
//! tile grows inside a gold rim of its own rounded shape, its words staying put. A press squashes the tile before it
//! opens. On the right the player card: player 1 (the first saved name; L1 / R1 flip to the others), your favorite
//! character (else the last one played) live in 3D, the Challenge and Gauntlet numbers, and the career stats rows.
//! Quit along the foot.
//!
//! The rows and what ✕ does are `home.rs`'s (`main_rows`, `main_step`); up / down walk them as before, left / right
//! jump to the other column. `HST_MAIN_STYLE=list` brings the old list back; `HST_CLUB_HOUR=18` picks the sky's hour
//! (for shots), `HST_CLUB_RAW=1` shows the court photo untreated.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

mod backdrop;
mod bar;
mod layout;
mod player_card;
#[cfg(test)]
mod tests;
mod tiles;

use self::backdrop::*;
use self::bar::*;
use self::layout::*;
use self::player_card::card;
pub(super) use self::player_card::{big_card, big_card_named};
use self::tiles::*;
pub(super) use self::tiles::{chosen_tile, continue_tagline, faces};

use super::home::{Row, para};
use super::{Anchor, Dev, Draw, Effect, Menu, Press, Screen, Tex, Text, WHITE, Who, pointer};

const INK: [f32; 3] = [15.0; 3];
const GOLD: [f32; 3] = [128.0, 112.0, 30.0];
/// How long a pressed tile squashes before its row opens (s).
const PRESS: f32 = 0.14;
/// The gap between tiles, a tile's width.
const GAP: f32 = 10.0;
const TILE_W: f32 = 170.0;

/// The Clubhouse's moving parts: a tile's press waiting for its squash, and which saved player the card shows.
#[derive(Debug, Default, Clone)]
pub(super) struct Club {
    /// The press: who pressed, the row, seconds since.
    press: Option<(Dev, usize, f32)>,
    /// The press's ✕ going through to `main_step` now.
    firing: bool,
    /// The live menu runs: presses wait for their squash (tests' presses open at once).
    live: bool,
    /// F25: which saved player the card shows (0 = player 1, the main one; L1 / R1 flip it).
    card: usize,
}

/// Whether the main screen is the Clubhouse (not `HST_MAIN_STYLE=list`).
pub(super) fn on() -> bool {
    static LIST: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("HST_MAIN_STYLE").is_ok_and(|s| s == "list"));
    !*LIST
}

/// Whether the player card's 3D preview is up (`previews.rs` draws it on the main screen).
pub(super) fn card_shown(m: &Menu) -> bool {
    on() && m.screen == Screen::Main && !m.saved.open
}

impl Menu {
    /// The player card's character: the first favorite on the roster, else 1P's last pick.
    pub(super) fn card_who(&self) -> (Who, bool) {
        match self
            .roster()
            .into_iter()
            .flatten()
            .find(|&w| self.favorite(w))
        {
            Some(w) => (w, true),
            None => (self.pick(0).0, false),
        }
    }

    /// The character preview `p` draws: on the main screen the player card's, else player `p`'s pick.
    pub(super) fn preview_pick(&self, p: usize) -> (Who, usize) {
        if card_shown(self) && p == 0 {
            return (self.card_who().0, 0);
        }
        match self.big_picks().get(p) {
            Some(&w) if matches!(self.screen, Screen::Challenge | Screen::Gauntlet) => w,
            _ => self.pick(p),
        }
    }

    /// F25: the characters Challenge's and Gauntlet's match cards show big in 3D, in preview order:
    /// Challenge the highlighted match's computer players; Gauntlet you and the next computer player.
    pub(super) fn big_picks(&self) -> Vec<(Who, usize)> {
        let disc = |(ch, k): (usize, usize)| (Who::Disc(ch), k % super::COSTUMES);
        match self.screen {
            Screen::Challenge => {
                let c = &self.challenge;
                match c.table.get(c.at) {
                    Some(t) if c.playable(c.at) => t
                        .opponents
                        .iter()
                        .map(|o| disc((o.character() as usize, o.costume.unwrap_or(0) as usize)))
                        .collect(),
                    _ => Vec::new(),
                }
            }
            Screen::Gauntlet => {
                let g = &self.gauntlet;
                match g.page {
                    // F30: a mod character as itself, on its own costume
                    super::gauntlet::Page::Ladder => g
                        .run
                        .iter()
                        .flat_map(|r| r.match_picks())
                        .map(|(c, k)| {
                            (
                                self.gauntlet_face(&c),
                                if matches!(c, super::gauntlet::Char::Disc(_)) {
                                    k % super::COSTUMES
                                } else {
                                    k
                                },
                            )
                        })
                        .collect(),
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }

    /// A main-screen press the tiles take: ←→ to the other column; ✕ squashes the tile first (`club_due` opens it).
    /// True when handled here.
    pub(super) fn club_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !on() {
            return false;
        }
        if self.club.press.is_some() {
            return true;
        }
        // F25: L1 / R1 flip the player card through the saved players; it rests on player 1
        if (k.prev || k.next) && card_flips(self) {
            let n = self.names.saved.len().min(4);
            self.club.card = (self.club.card + if k.next { 1 } else { n - 1 }) % n;
            out.push(Effect::Sound(0));
            return true;
        }
        let rows = self.main_rows();
        let sel = self.sel.min(rows.len() - 1);
        if k.left || k.right {
            let n = shown(&rows).len();
            let lines = n.div_ceil(2);
            if let Some(t) = shown(&rows).iter().position(|&(i, _)| i == sel) {
                let (col, line) = (t / lines, t % lines);
                let other = if col == 0 {
                    lines + line.min(n.saturating_sub(lines + 1))
                } else {
                    line
                };
                if other != t && other < n {
                    self.sel = shown(&rows)[other].0;
                    out.push(Effect::Sound(0));
                }
            }
            return true;
        }
        if k.ok && std::mem::take(&mut self.club.firing) {
            return false;
        }
        if k.ok && self.club.live && rows.get(sel).is_some_and(|&r| r != Row::Quit) {
            self.club.press = Some((dev, sel, 0.0));
            return true;
        }
        false
    }

    /// Each frame (the live menu): a pressed tile's ✕, due once its squash has played.
    pub(super) fn club_due(&mut self, dt: f32) -> Option<(Dev, Press)> {
        self.club.live = true;
        let (dev, row, t) = self.club.press?;
        if self.screen != Screen::Main {
            self.club.press = None;
            return None;
        }
        if t + dt < PRESS {
            self.club.press = Some((dev, row, t + dt));
            return None;
        }
        self.club.press = None;
        self.club.firing = true;
        self.sel = row;
        Some((
            dev,
            Press {
                ok: true,
                ..Default::default()
            },
        ))
    }
}

/// F25: whether L1 / R1 flip the player card (more than one saved player to flip through).
pub(super) fn card_flips(m: &Menu) -> bool {
    on() && m.names.saved.len() > 1
}

/// Whether ←→ move on the main screen now (the chosen row is a tile), for the legend.
pub(super) fn moves(m: &Menu) -> bool {
    on() && m.main_rows().get(m.sel).is_some_and(|&r| r != Row::Quit)
}
/// The main screen as the Clubhouse.
pub(super) fn layout(d: &mut Draw, m: &Menu, text: &Text, pads: usize) {
    let rows = m.main_rows();
    let sel = m.sel.min(rows.len() - 1);
    let lay = lay(m.grid.view, shown(&rows).len());
    let t = d.clock;
    let hour = hour(t);
    let (top, low, wash) = time_of_day(hour);
    backdrop(d, m, lay.view, t, top, low, wash);
    tiles(d, m, text, &rows, sel, &lay, t);
    if let Some((rect, full)) = lay.card {
        card(d, m, rect, full);
    }
    // the tab, top left (the original's yellow Main Menu); Back for the pointer, as the other screens' title tabs
    tab(d, lay.tab);
    header(d, m, pads);
    // Quit along the foot, bottom left
    if let Some(i) = rows.iter().position(|&r| r == Row::Quit) {
        let on = i == sel;
        let label = name(Row::Quit);
        let [x, y] = lay.quit;
        let rect = [x, y, d.width(label, 18.0) + 36.0, 30.0];
        d.pill_at(
            rect,
            [
                INK,
                if on { GOLD } else { [80.0, 70.0, 90.0] },
                if on { GOLD } else { [96.0, 84.0, 108.0] },
            ],
            if on { 128.0 } else { 110.0 },
        );
        d.text(label, x + 18.0, y + 6.0, 18.0, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
    }
}
