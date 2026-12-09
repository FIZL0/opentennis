//! C51: the Daily challenge's results: a match's end into the run, the end-of-match menu's pick, the page up again.

use super::*;

impl Menu {
    /// Every frame (`after_result`): back from a Daily challenge match, its result into the run (a win a tier
    /// cleared, a loss or a match left unfinished the run over and onto the board), the page up again. `true`: it was
    /// one.
    pub(in super::super) fn daily_frame(&mut self, out: &mut Vec<Effect>) -> bool {
        self.daily_store_frame(out);
        if !self.net.daily.playing || self.screen == Screen::Playing {
            return false;
        }
        crate::play::match_stats::next::set_daily(None);
        let pick = crate::play::match_stats::next::take();
        let r = save_game::take_result().map(|r| (r.winner == 0, [r.games[0][0].max(0) as u16, r.games[1][0].max(0) as u16], r.rating.map(|x| x[0].max(0) as u16)));
        let team = self.net.daily.team;
        self.daily_record(r);
        out.push(Effect::Sound(2));
        if !team {
            self.daily_after_menu(pick, out);
        }
        true
    }

    /// B894: the launched match's end-of-match menu: `Some(last)` for an offline Daily tier (`last`: the day's last
    /// tier, no Next Match after it), `None` for anything else (a Team up run's tier has the lobby's).
    pub(in super::super) fn daily_end_menu(&self) -> Option<bool> {
        let d = &self.net.daily;
        (d.setup.is_some() && d.playing && !d.team).then(|| d.next_tier().is_none_or(|t| t + 1 >= TIERS))
    }

    /// B894: back from an offline Daily tier with its result in the run, the end-of-match menu's `pick` done: Next
    /// Match (the run going on) opens the next tier's player pick as Play on the page does, Return to the Menu goes
    /// home as ○ on the page does; anything else (none, Next Match with the run over) leaves the page up. F84: every
    /// tier won opens the celebration instead.
    pub(super) fn daily_after_menu(&mut self, pick: Option<crate::play::match_stats::next::Next>, out: &mut Vec<Effect>) {
        use crate::play::match_stats::next::Next;
        // F84: the day's last tier won: the celebration, whatever was picked
        if self.net.daily.shown().is_some_and(|r| r.cleared as usize >= TIERS) {
            return self.daily_celebrate_open(out);
        }
        match pick {
            Some(Next::NextMatch) if self.net.daily.next_tier().is_some() => self.daily_pick(out),
            Some(Next::Menu) => {
                self.net.daily.open = false;
                self.online_home(out);
            }
            _ => {}
        }
    }

    /// The match's result into the run: won, its games (yours first) and your Match Rating; `None`: left unfinished.
    /// F43: a team run's match back on the host's page over the lobby.
    pub(super) fn daily_record(&mut self, r: Option<(bool, [u16; 2], Option<u16>)>) {
        let d = &mut self.net.daily;
        (d.playing, d.setup) = (false, None);
        let kind = d.kind();
        if d.team {
            self.screen = Screen::Lobby;
        } else {
            d.open = true;
            self.screen = Screen::Online;
        }
        let Some(run) = d.run_mut(kind).as_mut() else { return };
        run.playing = false;
        match r {
            Some((won, games, rating)) => {
                run.games = [run.games[0] + games[0], run.games[1] + games[1]];
                run.ratings.extend(rating);
                run.cleared += u8::from(won);
                run.over = !won || run.cleared as usize >= TIERS;
            }
            None => run.over = true,
        }
        let over = run.over;
        save(&d.saved);
        self.sel = d.first_row();
        if over {
            self.daily_refresh();
        }
    }
}
