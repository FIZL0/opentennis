//! F32b: who serves first in a local match. Offbeat Rules' First serve picks a player (1P..4P, only those on court);
//! left on Random, the menu's own dice (`Menu::serve_dice`, thrown as the setup reaches the confirm screen, never the
//! match's generators) draws one of the players on court when both sides have a person on them, else 1P's side serves
//! as in the original. The confirm strip names the server and the match gets it as `--first-server`; a rematch keeps
//! the same server, a saved match its start flags.
use super::*;
use crate::play::first_server::FirstServer;

/// The rule's words by choice (Random, then the players).
pub(super) const CHOICES: [&str; 5] = ["Random", "1P", "2P", "3P", "4P"];

impl Menu {
    /// The First serve choice in force: a player no longer on court (3P or 4P after a switch to singles) is Random.
    pub(super) fn first_serve_choice(&self) -> u8 {
        if self.first_serve as usize > self.players() { 0 } else { self.first_serve }
    }

    /// The menu player (0-3) who serves first, and whether the rule chose them (else Random's draw or the original's 1P).
    pub(super) fn first_server(&self) -> (usize, bool) {
        match self.first_serve_choice() {
            0 => {
                let human: Vec<bool> = (0..self.players()).map(|p| matches!(self.seats[p], Some(Dev::Keys | Dev::Pad(_)))).collect();
                (hst_base::first_serve::random(&human, self.doubles, self.serve_dice).unwrap_or(0), false)
            }
            c => (c as usize - 1, true),
        }
    }

    /// The rule box's press on First serve: the next choice, past the players on court back to Random.
    pub(super) fn cycle_first_serve(&mut self) {
        self.first_serve = (self.first_serve_choice() + 1) % (self.players() as u8 + 1);
    }

    /// A fresh Random draw for the next match (the confirm screen shows it before Start).
    pub(super) fn throw_serve_dice(&mut self) {
        self.serve_dice = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 1u8);
    }

    /// The strip's words for the server: "2P serves".
    pub(super) fn first_server_words(&self) -> String {
        format!("{}P serves", self.first_server().0 + 1)
    }

    /// `--first-server` for the match (none for 1P, the original's start).
    pub(super) fn first_server_flags(&self) -> Vec<String> {
        let (p, _) = self.first_server();
        FirstServer(hst_base::first_serve::slot_of(p, self.doubles)).flag().into_iter().flatten().collect()
    }
}
