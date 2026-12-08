//! F53 (concept K10, option 1, approved 2026-12-01): the Clubhouse is the one play menu, offline and online. F77 (concept
//! K17, option A): the Online toggle top left (`switch.rs`) sits over five mode tiles, Match, Tournament,
//! Challenge, Gauntlet and Daily, two across and centred (B816c: Match top left and Continue the last tile while there's one; B821: no Rematch tile, the last match is Continue's first card);
//! Settings, Extras and Quit are pills top right; no player card. Find a lobby and Mods are the last line of
//! tiles (M209: Mods took Join by code's place, which Find a lobby opens). What a mode tile opens follows the toggle (`club_open`).
//!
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
mod co_op;
mod contest;
mod layout;
// F87: Online on, a mode tile's own page first
mod page_first;
// M203: the Find a lobby tile's live count
mod lobby_count;
mod player_card;
mod profile;
mod switch;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_settle;
#[cfg(test)]
mod tests_back;
#[cfg(test)]
mod tests_hover;
#[cfg(test)]
mod tests_order;
#[cfg(test)]
mod tests_page_first;
#[cfg(test)]
mod tests_profile;
#[cfg(test)]
mod tests_find_kept;
#[cfg(test)]
mod tests_pad_home;
#[cfg(test)]
mod tests_reach;
mod tiles;

use self::backdrop::*;
use self::bar::*;
use self::layout::*;
pub(super) use self::player_card::{big_card, big_card_named};
pub(super) use self::switch::{Party, chip};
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

/// The Clubhouse's moving parts: a tile's press waiting for its squash, who's playing, and where an online page opened
/// from it goes back to.
#[derive(Debug, Default, Clone)]
pub(super) struct Club {
    /// The press: who pressed, the row, seconds since.
    press: Option<(Dev, usize, f32)>,
    /// The press's ✕ going through to `main_step` now.
    firing: bool,
    /// The live menu runs: presses wait for their squash (tests' presses open at once).
    live: bool,
    /// F53: who's playing, as the switch over the tiles has it.
    party: Party,
    /// F53: the tile or pill an online page (a lobby, its select, the lobbies found, Join by code, the Daily page)
    /// was opened from: leaving it comes back home there, not to the old Online menu.
    pub(in crate::play::main_menu) came: Option<Row>,
    /// F53: the online tile waiting behind the newer-version popup (its Play anyway opens it).
    pub(in crate::play::main_menu) pending: Option<Row>,
    /// F54: player 2's device in a Friends here co-op (Challenge, Daily): the partner's seat (`co_op`).
    mate: Option<Dev>,
    /// F56: the mode tile the pages up now were opened from (`club_settle`), so its deeper pages (the select, the
    /// confirm, the lobby) wear the who's-playing chip too.
    mode: Option<Row>,
    /// B815: the tile or pill ✕ last opened a page from (`main_step`), and whether the menu has left home since: back
    /// home, the cursor lands on it again (`club_return`).
    opener: Option<Row>,
    away: bool,
    /// M203: the Find a lobby tile's count of open lobbies and its search.
    count: lobby_count::Count,
    /// B929: the Online toggle switched off with another person in the kept lobby: Leave / Cancel asked, its row.
    pub(in crate::play::main_menu) off_ask: Option<usize>,
    /// F87: the host played alone from a lobby a mode's page opened (nobody joined): that page's next character
    /// selects open here, not a lobby, until home (`club_lobby_at_select`).
    alone: bool,
    /// F88: the name chip's Profile pop-up is up: its row (`profile`).
    pub(in crate::play::main_menu) profile: Option<usize>,
    /// B950: the ask came from Find a lobby (who pressed): Leave opens the lobby list instead of switching Online off.
    find_ask: Option<Dev>,
}

/// F53: the Clubhouse's rows: Match, the other four mode tiles, the update
/// tiles, Continue while there's one (B816c: last, bottom right), Find a lobby and Mods, the switch, then Settings, Extras and Quit.
pub(super) fn rows(m: &Menu) -> Vec<Row> {
    // B816c: Match first (top left), Continue the last tile (bottom right); the rest in their old order
    let mut v = vec![Row::Local];
    v.extend([Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily]);
    if super::mods_screen::updating(m).0 > 0 {
        v.push(Row::ModUpdates);
    }
    if crate::update::latest().is_some() {
        v.push(Row::Update);
    }
    if m.continue_len() > 0 {
        v.push(Row::Continue);
    }
    // F77: Find a lobby and (M209) Mods, tiles on a line of their own under the rest, whatever the Online toggle
    v.extend([Row::FindLobby, Row::Mods]);
    v.extend([Row::Switch, Row::Profile, Row::Settings, Row::Extras]);
    if cfg!(not(any(target_os = "ios", target_os = "android"))) {
        v.push(Row::Quit);
    }
    v
}

/// Whether the main screen is the Clubhouse (not `HST_MAIN_STYLE=list`).
pub(super) fn on() -> bool {
    static LIST: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| std::env::var("HST_MAIN_STYLE").is_ok_and(|s| s == "list"));
    !*LIST
}

/// B817: a tile's name as drawn (the Extras tile reads Donate); B933: an online lobby's title tab reads its opener's.
pub(super) fn tile_name(r: Row) -> &'static str {
    name(r)
}

/// Whether the player card's 3D preview is up (`previews.rs` draws it on the main screen): never, F53 took the card
/// off home.
pub(super) fn card_shown(_: &Menu) -> bool {
    false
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
        // F58: the Daily challenge page's computer players
        if self.daily_page_up() {
            return self.daily_big_picks().get(p).copied().unwrap_or_else(|| self.pick(p));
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
                        .flat_map(|r| r.card_picks())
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

    /// A main-screen press the Clubhouse takes: L1 / R1 (Q / E) flip the Online toggle; ↑↓←→ to the nearest tile, pill or
    /// the toggle that way; ✕ on the toggle flips it; ✕ squashes a tile first (`club_due` opens it). True when handled here.
    pub(super) fn club_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !on() {
            return false;
        }
        if self.club.press.is_some() || self.off_ask_step(k, out) || self.profile_step(k, out) {
            return true;
        }
        // F77: L1 / R1 (Q / E on the keyboard) flip the Online toggle
        if k.prev || k.next {
            self.party_flip(out);
            return true;
        }
        let rows = self.main_rows();
        let sel = self.sel.min(rows.len() - 1);
        let on_switch = rows[sel] == Row::Switch;
        if k.up || k.down || k.left || k.right {
            let lay = lay(home_view(self), &rows);
            let rects = lay.rects(&rows);
            // ↑ from the top tiles: the switch over them (not a pill beside it)
            let top = lay.tiles.first().map_or(f32::MIN, |t| t[1]);
            let tiles = shown(&rows);
            let mid = |r: [f32; 4]| r[0] + r[2] / 2.0;
            // B1018: the pills on a line of their own under the toggle (a narrow view): ↑ from the top tiles and ↓
            // from the toggle land on that line, the pill nearest across
            let under = lay.pills.first().is_some_and(|p| p.1[1] >= lay.toggle[1] + lay.toggle[3]);
            let near_pill = |x: f32| {
                lay.pills.iter().map(|p| p.0).min_by(|&a, &b| (mid(rects[a]) - x).abs().total_cmp(&(mid(rects[b]) - x).abs()))
            };
            let to = if under && (k.down && on_switch || k.up && tiles.iter().any(|&(i, _)| i == sel) && rects[sel][1] <= top) {
                near_pill(mid(rects[sel])).unwrap_or(sel)
            } else if k.up && tiles.iter().any(|&(i, _)| i == sel) && rects[sel][1] <= top {
                self.main_at(Row::Switch)
            } else if k.down && on_switch {
                // ↓ from the switch: the top tile under the middle of it
                let x = mid(rects[sel]);
                tiles
                    .iter()
                    .map(|&(i, _)| i)
                    .filter(|&i| rects[i][1] <= top)
                    .min_by(|&a, &b| (mid(rects[a]) - x).abs().total_cmp(&(mid(rects[b]) - x).abs()))
                    .unwrap_or(sel)
            } else {
                super::online::pill_step(&rects, sel, k)
            };
            if to != sel {
                self.sel = to;
                out.push(Effect::Sound(0));
            }
            return true;
        }
        if k.ok && on_switch {
            self.party_flip(out);
            return true;
        }
        // F56: the row ✕ (or a tap) lands on is the one whose pages wear the chip, whatever was hovered before
        if k.ok {
            self.club.mode = Some(rows[sel]).filter(|r| switch::MODES.contains(r));
        }
        if k.ok && std::mem::take(&mut self.club.firing) {
            return false;
        }
        if k.ok && self.club.live && shown(&rows).iter().any(|&(i, _)| i == sel) {
            self.club.press = Some((dev, sel, 0.0));
            return true;
        }
        false
    }

    /// F53: whether ✕ on row `r` is the Clubhouse's to open (`club_open`): the tiles and pills that are new with it, and
    /// every mode tile with Online on the switch.
    pub(super) fn club_opens(&self, r: Row) -> bool {
        on() && (matches!(r, Row::Tournament | Row::Daily | Row::Switch | Row::FindLobby | Row::Profile)
            || self.club.party == Party::Online && matches!(r, Row::Local | Row::Challenge | Row::Gauntlet))
    }

    /// F53: ✕ on row `r` as who's playing has it. Just me and Friends here: Tournament its cup, Daily the day's page.
    /// Online (after the newer-version popup, once): Match a quick match, Tournament a lobby cup, Challenge, Gauntlet
    /// and Daily their own page (F87: the lobby teaming up in that mode at its character select; a kept lobby at
    /// once); Find a lobby the lobbies found.
    pub(super) fn club_open(&mut self, dev: Dev, r: Row, out: &mut Vec<Effect>) {
        let online = self.club.party == Party::Online || r == Row::FindLobby;
        match r {
            Row::Switch => {}
            // F88: the name chip opens its Profile pop-up, whoever's playing
            Row::Profile => self.profile_open(out),
            // B950: the kept lobby with someone in it is left only once asked (as switching Online off asks)
            Row::FindLobby if self.kept_with_others() => self.find_ask(dev, out),
            _ if online && !self.stale.1 && crate::update::latest().is_some() => {
                (self.stale, self.club.pending) = ((Some(0), true), Some(r));
                out.push(Effect::Sound(2));
            }
            // F87: Challenge, Gauntlet and Daily open their own page first; the lobby comes at the character select
            _ if online && self.club_page_first(r) => self.club_page_open(r, out),
            _ if online => {
                self.online_prep(dev, out);
                self.club.came = Some(r);
                self.club_online(r, out);
            }
            Row::Tournament => self.tour_open(out),
            Row::Daily => {
                // the day's board is fetched online; the seats and Rematch stay as they are
                out.push(Effect::Online(super::online::Fx::Load));
                self.club.came = Some(Row::Daily);
                self.daily_open(out);
                // F54: Friends here: the day's team run, player 2 beside you
                self.daily_duo_open();
                self.screen = Screen::Online;
            }
            _ => {}
        }
    }

    /// F53: back home from an online page opened there (`Club::came`), the network let go. Whether it was.
    pub(super) fn home_from_online(&mut self, out: &mut Vec<Effect>) -> bool {
        let Some(r) = self.club.came.take() else { return false };
        (self.screen, self.sel) = (Screen::Main, self.main_at(r));
        out.push(Effect::Online(super::online::Fx::Off));
        true
    }

    /// F55: back home from an online page, the network let go: on the tile that opened it (`home_from_online`), else
    /// Match's.
    pub(super) fn online_home(&mut self, out: &mut Vec<Effect>) {
        if !self.home_from_online(out) {
            (self.screen, self.sel) = (Screen::Main, self.main_at(Row::Local));
            out.push(Effect::Online(super::online::Fx::Off));
        }
    }

    /// F56: each frame, before any press: home remembers the mode tile it's on (the page it opens and those after it
    /// wear the chip), and an online page's way home (`Club::came`) is dropped once the menu is somewhere it can't
    /// lead from: home, or an offline page that isn't online's (a match launched from a lobby and quit from its pause
    /// menu, a page opened to online from), so a later lobby's Back goes where it was opened from.
    pub(super) fn club_settle(&mut self) {
        let home = self.screen == Screen::Main && !self.saved.open;
        if home {
            self.club.alone = false;
            let rows = self.main_rows();
            self.club.mode = rows.get(self.sel).copied().filter(|r| switch::MODES.contains(r));
        }
        let online_page = matches!(
            self.screen,
            Screen::Online | Screen::Lobbies | Screen::Lobby | Screen::Code | Screen::Mode | Screen::Assign | Screen::Chars | Screen::Confirm | Screen::Playing
        );
        if self.screen == Screen::Main || !(self.online() || online_page) {
            self.club.came = None;
        }
    }

    /// F56: the chip a page's title band shows: who's playing on a page a mode tile opened (`label`, its name on the
    /// title tab) and on the pages after it (the select, the confirm, a lobby: Online while one is up); none on home,
    /// Settings, Mods or Extras.
    pub(super) fn page_chip(&self, label: Option<&'static str>) -> Option<&'static str> {
        if let Some(c) = chip(self, label) {
            return Some(c);
        }
        let deeper = matches!(
            self.screen,
            Screen::Mode
                | Screen::Assign
                | Screen::Chars
                | Screen::Confirm
                | Screen::Online
                | Screen::Lobbies
                | Screen::Lobby
                | Screen::Tournament
                | Screen::Gauntlet
                | Screen::Challenge
        );
        if !on() || !deeper || self.club.mode.is_none() {
            return None;
        }
        Some(if self.online() && self.club.party != Party::Online { Party::Online.words() } else { self.party_chip() })
    }

    /// B815: ✕ on home row `r`: the page it opens comes back to it (`club_return`).
    pub(super) fn club_chose(&mut self, r: Row) {
        (self.club.opener, self.club.away) = (Some(r), false);
    }

    /// B815: after each step and each frame: back home from a page a tile or pill opened (`club_chose`), the cursor on
    /// that tile, whichever row the page itself chose; the splash forgets it (arriving from it, the first tile). Not
    /// for Continue (B821: its last match too): back from their match is Match's (B440).
    pub(super) fn club_return(&mut self) {
        let Some(r) = self.club.opener.filter(|_| on()) else { return };
        match self.screen {
            Screen::Press => self.club.opener = None,
            Screen::Main if self.saved.open => {}
            Screen::Main => {
                let rows = self.main_rows();
                if self.club.away {
                    self.club.opener = None;
                    if let Some(i) = rows.iter().position(|&x| x == r).filter(|_| r != Row::Continue) {
                        self.sel = i;
                    }
                } else if rows.get(self.sel) != Some(&r) {
                    // moved on without leaving (a popup over home, a ✕ that opens nothing)
                    self.club.opener = None;
                }
            }
            _ => self.club.away = true,
        }
    }

    /// Each frame (the live menu): a pressed tile's ✕, due once its squash has played.
    pub(super) fn club_due(&mut self, dt: f32) -> Option<(Dev, Press)> {
        self.club.live = true;
        self.club_return();
        self.club_settle();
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

/// Whether L1 / R1 do something on the main screen (F77: they flip the Online toggle), for the legend.
pub(super) fn card_flips(_: &Menu) -> bool {
    on()
}

/// Whether ←→ move on the main screen now (along the switch, or to a tile or pill beside the chosen one), for the
/// legend.
pub(super) fn moves(m: &Menu) -> bool {
    if !on() {
        return false;
    }
    let rows = m.main_rows();
    let sel = m.sel.min(rows.len() - 1);
    if rows[sel] == Row::Switch {
        return true;
    }
    let rects = lay(home_view(m), &rows).rects(&rows);
    [Press { left: true, ..Default::default() }, Press { right: true, ..Default::default() }]
        .into_iter()
        .any(|k| super::online::pill_step(&rects, sel, k) != sel)
}
/// The main screen as the Clubhouse.
pub(super) fn layout(d: &mut Draw, m: &Menu, text: &Text, pads: usize) {
    let rows = m.main_rows();
    let sel = m.sel.min(rows.len() - 1);
    let lay = lay(home_view(m), &rows);
    let t = d.clock;
    let hour = hour(t);
    let (top, low, wash) = time_of_day(hour);
    // B924: the backdrop out to the window's edges, past the safe area and the Safe Area margin the UI keeps in from
    backdrop(d, m, m.grid.reach.out_to_window(lay.view), t, top, low, wash);
    tiles(d, m, text, &rows, sel, &lay, t);
    switch::draw(d, m, &lay, rows[sel] == Row::Switch, t);
    pills(d, &rows, sel, &lay);
    profile::chip(d, m, &rows, sel, &lay);
    header(d, m, pads);
    switch::off_ask_draw(d, m);
    profile::popup(d, m);
}
