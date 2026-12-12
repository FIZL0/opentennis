//! B799: the COM cursor: a human picking for a computer player on the local select roams that computer's grid
//! freely; the computer's card (its `Player`) changes only when ✕ (a click or tap) lands on a face for it.
//!
//! The card stays in `Menu::players`; the cursor is kept here while it is off the card's tile, and swapped into the
//! card's place only for the length of one press, so the select's grid code moves it as it moves any player's.
use super::*;

/// The COM cursors of the local select, one per seat.
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct ComCursor {
    /// Seat `q`'s cursor while it is off its card's tile (`None`: on it).
    at: [Option<Player>; 4],
    /// The seat whose cursor sits in `Menu::players` for a press now.
    live: Option<usize>,
    /// B828a: the device that added seat `q`'s computer player and picks for it (`com_join.rs`).
    pub(super) by: [Option<Dev>; 4],
}

impl Menu {
    /// Seat `p` is a computer player a human here picks for on the local select, not ready yet: its cursor isn't its
    /// card.
    fn com_picking(&self, p: usize) -> bool {
        p < self.players() && self.local_roster() && self.contest.is_none() && self.bot(p) && !self.players[p].ready
    }

    /// Runs `f` (a press from `dev`) with the cursor of the computer player `dev` picks for in its card's place:
    /// after it the card is the cursor's pick if the press readied it, else the card as it was (its costume, hand and
    /// Random costume taken from the cursor while that is on the card's own tile and stayed there, as L1 / R1 /
    /// Select there show on the card). □ (`page`) rearranges seats and goes on without a swap.
    pub(super) fn with_com_cursor<R>(&mut self, dev: Dev, page: bool, f: impl FnOnce(&mut Self) -> R) -> R {
        let Some(p) = self.driven(dev).filter(|&p| self.com_cursor.live.is_none() && !page && self.com_picking(p)) else {
            return f(self);
        };
        let card = self.players[p];
        let on_card = self.com_cursor.at[p].is_none();
        self.players[p] = self.com_cursor.at[p].unwrap_or(card);
        self.com_cursor.live = Some(p);
        let r = f(self);
        self.com_cursor.live = None;
        let cursor = self.players[p];
        if !self.bot(p) || cursor.ready {
            // readied: the cursor's pick is the card now
            self.com_cursor.at[p] = None;
        } else {
            self.players[p] = card;
            // B1151: a face tapped for it on touch stays shown on its card (its Confirm button), wherever the cursor is
            self.players[p].shown |= cursor.shown;
            let same = self.cell_of(&cursor) == self.cell(p);
            // the section it's in is only where it's drawn: the card's goes with the cursor back on its face
            if same {
                self.players[p].tab = cursor.tab;
            }
            if same && on_card {
                let me = &mut self.players[p];
                (me.costume, me.swap, me.random_rank) = (cursor.costume, cursor.swap, cursor.random_rank);
            }
            self.com_cursor.at[p] = (!same).then_some(cursor);
        }
        self.drop_com_cursors();
        r
    }

    /// F31b: seats `p` and `q` trade players on the select: the cursors picking for them go with them.
    pub(super) fn swap_com_cursors(&mut self, p: usize, q: usize) {
        self.com_cursor.at.swap(p, q);
        self.com_cursor.by.swap(p, q);
    }

    /// The cursors of computer players nobody picks for any more (or readied, or taken by a device) go.
    fn drop_com_cursors(&mut self) {
        let held = self.held_coms();
        for q in 0..4 {
            if !held.contains(&q) || !self.com_picking(q) {
                self.com_cursor.at[q] = None;
            }
        }
    }

    /// The roster cell `pl` is on (as [`Menu::cell`] for a player).
    fn cell_of(&self, pl: &Player) -> Option<Who> {
        (!pl.random).then(|| if pl.modded { Who::Mod(pl.pick) } else { Who::Disc(pl.char()) })
    }

    /// The select as seat `p`'s card would be with its COM cursor (while that is off the card's face) in its place:
    /// for what says the cursor's pick (its costume and hand pills).
    pub(super) fn cursor_view(&self, p: usize) -> Option<Menu> {
        let pl = self.com_cursor.at[p]?;
        let mut m = self.clone();
        m.players[p] = pl;
        Some(m)
    }

    /// The cell player `p`'s grid cursor is on: a computer player's COM cursor, else its pick's.
    pub(super) fn grid_cell(&self, p: usize) -> Option<Who> {
        match self.com_cursor.at[p] {
            Some(pl) => self.cell_of(&pl),
            None => self.cell(p),
        }
    }

    /// Player `p`'s grid cursor's place in the grid (as [`Menu::place`]): a computer player's COM cursor, else its pick's.
    pub(super) fn grid_place(&self, p: usize, secs: &[tabs::Section]) -> Option<usize> {
        let Some(pl) = self.com_cursor.at[p] else { return self.place(p, secs) };
        let c = self.cell_of(&pl);
        let s = secs.iter().position(|s| s.id == pl.tab && s.cells.contains(&c)).or_else(|| secs.iter().position(|s| s.cells.contains(&c)))?;
        secs[s].cells.iter().position(|&x| x == c).map(|i| tabs::flat(secs, s, i))
    }

    /// B368: player `p`'s column scrolled to its grid cursor (a computer player's COM cursor too).
    pub(super) fn follow_grid(&mut self, p: usize) {
        self.with_cursor_of(p, |m| m.follow(p));
    }

    /// Runs `f` with seat `p`'s COM cursor (if any) in its card's place, the card back after.
    fn with_cursor_of(&mut self, p: usize, f: impl FnOnce(&mut Self)) {
        match self.com_cursor.at[p] {
            Some(pl) if self.com_cursor.live.is_none() => {
                let card = std::mem::replace(&mut self.players[p], pl);
                f(self);
                self.players[p] = card;
            }
            _ => f(self),
        }
    }
}
