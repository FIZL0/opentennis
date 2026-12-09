//! F33: 1P removes another player from the local character select / Ready to play?, as the online host does from
//! the lobby. On the card 1P is on (a Ready to play? plate, or the select's card 1P went up onto, F31b) □ (Tab on the
//! keyboard; a tap on the card's Remove pill) takes that player off: a person's controller leaves the slot, free to
//! join again with ✕ / Start; a computer player's pick is undone. Either way the slot is open again (on the local
//! roster an open slot is the computer's, for 1P to pick or a new controller to take). 1P never removes itself.
//! The card's hint (the band's button pill) and its tap are the online host's (`roster/card.rs`, `roster/band.rs`).

use super::legend;
use super::{CONFIRM_ROWS, Dev, Draw, Effect, Menu, Press, Screen};

impl Menu {
    /// The local card 1P is on, none carried: the focused Ready to play? plate, or the select's card 1P went up onto.
    pub(super) fn hovered_card(&self) -> Option<usize> {
        if !self.carries_cards() || self.carry.is_some() {
            return None;
        }
        let at = match self.screen {
            Screen::Confirm if self.picking.is_none() => self.sel.checked_sub(CONFIRM_ROWS),
            Screen::Chars => self.card_hover,
            _ => None,
        };
        at.filter(|&p| p < self.players())
    }

    /// Whether 1P may remove slot `p`'s player: a local free match, not 1P's own slot, a person (their controller)
    /// or a computer player that has picked.
    pub(super) fn card_removable(&self, p: usize) -> bool {
        if !self.carries_cards() || p >= self.players() || p == self.first_seat() || self.lead().is_none() {
            return false;
        }
        match self.seats[p] {
            Some(d @ (Dev::Keys | Dev::Pad(_))) => self.lead() != Some(d),
            None => self.players[p].ready,
            Some(Dev::Open) => false,
        }
    }

    /// The card `dev`'s □ removes: the one 1P is on, if 1P may remove it.
    pub(super) fn remove_target(&self, dev: Dev) -> Option<usize> {
        self.hovered_card().filter(|&p| self.lead() == Some(dev) && self.card_removable(p))
    }

    /// Removes slot `p`'s player (`true`: removed): a person's controller off the slot (`drop_seat`: its name freed
    /// too), a computer player's pick undone. On Ready to play? somebody now has to pick: back to the select, unless
    /// the slot is just open again and fills at Start (B828a).
    pub(super) fn remove_card(&mut self, p: usize, out: &mut Vec<Effect>) -> bool {
        if !self.card_removable(p) {
            return false;
        }
        if self.seats[p].is_some() {
            if !self.drop_seat(p) {
                return false;
            }
        } else {
            self.unready(p);
            // B828a: the slot open again ("Add CPU"), filled at Start
            self.bots[p] = false;
        }
        if self.screen == Screen::Confirm && !(0..self.players()).all(|q| self.players[q].ready) && !self.coms_fill_at_start() {
            self.sel = 0;
            self.screen = Screen::Chars;
        }
        out.push(Effect::Sound(super::LEAVE_SOUND));
        true
    }

    /// 1P's □ on the card it's on, or (B881) while it picks for the computer player it just added (`true`: taken).
    pub(super) fn remove_step(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        if !k.page {
            return false;
        }
        if let Some(p) = self.added_com_target(dev) {
            self.drop_added_com(p, out);
            return true;
        }
        match self.remove_target(dev) {
            Some(p) => self.remove_card(p, out),
            None => false,
        }
    }

    /// B881: the computer player `dev` added on the select and still picks for, which its □ takes off again (Remove
    /// is □ on every screen; ○ still backs out of the add too).
    pub(super) fn added_com_target(&self, dev: Dev) -> Option<usize> {
        if self.screen != Screen::Chars || self.card_hover.is_some() || self.carry.is_some() {
            return None;
        }
        self.driven(dev).filter(|&p| self.adds_for(p, dev))
    }

    /// A tap on slot `p`'s Remove pill (`dev`: the pointer's): the keyboard's mouse or 1P's own device, not another
    /// player's seat.
    pub(super) fn remove_tap(&mut self, dev: Dev, p: usize, out: &mut Vec<Effect>) -> bool {
        let seat = self.seats[..self.players()].iter().position(|s| *s == Some(dev));
        if seat.is_some_and(|q| q != self.first_seat()) || self.hovered_card() != Some(p) {
            return false;
        }
        self.remove_card(p, out)
    }
}

/// The remove hint on seat `p`'s band (the words and the button in the driver's art), shared by the online host's
/// lobby (□: a computer's Remove, a guest's Kick, on the focused card; B880: □ is Remove on every screen) and the local
/// select (□ Remove, F33).
pub(super) fn hint(m: &Menu, p: usize, com: bool) -> Option<(&'static str, Option<(legend::Style, u8)>)> {
    let style = m.lead().map(|d| legend::dev_style(if let Dev::Pad(e) = d { Some(e) } else { None }));
    if m.screen == Screen::Lobby && m.net.hosting && m.lobby_focus() == Some(p) {
        // B921: any device works the lobby: the art of the one that last pressed
        let style = style.map(|_| legend::last_style());
        return Some((if com { "Remove" } else { "Kick" }, style.map(|s| (s, super::roster::MODE_GLYPH))));
    }
    (m.hovered_card() == Some(p) && m.card_removable(p)).then(|| ("Remove", style.map(|s| (s, super::roster::MODE_GLYPH))))
}

/// The bands' Remove / Kick pills over everything drawn since (the plates' own taps, the lobby's), so a tap on one
/// removes rather than focusing the card.
pub(super) fn raise_taps(d: &mut Draw) {
    let (pills, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut d.hits).into_iter().partition(|h| matches!(h.act, super::pointer::Act::Drop(_)));
    d.hits = rest;
    d.hits.extend(pills);
}

/// `HST_MENU=confirm-remove` (for `--shot`s): the local doubles Ready to play? screen, everyone ready, 1P (the
/// keyboard) on 3P's computer player's plate, its □ Remove showing; `select-remove`: the select, 1P still picking, up
/// on 2P's ready computer player's card.
pub(super) fn demo(m: &mut Menu) {
    let select = match std::env::var("HST_MENU").as_deref() {
        Ok("confirm-remove") => false,
        Ok("select-remove") => true,
        _ => return,
    };
    m.screen = if select { Screen::Chars } else { Screen::Confirm };
    m.doubles = true;
    m.seats = [Some(Dev::Keys), None, None, None];
    m.bots = [false, true, true, true];
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.random, pl.ready) = (p * 3 + 1, false, !select || p == 1);
    }
    if select {
        m.card_hover = Some(1);
    } else {
        m.sel = CONFIRM_ROWS + 2;
    }
}
