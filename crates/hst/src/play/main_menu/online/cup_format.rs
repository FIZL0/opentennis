//! F73: an online lobby's Tournament menu: Singles or Doubles, asked before the lobby goes to Tournament (the host's
//! mode pill on from Doubles, or the Team up menu's Tournament row), and again from the Team up menu's Tournament row
//! while it's in Tournament; F76: and over the host's Who's playing? when the cup lobby was opened from the Clubhouse's
//! Tournament tile or the list menu's Host Tournament. The choice is the cup's format: a doubles cup's teams are a
//! machine's people (a typed name on the host's joins the host's own), a friend alone on their machine with a computer
//! partner.

use super::super::pointer::Act;
use super::super::{Anchor, Draw, Effect, Menu, Press, Screen, Tex, step_rows};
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

    /// F76: a cup lobby opened from the Clubhouse's Tournament tile or the list menu's Host Tournament (`club_online`):
    /// the Tournament menu over the host's Who's playing?, on the page's format, before the cup's format is set.
    pub(super) fn cup_format_page_open(&mut self) {
        self.net.team.format_page = Some(self.tour.entry.rules.doubles as usize);
        // B930: the one popup up: no Team up (or lobby Tournament) menu left open under it
        (self.net.team.ask, self.net.team.format, self.net.team.from) = (false, None, None);
    }

    /// B930: whether the Tournament menu over the host's Who's playing? is up (`cup_format_page_open`).
    pub(super) fn cup_format_page_up(&self) -> bool {
        self.net.team.format_page.is_some() && self.screen == Screen::Tournament && self.net.hosting && self.cup_page()
    }

    /// F76: a press on the Tournament menu over the host's Who's playing?: ↑↓ a row, ✕ a format (the page's lines
    /// paired or split for it) or Back, ○ Back. Back leaves the lobby as Back on the page does (asked first with others
    /// in it, the menu up again if they stay).
    pub(super) fn cup_format_page_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let Some(mut row) = self.net.team.format_page else { return };
        step_rows(k, ROWS.len(), &mut row, out);
        self.net.team.format_page = Some(row);
        if !k.ok && !k.back {
            return;
        }
        let row = row.min(BACK_ROW);
        if k.back || row == BACK_ROW {
            return self.cup_leave(out);
        }
        let doubles = row == 1;
        if self.tour.entry.rules.doubles != doubles && !self.tour.entry.toggle_doubles() {
            // more people on the page than a singles cup holds: the menu stays up, the reason on the status line
            self.net.status = "Too many people for singles: the cup stays doubles.".into();
            return out.push(Effect::Sound(1));
        }
        self.net.team.cup_doubles = doubles;
        self.net.team.format_page = None;
        out.push(Effect::Sound(2));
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

/// F76: the Tournament menu over the host's Who's playing? (`cup_format_page_open`), any other screen nothing.
pub(super) fn draw_page(d: &mut Draw, m: &Menu) {
    let Some(row) = m.net.team.format_page.filter(|_| m.screen == Screen::Tournament && m.net.hosting && m.cup_page()) else { return };
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = Anchor::Centre;
    let back = Act::Press(Press { back: true, ..Default::default() });
    super::rows_popup(d, "Tournament", &ROWS, "The matches the cup plays. Everyone stays in the lobby.", row, Some(back));
}
