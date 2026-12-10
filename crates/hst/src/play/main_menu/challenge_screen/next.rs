//! B837: what comes after a Challenge match, no Rematch or New Match: after a win Next Match (the next match on the
//! list), after a loss Try Again (the same match), and Return to the Menu (or the result page's Match list). B865:
//! both open the roster for that match on the last picks, as the list's Choose does. The end-of-match menu's pick
//! ([`Next`]) is done once the result is counted.

use super::super::{Effect, Menu, Screen};
use super::{Page, State};
use crate::play::match_stats::next::Next;

impl Menu {
    /// The match Next Match plays once match `id` is won: the list's first open match not cleared yet in the class
    /// shown (a class up shows the new class), else the next open uncleared match after it, else the next open one
    /// after it, else `id` again.
    pub(in crate::play::main_menu) fn challenge_next_id(&self, id: usize) -> usize {
        let c = &self.challenge;
        let open = |i: usize| i != id && c.playable(i);
        let fresh = |i: usize| open(i) && c.prog().is_some_and(|p| p.states.get(i) != Some(&State::Cleared));
        let n = c.table.len().max(1);
        let after = || (1..n).map(move |k| (id + k) % n);
        c.matches(c.class).into_iter().find(|&i| fresh(i)).or_else(|| after().find(|&i| fresh(i))).or_else(|| after().find(|&i| open(i))).unwrap_or(id)
    }

    /// Next Match (a win) or Try Again (a loss) from the result page or the end-of-match menu: the roster opened for
    /// that match on the last picks (B865), the list behind it; one that can't be played leaves the list showing.
    pub(in crate::play::main_menu) fn challenge_go_on(&mut self, out: &mut Vec<Effect>) {
        let Some(done) = self.challenge.done.take() else { return };
        if done.won {
            self.challenge.at = self.challenge_next_id(done.id);
        }
        self.screen = Screen::Challenge;
        self.challenge_back_to_list();
        let c = &mut self.challenge;
        if c.playable(c.at) {
            c.fit_picks(c.at);
            self.contest_challenge(out);
        } else {
            out.push(Effect::Sound(1));
        }
    }

    /// Back from a Challenge match with its result counted (the result page up): the end-of-match menu's `pick` done:
    /// Next Match / Try Again open the roster, Return to the Menu goes home on the Challenge tile; anything else (an online
    /// team's picks, none) leaves the result page.
    pub(in crate::play::main_menu) fn challenge_after_menu(&mut self, pick: Option<Next>, out: &mut Vec<Effect>) {
        if self.challenge.page != Page::Result || self.challenge.done.is_none() {
            return;
        }
        // B849: a team-up's online match: the host's Next Match / Try Again for the team, Back to Lobby
        if self.challenge.team && self.team_after_menu(pick, out) {
            return;
        }
        match pick {
            Some(Next::NextMatch | Next::TryAgain) => self.challenge_go_on(out),
            Some(Next::Menu) => {
                self.challenge.done = None;
                self.challenge.page = Page::List;
                self.challenge_home(out);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::contest::Contest;
    use super::super::super::{Dev, Press, home};
    use super::super::result_rows;
    use super::super::tests::menu;
    use super::*;
    use crate::play::match_stats::next::challenge_pills;

    /// Match `id` started and ended: side `winner` won.
    fn played(m: &mut Menu, id: usize, winner: usize, out: &mut Vec<Effect>) {
        m.challenge.at = id;
        m.challenge_start(out);
        assert!(m.challenge.playing, "{id}");
        m.challenge.playing = false;
        m.challenge_record(Some((winner, vec![if winner == 0 { [4, 1] } else { [1, 4] }])), out);
        assert_eq!(m.challenge.page, Page::Result);
    }

    /// Both menus' buttons: after a win Next Match, after a loss Try Again, then Return to the Menu (end of match) or
    /// the Match list (result page); never Rematch, New Match or Play again.
    #[test]
    fn challenge_buttons_after_a_win_and_a_loss() {
        assert_eq!(challenge_pills(true), [Next::NextMatch, Next::Menu]);
        assert_eq!(challenge_pills(false), [Next::TryAgain, Next::Menu]);
        assert_eq!(result_rows(true), ["Next Match", "Match list"]);
        assert_eq!(result_rows(false), ["Try Again", "Match list"]);
    }

    /// The roster open for match `id` (B865), not launched yet; Ready on it launches that match.
    fn on_roster(m: &mut Menu, id: usize, out: &mut Vec<Effect>) {
        assert_eq!((m.screen, m.contest, m.challenge.playing, m.challenge.at), (Screen::Chars, Some(Contest::Challenge), false, id));
        assert!(!out.contains(&Effect::Launch));
        for _ in 0..4 {
            if m.challenge.playing {
                break;
            }
            out.extend(m.step(Dev::Keys, Press { ok: true, ..Default::default() }));
        }
        assert_eq!((m.screen, m.challenge.playing, m.challenge.at), (Screen::Playing, true, id));
        assert!(out.contains(&Effect::Launch));
    }

    /// The end-of-match menu: Next Match after a win opens the roster for the list's next match (match 1, class 0 not
    /// cleared yet), the win counted; Try Again after a loss the roster for the same match; Return to the Menu goes
    /// home on the Challenge tile, the result kept.
    #[test]
    fn challenge_end_menu_next_try_again_home() {
        let mut out = Vec::new();
        let mut m = menu();
        m.challenge_open(&mut out);
        played(&mut m, 0, 0, &mut out);
        out.clear();
        m.challenge_after_menu(Some(Next::NextMatch), &mut out);
        assert_eq!(m.challenge.prog().unwrap().states[0], State::Cleared);
        on_roster(&mut m, 1, &mut out);

        let mut m = menu();
        m.challenge_open(&mut out);
        played(&mut m, 1, 1, &mut out);
        out.clear();
        m.challenge_after_menu(Some(Next::TryAgain), &mut out);
        assert_eq!(m.challenge.prog().unwrap().losses[1], 1);
        on_roster(&mut m, 1, &mut out);

        // leaving the roster shows the match list
        let mut m = menu();
        m.challenge_open(&mut out);
        played(&mut m, 1, 1, &mut out);
        m.challenge_after_menu(Some(Next::TryAgain), &mut out);
        m.step(Dev::Keys, Press { back: true, ..Default::default() });
        assert_eq!((m.screen, m.challenge.page, m.contest), (Screen::Challenge, Page::List, None));

        for winner in [0, 1] {
            let mut m = menu();
            m.challenge_open(&mut out);
            played(&mut m, 0, winner, &mut out);
            m.challenge_after_menu(Some(Next::Menu), &mut out);
            assert_eq!((m.screen, m.sel, m.challenge.playing), (Screen::Main, m.main_at(home::Row::Challenge), false));
            assert_eq!(m.challenge.prog().unwrap().states[0] == State::Cleared, winner == 0);
        }
    }

    /// The result page: Next Match after the win that raises the class opens the roster for the new class's first
    /// match (3); Try Again after a loss the roster for the same match; Match list the list.
    #[test]
    fn challenge_result_page_next_match_and_try_again() {
        let mut out = Vec::new();
        let mut m = menu();
        m.challenge_open(&mut out);
        played(&mut m, 0, 0, &mut out);
        played(&mut m, 1, 0, &mut out);
        assert_eq!(m.challenge.class, 1);
        m.screen = Screen::Challenge;
        m.challenge_step(Default::default(), &mut out);
        m.sel = 0;
        out.clear();
        m.challenge_step(Press { ok: true, ..Default::default() }, &mut out);
        on_roster(&mut m, 3, &mut out);

        m.challenge.playing = false;
        m.screen = Screen::Challenge;
        m.challenge_record(Some((1, vec![[0, 4]])), &mut out);
        // F142: match 3 has rules: Next time is asked first, on Keep it as set
        assert_eq!(m.sel, 1);
        m.challenge_step(Press { ok: true, ..Default::default() }, &mut out);
        assert_eq!(m.sel, 0);
        out.clear();
        m.challenge_step(Press { ok: true, ..Default::default() }, &mut out);
        on_roster(&mut m, 3, &mut out);

        m.challenge.playing = false;
        m.screen = Screen::Challenge;
        m.challenge_record(Some((1, vec![[0, 4]])), &mut out);
        m.challenge_step(Press { back: true, ..Default::default() }, &mut out);
        assert_eq!((m.challenge.page, m.challenge.playing), (Page::List, false));
    }
}
