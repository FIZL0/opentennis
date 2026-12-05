//! C51: Team up's Daily challenge, the host's side.

use super::*;

impl Menu {
    /// The host's Start in a Team up lobby on the Daily challenge: the team run's page over the lobby.
    pub(in super::super) fn daily_team_open(&mut self) {
        self.net.daily.saved = load();
        self.daily_today();
        let d = &mut self.net.daily;
        save(&d.saved);
        (d.team, d.duo) = (true, false);
        self.screen = Screen::Lobby;
        self.sel = d.first_row();
        self.daily_refresh();
    }

    /// A press on the team run's page: ↑↓ a row, ✕ on the next tier's card or Play lines it up for the team (the run
    /// over: reads the board again), ✕ on Leaderboard reads it again, ○ closes it for everyone.
    pub(in super::super) fn daily_team_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        super::super::step_rows(k, ROWS, &mut self.sel, out);
        if k.back {
            return self.team_close(out);
        }
        if !k.ok {
            return;
        }
        let next = self.net.daily.next_tier();
        match self.sel {
            BOARD_ROW => {
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            PLAY_ROW if next.is_none() => {
                self.daily_refresh();
                out.push(Effect::Sound(0));
            }
            PLAY_ROW => self.daily_team_play(out),
            t if Some(t) == next => self.daily_team_play(out),
            _ => out.push(Effect::Sound(1)),
        }
    }

    /// The team run's next tier as the lobby's match (its setup kept for the run's wire), lined up.
    pub(super) fn daily_team_play(&mut self, out: &mut Vec<Effect>) {
        self.daily_today();
        let d = &mut self.net.daily;
        let Some(s) = d.next_setup() else { return out.push(Effect::Sound(1)) };
        d.setup = Some(s);
        save(&d.saved);
        self.team_match(out);
    }

    /// The team's two players as the tier went out (name, character; the host's first): the day's team run starts
    /// with them on its first tier.
    pub(in super::super) fn daily_team_lined(&mut self, who: &[(String, usize)]) {
        let [(a, ca), (b, cb)] = who else { return };
        let d = &mut self.net.daily;
        if d.saved.team.is_none() {
            d.saved.team = Some(Run { you: *ca, team: Some(team_name(a, b)), partner: Some(*cb), ..Run::default() });
            save(&d.saved);
        }
    }

    /// At a team run's launch on the host: the match is under way (left unfinished, it ends the run) and its result
    /// comes back to the run.
    pub(in super::super) fn daily_team_kept(&mut self) {
        let d = &mut self.net.daily;
        let Some(run) = d.saved.team.as_mut().filter(|_| d.team && d.setup.is_some()) else { return };
        run.playing = true;
        d.playing = true;
        save(&d.saved);
    }
}
