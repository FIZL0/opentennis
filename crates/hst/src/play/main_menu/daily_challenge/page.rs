//! C51: the Daily challenge page's own side of `Menu`: its name, opening, presses, launch flags and legend.

use super::*;

/// The Daily challenge's day as YYYYMMDD: today's US Eastern date (`board::today`), or in the tests their own
/// Test day (B1166), so which daily is live never changes what a test sees.
pub(super) fn daily_day() -> String {
    #[cfg(test)]
    return std::env::var("HST_DAILY_TEST_DAY").unwrap_or_else(|_| TEST_DAY.into());
    #[cfg(not(test))]
    board::today()
}

/// B1166: the tests' Daily challenge day; `HST_DAILY_TEST_DAY=YYYYMMDD` runs them on another (the day B1165's
/// costume collision showed up on is the default).
#[cfg(test)]
pub(super) const TEST_DAY: &str = "20261214";

impl Menu {
    pub(super) fn daily_name(&self) -> String {
        self.net.cfg.as_ref().map_or_else(|| "Player".into(), |c| c.name.clone())
    }

    /// Today's runs brought up; an earlier day's run left off its board (offline, or the game closed) put on that
    /// day's board.
    pub(super) fn daily_today(&mut self) {
        let name = self.daily_name();
        let d = &mut self.net.daily;
        for (day, kind, modded, run) in d.today(&daily_day()) {
            if cfg!(test) {
                continue;
            }
            let e = d.entry_of(&run, kind, &name);
            let day = board_day(&day, kind == Kind::Team || !modded);
            board::spawn(async move {
                if let Err(e) = board::post(&day, e).await {
                    warn!("daily board {day}: {e}");
                }
            });
        }
    }

    /// The Clubhouse's Daily tile: its page, today's runs and board (the Singles daily's; F54 Friends here: the
    /// Doubles daily's, `daily_duo_open`).
    pub(in super::super) fn daily_open(&mut self, out: &mut Vec<Effect>) {
        self.net.daily.saved = load();
        self.daily_today();
        let d = &mut self.net.daily;
        save(&d.saved);
        d.duo = false;
        d.modded = false;
        d.open = true;
        d.drawn = false;
        d.celebrate = false;
        (d.naming, d.name_later) = (None, false);
        self.sel = d.first_row();
        out.push(Effect::Sound(2));
        self.daily_refresh();
    }

    /// The shown board read again; a finished run not on it yet is put there first.
    pub(super) fn daily_refresh(&mut self) {
        // F85: a default name asks for one first (the run waits off the board)
        self.daily_name_ask();
        let post = self.daily_post();
        let d = &self.net.daily;
        let kind = d.kind();
        fetch(d.board_of(kind), &d.saved.day, kind == Kind::Doubles, d.stock(kind), post);
    }

    /// A press on the Daily challenge page: ↑↓ a row (a tier's card, Play, Leaderboard), ✕ on the next tier's card or
    /// Play picks your player for it on the roster (the run over: reads the board again), ✕ on Leaderboard reads it
    /// again, □ Singles / Doubles, △ Stock / Modded (F70), ○ home.
    pub(in super::super) fn daily_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        // F85: the name keys' own presses, over the page or the celebration
        if self.net.daily.naming.is_some() {
            return self.daily_name_step(k, out);
        }
        // F84: the celebration's own presses
        if self.net.daily.celebrate {
            return self.daily_celebrate_step(k, out);
        }
        if (k.page || k.card) && self.net.daily.fetch.is_some() {
            return out.push(Effect::Sound(1));
        }
        if k.card {
            return self.daily_swap_kind(out);
        }
        // F85: Start (N) changes the name the runs go under
        if k.name && !self.net.daily.team {
            out.push(Effect::Sound(0));
            return self.daily_name_open(false);
        }
        if k.page {
            let d = &mut self.net.daily;
            d.duo = !d.duo;
            self.sel = d.first_row();
            // M201: back on the Singles daily is Just me
            let (duo, mate) = (d.duo, d.mate_dev);
            self.daily_friends_follow(duo, mate);
            out.push(Effect::Sound(0));
            return self.daily_refresh();
        }
        super::super::step_rows(k, ROWS, &mut self.sel, out);
        if k.back {
            self.net.daily.open = false;
            // F53: opened from the Clubhouse's Daily tile: back there (F55: no Online menu: else home too)
            out.push(Effect::Sound(1));
            return self.online_home(out);
        }
        if !k.ok {
            return;
        }
        let next = self.net.daily.next_tier();
        // F87: opened with Online on: Play opens the lobby teaming up on the Daily challenge (its roster the select)
        let play = next.is_some() && (self.sel == PLAY_ROW || next == Some(self.sel)) && self.net.daily.fetch.is_none();
        if play && self.club_lobby_at_select(crate::net::daily::TEAM_DAILY, out) {
            return;
        }
        match self.sel {
            BOARD_ROW => {
                self.net.daily.name_later = false;
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            PLAY_ROW if next.is_none() => {
                self.net.daily.name_later = false;
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            // F59: the tier's players still downloading
            _ if self.net.daily.fetch.is_some() => out.push(Effect::Sound(1)),
            PLAY_ROW => self.daily_pick(out),
            t if Some(t) == next => self.daily_pick(out),
            _ => out.push(Effect::Sound(1)),
        }
    }

    /// At the launch: a Daily challenge match's rules in the flags (its computer player's override), no earlier result
    /// waiting.
    pub(in super::super) fn daily_flags(&self, a: Vec<String>) -> Vec<String> {
        // B894: an offline Daily tier ends on Next Match (a win, tiers left) and Return to the Menu
        crate::play::match_stats::next::set_daily(self.daily_end_menu());
        match (&self.net.daily.setup, self.net.daily.playing) {
            (Some(s), true) => {
                save_game::clear_result();
                super::super::challenge_match::challenge_rules(a, s)
            }
            _ => a,
        }
    }

    /// F58: the button legend under the page.
    pub(in super::super) fn daily_legend(&self) -> Vec<(super::super::legend::Act, &'static str)> {
        use super::super::legend::Act as L;
        let d = &self.net.daily;
        if d.naming.is_some() {
            return self.daily_name_legend();
        }
        if d.celebrate {
            return vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Back, "Menu")];
        }
        let ok = match self.sel {
            BOARD_ROW => Some("Refresh"),
            PLAY_ROW if d.next_tier().is_none() => Some("Refresh"),
            PLAY_ROW => Some("Play"),
            t if Some(t) == d.next_tier() => Some("Play"),
            _ => None,
        };
        let mut v = vec![(L::UpDown, "Move")];
        v.extend(ok.map(|w| (L::Ok, w)));
        if !d.team {
            v.push((L::Page, "Singles / Doubles"));
            v.push((L::Card, "Stock / Modded"));
            v.push((L::Name, "Change name"));
        }
        v.push((L::Back, if d.team { "Lobby" } else { "Back" }));
        v
    }
}
