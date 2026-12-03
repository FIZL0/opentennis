//! B828a: computer players join the local select only when 1P asks. A human's ready pick never sends their cursor on
//! to a computer's slot: it stays on their own grid. A slot nobody holds is an open card, "✕ Add CPU"; 1P goes up
//! onto the player cards (↑ above the grid, F31b) and ✕ on an open card adds a computer player there, whose pick
//! (the COM cursor, `com_cursor.rs`) opens for 1P at once: ✕ on a face picks it, ○ takes the computer off again (the
//! slot open as before). Slots still open at Start fill with their automatic computer pick (B216 / B258).
use super::{CONFIRM_ROWS, Dev, Effect, Menu, Player, Press, Screen};

impl Menu {
    /// Whether computers join by hand here: the local select (or its Ready to play? strip) of a free match, someone
    /// seated. A cup's or a Challenge's computer players are set, and pick as before.
    pub(super) fn adds_coms(&self) -> bool {
        self.local_roster() && self.contest.is_none() && self.tour.pick.is_none() && self.humans() > 0
    }

    /// Whether slot `p` shows the open "✕ Add CPU" card on the select (or its Ready to play? strip): nobody on it, no
    /// computer added.
    pub(super) fn add_com_slot(&self, p: usize) -> bool {
        self.adds_coms() && p < self.players() && self.open(p) && !self.players[p].ready
    }

    /// Whether slot `p` is a computer player 1P added here.
    pub(super) fn com_added(&self, p: usize) -> bool {
        self.adds_coms() && p < self.players() && self.bots[p] && self.seats[p].is_none()
    }

    /// The computer player `dev` added and still picks for (not ready yet); 1P, once its own pick is in, also picks
    /// for a computer added before the select (the controllers screen's, B216) that nobody picks for.
    pub(super) fn com_picked_by(&self, dev: Dev) -> Option<usize> {
        let n = self.players();
        let waiting = |q: usize, by: Option<Dev>| self.com_cursor.by[q] == by && self.com_added(q) && !self.players[q].ready;
        let own_in = (0..n).any(|q| self.seats[q] == Some(dev) && self.players[q].ready);
        (0..n).find(|&q| waiting(q, Some(dev))).or_else(|| (0..n).find(|&q| own_in && self.lead() == Some(dev) && waiting(q, None)))
    }

    /// Whether `dev` added computer `p` here and picks for it now (its ○ takes it off again).
    pub(super) fn adds_for(&self, p: usize, dev: Dev) -> bool {
        self.com_cursor.by[p] == Some(dev) && self.com_picked_by(dev) == Some(p)
    }

    /// 1P's ✕ on open slot `p`'s card: a computer player joins there, on its automatic pick (or the last pick readied,
    /// as B269 had it), and its pick opens for `dev`.
    pub(super) fn add_com_at(&mut self, p: usize, dev: Dev, out: &mut Vec<Effect>) {
        self.bots[p] = true;
        self.players[p] = self.auto_com(p);
        self.com_cursor.by[p] = Some(dev);
        self.card_hover = None;
        self.carry_pick(dev, &[]);
        out.push(Effect::Sound(2));
    }

    /// Ready to play?: 1P's ✕ on an open slot's plate adds a computer player there too, its pick open on the select
    /// (`true`: taken).
    pub(super) fn confirm_add_com(&mut self, dev: Dev, k: Press, out: &mut Vec<Effect>) -> bool {
        let at = self.sel.checked_sub(CONFIRM_ROWS).filter(|&q| self.picking.is_none() && self.carry.is_none() && self.add_com_slot(q));
        let Some(q) = at.filter(|_| k.ok && !k.name && self.lead() == Some(dev)) else { return false };
        self.add_com_at(q, dev, out);
        (self.screen, self.sel) = (Screen::Chars, 0);
        if self.foot == Some(dev) {
            self.foot = None;
        }
        true
    }

    /// ○ while picking for added computer `p`: it leaves, the slot open again.
    pub(super) fn drop_added_com(&mut self, p: usize, out: &mut Vec<Effect>) {
        self.bots[p] = false;
        self.com_cursor.by[p] = None;
        self.players[p] = Player::fresh();
        // B857: 1P's cursor stays up on that (open again) card
        self.card_hover = Some(p);
        out.push(Effect::Sound(super::LEAVE_SOUND));
    }

    /// B857: a pick 1P's `dev` just readied for slot `p` (its own or a computer player's) moves its cursor up onto the
    /// next player card, still on the select, for the next one to add, pick or move. Not while another pick waits
    /// for `dev` (a computer player's that opened for it at once).
    pub(super) fn card_after_pick(&mut self, p: usize, dev: Dev) {
        let picks_on = self.driven(dev).is_some_and(|q| !self.players[q].ready);
        if self.select_cards(dev) && self.card_hover.is_none() && !picks_on && p < self.players() {
            self.card_hover = Some((p + 1) % self.players());
        }
    }

    /// A device takes seat `p` (a join): no computer player is added there any more.
    pub(super) fn com_seat_taken(&mut self, p: usize) {
        self.bots[p] = false;
        self.com_cursor.by[p] = None;
    }

    /// Whether Start may go with the computer slots not ready yet: every person's pick is in, and the rest are
    /// computers (open slots or added ones) that [`Menu::fill_coms`] fills.
    pub(super) fn coms_fill_at_start(&self) -> bool {
        self.adds_coms() && (0..self.players()).all(|q| self.players[q].ready || self.seats[q].is_none())
    }

    /// Start: each computer slot not ready plays its pick: an open slot's is its automatic one (in slot order, each
    /// taking the next free character), an added computer's the card it shows (Random drawn).
    pub(super) fn fill_coms(&mut self) {
        for q in 0..self.players() {
            if self.seats[q].is_none() && !self.players[q].ready {
                // an added computer left on Random (or on a pick someone else has) takes its automatic one too
                if self.open(q) || self.blocked(q) || self.players[q].random && !self.roll_random(q) {
                    self.players[q] = self.auto_com(q);
                }
                self.players[q].ready = true;
            }
        }
    }
}

/// `HST_MENU=select-add-cpu` (for `--shot`s): the local doubles character select, 1P (the keyboard) ready and up on
/// 2P's open "✕ Add CPU" card, 3P and 4P open too.
pub(super) fn demo(m: &mut Menu) {
    if std::env::var("HST_MENU").as_deref() != Ok("select-add-cpu") {
        return;
    }
    m.screen = Screen::Chars;
    m.doubles = true;
    m.seats = [Some(Dev::Keys), None, None, None];
    m.bots = [false; 4];
    m.players[0] = Player { cursor: 4, random: false, ready: true, ..Player::fresh() };
    m.card_hover = Some(1);
}
