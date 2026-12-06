//! The main menu's flow: its rows, where Back lands, and what a match's result screen chose once the menu is back.

use super::{Effect, Screen, home::Row, mods_screen, Menu};

/// M196: the host chose Rematch on an online match's result screen and waits in the lobby for every seat to be ready.
static HOST_REMATCH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Menu {
    /// The main screen's rows, top to bottom (`sel` indexes them). A web page can't close itself (an `AppExit` there
    /// only freezes it), so the browser build's Quit is Back to launcher (the site page); the phone apps (M106) have
    /// none, the phone closes them.
    pub(super) fn main_rows(&self) -> Vec<Row> {
        // F53: the Clubhouse's own rows (the switch, the mode tiles, the pills)
        if super::clubhouse::on() {
            return super::clubhouse::rows(self);
        }
        let mut v = Vec::new();
        if self.continue_len() > 0 {
            v.push(Row::Continue);
        }
        v.extend([Row::Local, Row::Challenge, Row::Gauntlet, Row::Online, Row::Mods, Row::Settings, Row::Extras]);
        if mods_screen::updating(self).0 > 0 {
            v.push(Row::ModUpdates);
        }
        if crate::update::latest().is_some() {
            v.push(Row::Update);
        }
        if cfg!(not(any(target_os = "ios", target_os = "android"))) {
            v.push(Row::Quit);
        }
        v
    }

    /// Where `r` is on the main screen (Back from its pages lands there).
    pub(super) fn main_at(&self, r: Row) -> usize {
        self.main_rows().iter().position(|x| *x == r).unwrap_or(0)
    }

    /// Back from a match: the main screen on Local, not the Continue card above it (B440, user 2026-10-15).
    pub(super) fn after_match(&mut self) {
        self.saved_stale();
        (self.screen, self.sel) = (Screen::Main, self.main_at(Row::Local));
    }

    /// B946: whether the match being played is a cup's (its result screen's pills `next::cup_pills`): a Tournament's
    /// match launched and not back yet, offline or in an online lobby's cup.
    pub(super) fn cup_end_menu(&self) -> bool {
        self.tour.playing.is_some()
    }

    /// M196: what the match's result screen chose (`match_stats::next`), done once the menu is back: Rematch launches
    /// the same setup again (the court and umpire it drew too; online, `online_rematch`), New Match opens the select
    /// with everyone's picks kept, to be readied again; Return to the Menu / Back to Lobby are where it came back.
    /// Called every frame: the host's online Rematch waits there for the lobby to be ready.
    pub(super) fn after_result(&mut self, out: &mut Vec<Effect>) {
        use crate::play::match_stats::next::{self, Next};
        use std::sync::atomic::Ordering::Relaxed;
        // B946: a cup's match on (local or online): its result screen offers Next Match only, never Rematch (set here
        // every frame, the match's too: the menu's step runs during it)
        next::set_cup(self.cup_end_menu());
        // M195: the saved matches, read once the menu is up
        self.saved_refresh();
        // F8: back from a cup's match: its Standings, whatever the result screen chose
        if self.tour_frame(out) {
            return;
        }
        // F7: back from a Gauntlet match: its Ladder or the Run over page
        if self.gauntlet_frame(out) {
            return;
        }
        // F13: back from a Challenge match: its result page (or the list, left unfinished)
        if self.challenge_frame(out) {
            return;
        }
        // F41: back from a Daily challenge match: its page, the run moved on or over
        if self.daily_frame(out) {
            return;
        }
        match next::take() {
            Some(Next::Rematch) if self.online() => HOST_REMATCH.store(self.online_rematch(out), Relaxed),
            Some(Next::Rematch) => {
                self.screen = Screen::Playing;
                out.push(Effect::Launch);
            }
            Some(Next::NewMatch) if !self.online() => {
                for p in 0..4 {
                    if !self.bot(p) {
                        self.unready(p);
                    }
                }
                (self.screen, self.sel) = (Screen::Chars, 0);
            }
            _ => {}
        }
        if HOST_REMATCH.load(Relaxed) {
            HOST_REMATCH.store(self.host_rematch(out), Relaxed);
        }
    }
}

#[cfg(test)]
mod cup_tests;
