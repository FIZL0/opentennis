//! F12: Challenge mode's progress and the ladder's rules (R15 spec, sections 3–9). The match table is the disc's
//! (`hst_data::challenge`); what the player has done with it is a [`Progress`]: the rank, each match's state and
//! losses, the items owned and the court/umpire bags, kept in `save_game::challenge` as one JSON text.
//!
//! The rules are plain functions of the table and the progress: which matches can be played ([`Progress::refresh`]),
//! how much easier a lost match gets ([`Progress::help_level`]), what starting a match records ([`Progress::entry`]),
//! and what a win or a loss changes ([`Progress::win`], [`Progress::lose`]). The screens and the match setup that use
//! them come later (F13, F14).
// Nothing calls it yet outside its tests: F13 (match setup) and F14 (screens) will.
#![allow(dead_code)]

use crate::play::save_game;
use bevy::log::warn;
use hst_data::challenge::{CHARACTERS, COURTS, ITEMS, Item, MATCHES, Match, UMPIRES};
use serde::{Deserialize, Serialize};

/// The rank a win can take the player to at most (the ladder ends at 6; the original's cap, never reached).
const TOP_RANK: u8 = 7;
/// The last rank, whose matches only unlock costumes and count no losses.
const LAST_RANK: u8 = 6;
/// Loading hints, each with a seen mark of its own.
pub const HINTS: usize = 38;
/// A match's loss count stops here.
const MAX_LOSSES: u8 = 99;
/// The loss that raises the "don't give up" hint.
const HINT_LOSS: u8 = 3;
/// Costumes as the character select lists them.
const COSTUME_ORDER: [u8; 10] = [9, 4, 5, 6, 7, 8, 0, 1, 2, 3];

/// What a new profile owns.
const START_ITEMS: [Item; 6] = [Item::Character(0), Item::Character(1), Item::Umpire(0), Item::Court(0), Item::Court(3), Item::Court(5)];

/// A match's state on the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Locked,
    /// Playable, not looked at yet.
    New,
    /// Playable, looked at.
    Seen,
    /// Won at least once.
    Cleared,
}

/// The modes that draw random courts and umpires, each from bags of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagMode {
    Free,
    Challenge,
    Training,
}

/// One mode's bags: a "used" mark per court and per umpire.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bags {
    pub courts: [bool; COURTS],
    pub umpires: [bool; UMPIRES],
}

/// Everything Challenge mode keeps between sessions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    pub rank: u8,
    /// One per match.
    pub states: Vec<State>,
    /// Times each match was lost.
    pub losses: Vec<u8>,
    /// Per item of the unlockables list.
    pub owned: Vec<bool>,
    /// Free, Challenge and Training's bags.
    pub bags: [Bags; 3],
    /// A third loss asks the next Challenge loading screen for the "don't give up" hint; showing it clears it.
    pub give_up_hint: bool,
    /// Per loading hint, its seen bits by mode group (kept here; the picker that sets them is the loading screen's).
    #[serde(default = "no_hints")]
    pub hints_seen: Vec<u8>,
    /// The player's tier and the career stats by `2 × character + hand` (an older save's 14 are padded on use; see
    /// `challenge_career`).
    #[serde(default)]
    pub tier: u8,
    #[serde(default = "no_careers")]
    pub careers: Vec<Career>,
}

/// One character's career stats in Challenge mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Career {
    pub played: bool,
    pub best_score: u32,
    /// 0..=5.
    pub grade: u8,
}

fn no_hints() -> Vec<u8> {
    vec![0; HINTS]
}

fn no_careers() -> Vec<Career> {
    vec![Career::default(); 2 * CHARACTERS]
}

/// What starting a match records, for when its result comes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: usize,
    pub rank: u8,
    pub wins_needed: u8,
    /// The reward, dropped when it is owned already.
    pub reward: Option<Item>,
    pub was_cleared: bool,
    /// Cleared matches of its rank when it started.
    pub cleared_count: usize,
}

/// What a win changed, for the result screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The match counted as a first win.
    pub first_win: bool,
    /// The rank went up to this ("class up").
    pub rank_up: Option<u8>,
    /// No rank-up yet: this many more of the rank's matches to win.
    pub wins_to_go: Option<u8>,
    /// Newly owned items.
    pub unlocked: Vec<Item>,
}

impl Default for Progress {
    /// A new profile: rank 0, every match locked, the starting items owned (call [`Progress::refresh`] to open the
    /// first matches, or use [`Progress::new`]).
    fn default() -> Self {
        let mut owned = vec![false; ITEMS];
        for i in START_ITEMS {
            owned[i.number()] = true;
        }
        Progress { rank: 0, states: vec![State::Locked; MATCHES], losses: vec![0; MATCHES], owned, bags: Default::default(), give_up_hint: false, hints_seen: no_hints(), tier: 0, careers: no_careers() }
    }
}

impl BagMode {
    fn slot(self) -> usize {
        self as usize
    }
}

impl Progress {
    /// A new profile with the matches it can play opened.
    pub fn new(table: &[Match]) -> Self {
        let mut p = Progress::default();
        p.refresh(table, false);
        p
    }

    /// Saved progress read back (`None`: damaged, or not this build's shape).
    pub fn from_text(t: &str) -> Option<Self> {
        let p: Progress = serde_json::from_str(t).ok()?;
        let ok = p.states.len() == MATCHES && p.losses.len() == MATCHES && p.owned.len() == ITEMS
            && p.hints_seen.len() == HINTS
            && (p.careers.len() == CHARACTERS || p.careers.len() == 2 * CHARACTERS)
            && p.rank <= TOP_RANK;
        ok.then_some(p)
    }

    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn owns(&self, i: Item) -> bool {
        self.owned[i.number()]
    }

    /// Whether character `ch` can be picked.
    pub fn owns_character(&self, ch: u8) -> bool {
        self.owns(Item::Character(ch))
    }

    /// Whether `costume` (0..10) of character `ch` can be picked: 0–3 with the character, 4, 5–8 and 9 each by an
    /// item of their own.
    pub fn owns_costume(&self, ch: u8, costume: u8) -> bool {
        match costume {
            0..=3 => self.owns(Item::Character(ch)),
            4 => self.owns(Item::Costume4(ch)),
            5..=8 => self.owns(Item::Costumes5To8(ch)),
            9 => self.owns(Item::Costume9(ch)),
            _ => false,
        }
    }

    /// Character `ch`'s costumes that can be picked, in the character select's order.
    pub fn costumes(&self, ch: u8) -> Vec<u8> {
        COSTUME_ORDER.into_iter().filter(|&c| self.owns_costume(ch, c)).collect()
    }

    /// Recomputes which matches can be played; `viewed`: the list is being shown, so playable new matches turn
    /// seen. Returns the matches that were new until this showing (the ones the list can mark as new).
    ///
    /// A match opens once the rank has reached its rank and the matches it waits on are cleared (the last rank's
    /// matches wait only on the first). A match is never locked again.
    pub fn refresh(&mut self, table: &[Match], viewed: bool) -> Vec<usize> {
        for m in table {
            let id = m.id as usize;
            if self.states[id] != State::Locked || m.rank > self.rank {
                continue;
            }
            let waits = if m.wins_needed == 0 { &m.needs[..1] } else { &m.needs[..] };
            if waits.iter().flatten().all(|&n| self.states[n as usize] == State::Cleared) {
                self.states[id] = State::New;
            }
        }
        let mut fresh = Vec::new();
        if viewed {
            for m in table {
                let id = m.id as usize;
                if self.states[id] == State::New && m.rank <= self.rank {
                    self.states[id] = State::Seen;
                    fresh.push(id);
                }
            }
        }
        fresh
    }

    pub fn playable(&self, id: usize) -> bool {
        self.states[id] != State::Locked
    }

    /// Cleared matches of `rank`.
    pub fn cleared_count(&self, table: &[Match], rank: u8) -> usize {
        table.iter().filter(|m| m.rank == rank && self.states[m.id as usize] == State::Cleared).count()
    }

    /// How much easier match `id` is played: its losses up to 2, none once it is cleared. From 1 the grade limit,
    /// handicap, fixed camera and markers-off rules are dropped; at 2 each computer player plays its weak row.
    pub fn help_level(&self, id: usize) -> u8 {
        if self.states[id] == State::Cleared { 0 } else { self.losses[id].min(2) }
    }

    /// What starting match `id` records.
    pub fn entry(&self, table: &[Match], id: usize) -> Entry {
        let m = &table[id];
        Entry {
            id,
            rank: m.rank,
            wins_needed: m.wins_needed,
            reward: m.reward.filter(|&r| !self.owns(r)),
            was_cleared: self.states[id] == State::Cleared,
            cleared_count: self.cleared_count(table, m.rank),
        }
    }

    /// The match `e` was lost: one more loss against it (the last rank's matches don't count them). The third loss
    /// of a match not cleared yet raises the "don't give up" hint. A match left unfinished is no loss: don't call it.
    pub fn lose(&mut self, e: &Entry) {
        if e.rank >= LAST_RANK {
            return;
        }
        let l = &mut self.losses[e.id];
        *l = (*l + 1).min(MAX_LOSSES);
        if *l == HINT_LOSS && self.states[e.id] != State::Cleared {
            self.give_up_hint = true;
        }
    }

    /// The match `e` was won. Only a first win pays: the match is cleared, the rank may go up (when the rank's
    /// cleared count before it, plus this win, reaches the wins needed), and the reward is owned (an umpire also
    /// becomes every mode's next random umpire).
    pub fn win(&mut self, e: &Entry) -> Outcome {
        let mut out = Outcome::default();
        if e.was_cleared || self.states[e.id] == State::Cleared {
            return out;
        }
        self.states[e.id] = State::Cleared;
        out.first_win = true;
        if e.wins_needed > 0 && self.rank <= e.rank {
            let wins = e.cleared_count + 1;
            if wins == e.wins_needed as usize {
                self.rank = (e.rank + 1).min(TOP_RANK);
                out.rank_up = Some(self.rank);
            } else if let Some(n) = (e.wins_needed as usize).checked_sub(wins) {
                out.wins_to_go = Some(n as u8);
            }
        }
        if let Some(r) = e.reward.filter(|&r| !self.owns(r)) {
            self.owned[r.number()] = true;
            out.unlocked.push(r);
            if let Item::Umpire(u) = r {
                self.next_umpire_is(u);
            }
        }
        out
    }

    /// Every mode's bag has every umpire but `u` marked used: the next random umpire is `u`.
    fn next_umpire_is(&mut self, u: u8) {
        for b in &mut self.bags {
            b.umpires = std::array::from_fn(|i| i != u as usize);
        }
    }

    /// A random court for `mode`: `pick(n)` chooses one of the `n` owned courts not used yet (the game's generator,
    /// high bits, modulo `n`); it is marked used. With none left the marks are cleared first.
    pub fn draw_court(&mut self, mode: BagMode, pick: impl FnOnce(usize) -> usize) -> u8 {
        let owned: [bool; COURTS] = std::array::from_fn(|k| self.owns(Item::Court(k as u8)));
        draw(&mut self.bags[mode.slot()].courts, &owned, pick)
    }

    /// A random umpire for `mode`, as [`Progress::draw_court`].
    pub fn draw_umpire(&mut self, mode: BagMode, pick: impl FnOnce(usize) -> usize) -> u8 {
        let owned: [bool; UMPIRES] = std::array::from_fn(|u| self.owns(Item::Umpire(u as u8)));
        draw(&mut self.bags[mode.slot()].umpires, &owned, pick)
    }
}

/// One draw from a bag of `used` marks over the `owned` entries.
fn draw<const N: usize>(used: &mut [bool; N], owned: &[bool; N], pick: impl FnOnce(usize) -> usize) -> u8 {
    let free = |used: &[bool; N]| (0..N).filter(|&i| owned[i] && !used[i]).collect::<Vec<_>>();
    let mut left = free(used);
    if left.is_empty() {
        *used = [false; N];
        left = free(used);
    }
    let i = left[pick(left.len()) % left.len()];
    used[i] = true;
    i as u8
}

/// The saved progress (a new profile when there is none or it can't be read).
pub fn load(table: &[Match]) -> Progress {
    save_game::challenge::read().and_then(|t| Progress::from_text(&t)).unwrap_or_else(|| Progress::new(table))
}

pub fn save(p: &Progress) {
    if let Err(e) = save_game::challenge::write(&p.to_text()) {
        warn!("challenge.json: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hst_data::fixture;

    fn table() -> Option<Vec<Match>> {
        let Ok(mut iso) = fixture::iso() else {
            fixture::skip(format_args!("no ISO, skipped"));
            return None;
        };
        Some(hst_data::challenge::read(&mut iso).unwrap())
    }

    /// Plays match `id` to a win the way the menus will: refresh, entry, win.
    fn win(p: &mut Progress, t: &[Match], id: usize) -> Outcome {
        p.refresh(t, true);
        assert!(p.playable(id), "match {id} not playable at rank {}", p.rank);
        let e = p.entry(t, id);
        p.win(&e)
    }

    #[test]
    fn challenge_new_profile_opens_0_and_1() {
        let Some(t) = table() else { return };
        let mut p = Progress::new(&t);
        let open: Vec<usize> = (0..MATCHES).filter(|&i| p.playable(i)).collect();
        assert_eq!(open, [0, 1]);
        assert_eq!(p.refresh(&t, true), [0, 1]);
        assert_eq!((p.states[0], p.refresh(&t, true)), (State::Seen, vec![]));
        assert_eq!(p.costumes(0), [0, 1, 2, 3]);
        assert!(p.costumes(2).is_empty() && !p.owns_character(2));
    }

    /// Every one of the 66 rows: a match opens exactly when its rank is reached and its waits are cleared, every
    /// first win pays its reward once, the rank goes up on the wins needed, and the whole ladder can be cleared.
    #[test]
    fn challenge_ladder_all_rows() {
        let Some(t) = table() else { return };
        let mut p = Progress::new(&t);
        let mut owned = p.owned.iter().filter(|&&o| o).count();
        let mut done = 0;
        while done < MATCHES {
            p.refresh(&t, true);
            // availability, checked on every row before each win
            for m in &t {
                let i = m.id as usize;
                let cleared = |n: &Option<u8>| n.is_none_or(|n| p.states[n as usize] == State::Cleared);
                let waits = if m.wins_needed == 0 { cleared(&m.needs[0]) } else { m.needs.iter().all(cleared) };
                assert_eq!(p.playable(i), m.rank <= p.rank && waits, "match {i} at rank {}", p.rank);
            }
            let id = (0..MATCHES).find(|&i| p.playable(i) && p.states[i] != State::Cleared).expect("ladder stuck");
            let m = &t[id];
            let before = p.cleared_count(&t, m.rank);
            let rank = p.rank;
            let o = win(&mut p, &t, id);
            assert!(o.first_win);
            assert_eq!(o.unlocked, m.reward.into_iter().collect::<Vec<_>>(), "match {id}");
            owned += o.unlocked.len();
            if m.wins_needed == 0 || rank > m.rank {
                assert_eq!((o.rank_up, o.wins_to_go), (None, None), "match {id}");
            } else if before + 1 == m.wins_needed as usize {
                assert_eq!((o.rank_up, p.rank), (Some(m.rank + 1), m.rank + 1), "match {id}");
            } else {
                assert_eq!(o.wins_to_go, Some(m.wins_needed - before as u8 - 1), "match {id}");
            }
            // a replay pays nothing and changes nothing
            p.refresh(&t, true);
            let again = p.clone();
            assert_eq!(win(&mut p, &t, id), Outcome::default());
            assert_eq!(p, again);
            done += 1;
        }
        assert_eq!((p.rank, owned), (6, ITEMS));
        assert!(p.owned.iter().all(|&o| o));
    }

    /// The rank goes up exactly on each rank's wins needed: 4, 4, 5, 6, 7, 6.
    #[test]
    fn challenge_rank_up_on_wins_needed() {
        let Some(t) = table() else { return };
        let mut p = Progress::new(&t);
        for (rank, need) in [4u8, 4, 5, 6, 7, 6].into_iter().enumerate() {
            for k in 1..=need {
                p.refresh(&t, true);
                let id = (0..MATCHES).find(|&i| t[i].rank == rank as u8 && p.playable(i) && p.states[i] != State::Cleared).unwrap();
                let o = win(&mut p, &t, id);
                if k == need {
                    assert_eq!(o.rank_up, Some(rank as u8 + 1));
                } else {
                    assert_eq!((o.rank_up, o.wins_to_go, p.rank), (None, Some(need - k), rank as u8));
                }
            }
        }
        assert_eq!(p.rank, 6);
        p.refresh(&t, true);
        assert_eq!((0..MATCHES).filter(|&i| t[i].rank == 6 && p.playable(i)).collect::<Vec<_>>(), [38]);
    }

    /// Losses on every row: ranks 0..5 count them (to 99), the last rank doesn't; the help level is the count up to 2
    /// and none once cleared; the third loss of a match not cleared raises the hint once.
    #[test]
    fn challenge_losses_all_rows() {
        let Some(t) = table() else { return };
        for m in &t {
            let id = m.id as usize;
            let mut p = Progress::new(&t);
            let e = p.entry(&t, id);
            let counts = m.rank < 6;
            assert_eq!(counts, m.wins_needed > 0);
            for k in 1..=100u8 {
                p.lose(&e);
                let want = if counts { k.min(99) } else { 0 };
                assert_eq!((p.losses[id], p.help_level(id)), (want, want.min(2)), "match {id} loss {k}");
                assert_eq!(p.give_up_hint, counts && k == 3, "match {id} loss {k}");
                // the loading screen shows it and clears it: later losses don't raise it again
                p.give_up_hint = false;
            }
            p.states[id] = State::Cleared;
            assert_eq!(p.help_level(id), 0);
        }
        // a cleared match's third loss raises nothing
        let mut p = Progress::new(&t);
        let e = p.entry(&t, 0);
        p.states[0] = State::Cleared;
        for _ in 0..3 {
            p.lose(&e);
        }
        assert!(!p.give_up_hint);
    }

    /// A reward already owned when the match starts is dropped; an umpire reward makes the umpire the next drawn in
    /// every mode.
    #[test]
    fn challenge_rewards_all_rows() {
        let Some(t) = table() else { return };
        for m in &t {
            let id = m.id as usize;
            let mut p = Progress::new(&t);
            let r = m.reward.unwrap();
            assert_eq!(p.entry(&t, id).reward, Some(r).filter(|r| !START_ITEMS.contains(r)));
            p.owned[r.number()] = true;
            assert_eq!(p.entry(&t, id).reward, None, "match {id}");
            assert!(p.win(&p.entry(&t, id)).unlocked.is_empty());
        }
        let mut p = Progress::new(&t);
        let id = t.iter().position(|m| m.reward == Some(Item::Umpire(1))).unwrap();
        let o = p.win(&p.entry(&t, id));
        assert_eq!(o.unlocked, [Item::Umpire(1)]);
        for mode in [BagMode::Free, BagMode::Challenge, BagMode::Training] {
            assert_eq!(p.clone().draw_umpire(mode, |_| 0), 1);
        }
    }

    #[test]
    fn challenge_bags_draw_each_owned_once() {
        let mut p = Progress::default();
        // courts 0, 3, 5 owned: three draws take each once, the fourth starts over
        let mut got: Vec<u8> = (0..3).map(|_| p.draw_court(BagMode::Challenge, |n| n - 1)).collect();
        got.sort();
        assert_eq!(got, [0, 3, 5]);
        assert_eq!(p.bags[0], Bags::default());
        assert_eq!(p.draw_court(BagMode::Challenge, |n| { assert_eq!(n, 3); 0 }), 0);
        assert_eq!(p.bags[1].courts.iter().filter(|&&u| u).count(), 1);
        assert_eq!(p.draw_umpire(BagMode::Free, |n| { assert_eq!(n, 1); 0 }), 0);
        assert_eq!(p.draw_umpire(BagMode::Free, |_| 0), 0);
    }

    #[test]
    fn challenge_costumes_by_items() {
        let mut p = Progress::default();
        for i in [Item::Character(5), Item::Costume4(5), Item::Costumes5To8(5), Item::Costume9(5)] {
            p.owned[i.number()] = true;
        }
        assert_eq!(p.costumes(5), [9, 4, 5, 6, 7, 8, 0, 1, 2, 3]);
        p.owned[Item::Costume4(5).number()] = false;
        assert_eq!(p.costumes(5), [9, 5, 6, 7, 8, 0, 1, 2, 3]);
        assert!(!p.owns_costume(5, 10));
    }

    #[test]
    fn challenge_save_text_round_trips() {
        let mut p = Progress { rank: 3, ..Default::default() };
        p.states[7] = State::Cleared;
        p.losses[9] = 2;
        p.bags[2].umpires[0] = true;
        p.give_up_hint = true;
        assert_eq!(Progress::from_text(&p.to_text()), Some(p.clone()));
        assert!(p.to_text().contains("\"cleared\""));
        assert_eq!(Progress::from_text("{}"), None);
        // a save from before the hint and career fields reads back with them empty
        let mut old: serde_json::Value = serde_json::from_str(&p.to_text()).unwrap();
        for k in ["hints_seen", "tier", "careers"] {
            old.as_object_mut().unwrap().remove(k);
        }
        assert_eq!(Progress::from_text(&old.to_string()), Some(p.clone()));
        p.states.pop();
        assert_eq!(Progress::from_text(&p.to_text()), None);
    }
}
