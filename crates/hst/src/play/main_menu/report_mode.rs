//! B905: the menu mode a match starts from, as the match debug report names it (`hst_play::debug_report`).

use super::Menu;
use crate::net::{Room, TEAM_CHALLENGE, TEAM_GAUNTLET};

impl Menu {
    /// The menu mode of the local match about to start (asked before the start clears its resume): a saved match
    /// resumed, a Daily tier, a Challenge, a Gauntlet run's match, a Tournament's match, else a plain Match.
    pub(super) fn report_mode(&self, resuming: bool) -> &'static str {
        if resuming {
            "Continue (a saved match resumed)"
        } else if self.net.daily.playing && self.net.daily.setup.is_some() {
            "Daily"
        } else if self.challenge.playing && self.challenge.setup.is_some() {
            "Challenge"
        } else if self.gauntlet.playing {
            "Gauntlet"
        } else if self.tour.playing.is_some() && self.tour.cup.is_some() {
            "Tournament"
        } else {
            "Match"
        }
    }
}

/// The online lobby's match about to start, with what its room plays: a cup's match or a team-up's.
pub(super) fn online(room: &Room) -> &'static str {
    match room.team {
        TEAM_GAUNTLET => "Online lobby (Gauntlet team-up)",
        TEAM_CHALLENGE => "Online lobby (Challenge team-up)",
        _ if room.tour => "Online lobby (Tournament)",
        _ => "Online lobby",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each menu mode is named by the side that's playing; a plain Match when none is.
    #[test]
    fn report_mode_names_each_mode() {
        let mut m = Menu::default();
        assert_eq!(m.report_mode(false), "Match");
        assert_eq!(m.report_mode(true), "Continue (a saved match resumed)");
        m.gauntlet.playing = true;
        assert_eq!(m.report_mode(false), "Gauntlet");
        let mut r = Room { tour: true, ..Room::default() };
        assert_eq!(online(&r), "Online lobby (Tournament)");
        r.team = TEAM_GAUNTLET;
        assert_eq!(online(&r), "Online lobby (Gauntlet team-up)");
        assert_eq!(online(&Room::default()), "Online lobby");
    }
}
