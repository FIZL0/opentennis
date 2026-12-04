//! F73: an online lobby's Tournament menu: Singles or Doubles, asked before the lobby goes to Tournament (the host's
//! mode pill on from Doubles, or the Team up menu's Tournament row), and again from the Team up menu's Tournament row
//! while it's in Tournament. The choice is the cup's format: a doubles cup's teams are a machine's people (a typed name
//! on the host's joins the host's own), a friend alone on their machine with a computer partner.

use super::super::pointer::Act;
use super::super::{Draw, Effect, Menu, Press, step_rows};
use super::Fx;
use super::team::TOUR_ROW;
use crate::net::Cmd;

/// The menu's rows.
const ROWS: [&str; 3] = ["Singles", "Doubles", "Back"];
const BACK_ROW: usize = 2;

impl Menu {
    /// The Tournament menu over the lobby, on the cup's format when the lobby is in Tournament already (Singles
    /// otherwise). `from_menu`: in the Team up menu's place, its Back going back there.
    pub(super) fn cup_format_open(&mut self, from_menu: bool, out: &mut Vec<Effect>) {
        if from_menu {
            out.push(Effect::Sound(2));
        } else {
            self.team_ask(out);
        }
        let tour = self.net.room.as_ref().is_some_and(|r| r.tour);
        self.net.team.format = Some(from_menu);
        self.net.ask_row = if tour { self.net.team.cup_doubles as usize } else { 0 };
    }

    /// A press on the Tournament menu: ↑↓ a row, ✕ chooses, ○ (or Back) goes back to the Team up menu it was opened
    /// from, or closes it with the lobby as it was.
    pub(super) fn cup_format_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        step_rows(k, ROWS.len(), &mut self.net.ask_row, out);
        if !k.ok && !k.back {
            return;
        }
        let from_menu = self.net.team.format.take().unwrap_or(false);
        let row = self.net.ask_row.min(BACK_ROW);
        if k.back || row == BACK_ROW {
            if from_menu {
                // the Team up menu again, on its Tournament row
                self.net.ask_row = TOUR_ROW;
            } else {
                self.team_menu_closed();
            }
            return out.push(Effect::Sound(1));
        }
        self.team_menu_closed();
        let doubles = row == 1;
        let tour = self.net.room.as_ref().is_some_and(|r| r.tour);
        let word = |d: bool| if d { "doubles" } else { "singles" };
        if tour && self.tour.cup.is_some() && doubles != self.net.team.cup_doubles {
            // a cup under way keeps the format it was drawn with
            self.net.status = format!("The cup under way stays {}.", word(!doubles));
            return out.push(Effect::Sound(1));
        }
        // the host's Who's playing? already up: its lines paired (or split) for the format, or the format kept when
        // its people don't fit (more than a singles cup holds)
        if self.tour.online && self.tour.cup.is_none() && self.tour.entry.rules.doubles != doubles && !self.tour.entry.toggle_doubles() {
            self.net.status = format!("Too many people for {}: the cup stays {}.", word(doubles), word(!doubles));
            return out.push(Effect::Sound(1));
        }
        self.net.team.cup_doubles = doubles;
        if tour {
            return out.push(Effect::Sound(2));
        }
        // into Tournament (out of team-up, the lobby's pages closing as on any mode change)
        self.team_pages_off();
        self.net.team.on = false;
        out.extend([Effect::Sound(2), Effect::Online(Fx::Net(Cmd::Tour(true)))]);
    }

    /// The Team up (or Tournament) menu closed: back on the screen and row it was opened from.
    fn team_menu_closed(&mut self) {
        self.net.team.ask = false;
        if let Some((screen, sel)) = self.net.team.from.take() {
            (self.screen, self.sel) = (screen, sel);
        }
    }
}

/// The Tournament menu drawn over the lobby.
pub(super) fn draw(d: &mut Draw, m: &Menu) {
    let back = Act::Press(Press { back: true, ..Default::default() });
    super::rows_popup(d, "Tournament", &ROWS, "The matches the cup plays. Everyone stays in the lobby.", m.net.ask_row, Some(back));
}
