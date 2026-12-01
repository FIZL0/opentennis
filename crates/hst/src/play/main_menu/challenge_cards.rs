//! F24: the Special Class's cards (R19 spec). The class's 28 matches are 14 cards, one per opponent character, each
//! holding a Singles match and a Doubles match with progress of their own. Here: the grouping read from the match
//! table ([`cards`]) and each match's best Match Rating, kept in the progress ([`Progress::note_rating`]).
//! F24b: the Special Class list shows one row per card with its two ratings, and a card opens its choice page: a
//! Challenge at Singles and a Challenge at Doubles button, each with its best Match Rating, the highlighted one's
//! conditions beside them; a locked Doubles match is dim and can't be highlighted. A button goes on to the roster.

use hst_data::challenge::Match;

use super::challenge_screen::{Challenge, DONE_FILL, LOCKED, Page, conditions, pill};
use super::home::{MUTED, PAPER, fit_text, para};
use super::{CHAR_NAMES, Draw, Effect, GOLD, INK, Menu, Press, Tex, WHITE, Who, face_frame};
use crate::play::challenge::{Progress, State};

/// The Special Class: the only class whose matches come as Singles / Doubles pairs.
pub(super) const SPECIAL: u8 = 6;

/// One card: its opponent character and its two matches (by number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Card {
    pub character: usize,
    pub singles: usize,
    pub doubles: usize,
}

/// The Special Class's cards in table order: each singles match paired with the doubles match whose first computer
/// player is the same character. A match without a twin makes no card.
pub(super) fn cards(table: &[Match]) -> Vec<Card> {
    let special = || table.iter().filter(|m| m.rank == SPECIAL);
    let first = |m: &Match| m.opponents.first().map(|o| o.character() as usize);
    special()
        .filter(|m| !m.doubles)
        .filter_map(|s| {
            let ch = first(s)?;
            let d = special().find(|d| d.doubles && first(d) == Some(ch))?;
            Some(Card { character: ch, singles: s.id as usize, doubles: d.id as usize })
        })
        .collect()
}

impl Progress {
    /// Match `id`'s best Match Rating, `None` before one is kept.
    pub fn best_rating(&self, id: usize) -> Option<u8> {
        self.ratings.get(id).copied().filter(|&r| r > 0)
    }

    /// A finished match `id` rated `rating` (0..100): kept if it beats the best.
    pub fn note_rating(&mut self, id: usize, rating: i32) {
        let r = rating.clamp(0, 100) as u8;
        if self.ratings.len() <= id {
            self.ratings.resize(id + 1, 0);
        }
        self.ratings[id] = self.ratings[id].max(r);
    }
}

impl Challenge {
    /// The card holding match `id` and its place in the class (none outside the Special Class's twins).
    pub(super) fn card_of(&self, id: usize) -> Option<(usize, Card)> {
        cards(&self.table).into_iter().enumerate().find(|(_, c)| c.singles == id || c.doubles == id)
    }

    /// The list's rows of class `class`, by match number: one per match, but one per card in the Special Class (its
    /// Singles match standing for it).
    pub(super) fn rows(&self, class: u8) -> Vec<usize> {
        let twins: Vec<usize> = if class == SPECIAL { cards(&self.table).iter().map(|c| c.doubles).collect() } else { vec![] };
        self.table.iter().filter(|m| m.rank == class).map(|m| m.id as usize).filter(|id| !twins.contains(id)).collect()
    }

    /// The list row match `id` is shown on: its card's Singles match, else itself.
    pub(super) fn list_row_of(&self, id: usize) -> usize {
        self.card_of(id).map_or(id, |(_, c)| c.singles)
    }

    /// A card's state on the list: cleared once both its matches are, else its Singles match's.
    pub(super) fn card_state(&self, card: Card) -> State {
        let Some(p) = self.progress.as_ref() else { return State::Locked };
        let st = |id: usize| p.states.get(id).copied().unwrap_or(State::Locked);
        if st(card.singles) == State::Cleared && st(card.doubles) == State::Cleared { State::Cleared } else { st(card.singles) }
    }

    /// Match `id`'s best Match Rating in words: "67 pts", "-- pts" before one is kept.
    fn rating_words(&self, id: usize) -> String {
        match self.progress.as_ref().and_then(|p| p.best_rating(id)) {
            Some(r) => format!("{r} pts"),
            None => "-- pts".into(),
        }
    }

    /// The choice page's buttons that can be highlighted: Singles, and Doubles once it is open.
    fn choice_rows(&self, card: Card) -> usize {
        if self.progress.as_ref().is_some_and(|p| p.playable(card.doubles)) { 2 } else { 1 }
    }
}

impl Menu {
    /// ✕ on the list's highlighted row: a Special Class card opens its choice page on the Singles button (on Doubles
    /// where only it can be played; a locked card refuses). `false`: not a card.
    pub(super) fn challenge_card_open(&mut self, out: &mut Vec<Effect>) -> bool {
        let c = &mut self.challenge;
        let Some((_, card)) = c.card_of(c.at).filter(|_| c.class == SPECIAL) else { return false };
        if c.card_state(card) == State::Locked {
            out.push(Effect::Sound(1));
            return true;
        }
        // a team-up lobby that plays only doubles here starts on the Doubles button
        let doubles_only = !c.playable(card.singles) && c.playable(card.doubles);
        (c.page, c.at, self.sel) = (Page::Choice, if doubles_only { card.doubles } else { card.singles }, usize::from(doubles_only));
        out.push(Effect::Sound(2));
        true
    }

    /// Back from the roster: a card's match returns to the card's choice page, its button highlighted. `false`: not
    /// a card's match.
    pub(super) fn challenge_card_back(&mut self) -> bool {
        let c = &mut self.challenge;
        let Some((_, card)) = c.card_of(c.at).filter(|_| c.class == SPECIAL) else { return false };
        c.page = Page::Choice;
        self.sel = usize::from(c.at == card.doubles);
        true
    }

    /// The choice page: up / down (or left / right) between the buttons, the conditions following the highlight; ✕
    /// goes on to the roster for that format's match (a team-up lobby's host: the team's match); ○ back to the list.
    pub(super) fn challenge_choice_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let c = &mut self.challenge;
        let Some((_, card)) = c.card_of(c.at) else {
            c.page = Page::List;
            self.sel = self.challenge_row();
            return;
        };
        if k.back {
            (c.page, c.at) = (Page::List, card.singles);
            self.sel = self.challenge_row();
            return out.push(Effect::Sound(1));
        }
        let n = c.choice_rows(card);
        self.sel = self.sel.min(n - 1);
        super::step_rows(Press { up: k.up || k.left, down: k.down || k.right, ..Press::default() }, n, &mut self.sel, out);
        let c = &mut self.challenge;
        c.at = if self.sel == 0 { card.singles } else { card.doubles };
        if !k.ok {
            return;
        }
        if c.team {
            self.team_challenge_pick(out);
        } else if c.playable(c.at) {
            c.fit_picks(c.at);
            self.contest_challenge(out);
        } else {
            out.push(Effect::Sound(1));
        }
    }
}

/// The choice page's column height: title, help, the card and the two buttons.
pub(super) const CHOICE_H: f32 = 76.0 + CARD_H + 14.0 + 2.0 * BUTTON_PITCH;
const CARD_H: f32 = 104.0;
const BUTTON_PITCH: f32 = 52.0;

/// A card's row on the list: its Singles and Doubles best ratings, right-aligned in two lines.
pub(super) fn row_ratings(d: &mut Draw, c: &Challenge, card: Card, [x, y, w, h]: [f32; 4], ink: [f32; 3]) {
    let open = c.progress.as_ref().is_some_and(|p| p.playable(card.doubles));
    let lines = [format!("Singles {}", c.rating_words(card.singles)), if open { format!("Doubles {}", c.rating_words(card.doubles)) } else { "Doubles locked".into() }];
    for (k, words) in lines.iter().enumerate() {
        let tw = d.width(words, 10.0).min(84.0);
        fit_text(d, words, x + w - 12.0 - tw, y + 1.0 + (h - 2.0) / 2.0 * k as f32, 10.0, 84.0, ink);
    }
}

/// The choice page: the card (face, name, its place, Victory once both are cleared, both ratings) and the Challenge
/// at Singles / Doubles buttons; beside them (wide) the highlighted format's conditions.
pub(super) fn choice_page(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4], wide: bool, hand_x: f32) {
    let c = &m.challenge;
    let Some((n, card)) = c.card_of(c.at) else { return };
    let count = cards(&c.table).len();
    let name = CHAR_NAMES.get(card.character).copied().unwrap_or("?");
    let lw = if wide { (w * 0.46).min(330.0) } else { w.min(420.0) - 40.0 };
    let lx = if wide { x + 50.0 } else { x + (w - lw) / 2.0 + 20.0 };
    d.outlined(|d| fit_text(d, &format!("Card {} vs {name}", n + 1), lx, y, 22.0, lw, WHITE));
    para(d, "Singles or Doubles: two matches, each with its own reward. The conditions are the highlighted one's.", lx, y + 30.0, lw, 12.0, 2, WHITE);
    // the card
    let cy = y + 76.0;
    let st = c.card_state(card);
    d.box3([lx, cy, lw, CARD_H], 12.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    let size = 64.0f32.min(lw / 4.0);
    face_frame(d, (Tex::Face(Who::Disc(card.character)), [0.0, 0.0, 64.0, 64.0]), lx + 12.0 + size / 2.0, cy + CARD_H / 2.0, size, WHITE);
    let tx = lx + 24.0 + size;
    let tw = lx + lw - 12.0 - tx;
    fit_text(d, name, tx, cy + 10.0, 18.0, tw, INK);
    fit_text(d, &format!("Special Class - card {} of {count}", n + 1), tx, cy + 32.0, 11.0, tw, MUTED);
    if st == State::Cleared {
        let badge = "VICTORY";
        let bw = d.width(badge, 11.0) + 14.0;
        let r = [lx + lw - 10.0 - bw, cy + 10.0, bw, 18.0];
        d.box3(r, 9.0, [Some(INK), Some(WHITE), Some(DONE_FILL)], 128.0);
        d.label(badge, r[0] + bw / 2.0, r[1] + 3.0, 11.0, bw, INK);
    }
    d.text("MATCH RATING", tx, cy + 52.0, 10.0, MUTED);
    let open = c.choice_rows(card) == 2;
    let doubles = if open { c.rating_words(card.doubles) } else { "locked".into() };
    fit_text(d, &format!("Singles  {}", c.rating_words(card.singles)), tx, cy + 66.0, 13.0, tw, INK);
    fit_text(d, &format!("Doubles  {doubles}"), tx, cy + 83.0, 13.0, tw, INK);
    // the buttons
    let by = cy + CARD_H + 14.0;
    pill(d, [lx, by, lw, 40.0], &format!("Challenge at Singles   {}", c.rating_words(card.singles)), m.sel == 0, 0, hand_x);
    let r = [lx, by + BUTTON_PITCH, lw, 40.0];
    if open {
        pill(d, r, &format!("Challenge at Doubles   {}", c.rating_words(card.doubles)), m.sel == 1, 1, hand_x);
    } else {
        // locked: dim, no hit, can't be highlighted
        d.pill_at(r, [INK, [70.0; 3], LOCKED], 128.0);
        d.label("Doubles: clear the Singles match first", r[0] + r[2] / 2.0, r[1] + 12.5, 13.0, r[2] - 14.0, [90.0; 3]);
    }
    if wide {
        let px = lx + lw + 30.0;
        let pw = (x + w - px).min(340.0);
        if pw >= 200.0 {
            conditions(d, m, c.at, [px, y, pw, h - 10.0]);
        }
    }
}

/// `HST_MENU=challenge-special` (the Special Class reached, the first cards played, some ratings kept) and
/// `challenge-choice` (card 2's choice page, Doubles highlighted).
pub(super) fn sample(m: &mut Menu, screen: &str) {
    let t = super::challenge_screen::table();
    let mut p = Progress::new(&t);
    p.rank = SPECIAL;
    // every class's matches cleared, then the first cards: 1 and 2 both, 3's Singles
    for id in t.iter().filter(|r| r.rank < SPECIAL).map(|r| r.id as usize) {
        p.states[id] = State::Cleared;
    }
    p.refresh(&t, false);
    let list = cards(&t);
    let played = [(0, 67, Some(60)), (1, 71, Some(54)), (2, 79, None)];
    for &(k, s, dbl) in &played {
        let Some(card) = list.get(k) else { continue };
        p.states[card.singles] = State::Cleared;
        p.note_rating(card.singles, s);
        if let Some(r) = dbl {
            p.states[card.doubles] = State::Cleared;
            p.note_rating(card.doubles, r);
        }
        p.refresh(&t, false);
    }
    p.tier = 5;
    let c = &mut m.challenge;
    (c.table, c.progress) = (t.clone(), Some(p));
    let mut out = Vec::new();
    m.challenge_open(&mut out);
    let c = &mut m.challenge;
    c.class = SPECIAL;
    if let Some(card) = list.get(1) {
        c.at = card.singles;
        if screen == "challenge-choice" {
            (c.page, c.at) = (Page::Choice, card.doubles);
            m.sel = 1;
            return;
        }
    }
    m.sel = m.challenge_row();
}

#[cfg(test)]
mod tests {
    use super::*;
    use hst_data::challenge::Opponent;

    fn row(id: u8, rank: u8, doubles: bool, ai_row: u8) -> Match {
        let o = Opponent { ai_row, formation: 0, costume: Some(4), handicap: None, weak_row: None };
        let mut opponents = vec![o];
        if doubles {
            opponents.push(Opponent { ai_row: ai_row + 1, ..o });
        }
        Match { id, rank, wins_needed: 0, needs: [None, None], doubles, court: None, sets: 1, games: 6, grade: None, handicap: None, reward: None, fixed_camera: false, markers_off: false, opponents }
    }

    /// Singles and doubles twins of the Special Class pair up by their first opponent; other classes' rows and a
    /// match without a twin make no card.
    #[test]
    fn challenge_cards_group_twins() {
        let t = vec![row(0, 5, false, 2), row(1, 5, true, 2), row(2, 6, false, 3), row(3, 6, true, 3), row(4, 6, false, 7), row(5, 6, true, 4), row(6, 6, false, 4)];
        assert_eq!(cards(&t), [Card { character: 3, singles: 2, doubles: 3 }, Card { character: 4, singles: 6, doubles: 5 }]);
    }

    /// The disc's table: 14 cards, card k on matches 38 + 2k and 39 + 2k, in the original's order.
    #[test]
    fn challenge_cards_from_disc() {
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return hst_data::fixture::skip("no ISO, skipped");
        };
        let t = hst_data::challenge::read(&mut iso).unwrap();
        let c = cards(&t);
        assert_eq!(c.len(), 14);
        for (k, card) in c.iter().enumerate() {
            assert_eq!((card.singles, card.doubles), (38 + 2 * k, 39 + 2 * k), "card {k}");
        }
    }

    /// A rating is kept only when it beats the best; an older save with no ratings reads as none.
    #[test]
    fn challenge_cards_best_rating() {
        let mut p = Progress::default();
        assert_eq!(p.best_rating(40), None);
        p.note_rating(40, 67);
        p.note_rating(40, 51);
        assert_eq!(p.best_rating(40), Some(67));
        p.note_rating(40, 140);
        assert_eq!(p.best_rating(40), Some(100));
        let back: Progress = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back.best_rating(40), Some(100));
    }

    /// F24b: the Special Class list has a row per card; ✕ opens its choice page on Singles, a locked Doubles can't
    /// be highlighted; ✕ on a button is the roster for that match and back from it returns to the page; once the
    /// Singles is cleared the highlight reaches Doubles, the conditions follow it, and ○ returns to the card's row.
    #[test]
    fn challenge_cards_choice_page() {
        use super::super::{Dev, Screen};
        use std::sync::Arc;
        let mut t = vec![row(0, 5, false, 2), row(1, 6, false, 3), row(2, 6, true, 3), row(3, 6, false, 4), row(4, 6, true, 4)];
        t[0].wins_needed = 1;
        (t[2].needs, t[3].needs, t[4].needs) = ([Some(1), None], [Some(1), None], [Some(3), None]);
        let mut p = Progress::new(&t);
        p.rank = SPECIAL;
        p.states[0] = State::Cleared;
        p.refresh(&t, false);
        p.note_rating(1, 67);
        let mut m = Menu::default();
        (m.challenge.table, m.challenge.progress) = (Arc::new(t), Some(p));
        let key = |f: fn(&mut Press)| {
            let mut k = Press::default();
            f(&mut k);
            k
        };
        let mut out = Vec::new();
        m.challenge_open(&mut out);
        assert_eq!((m.challenge.class, m.challenge.rows(SPECIAL), m.challenge.rows(5)), (SPECIAL, vec![1, 3], vec![0]));
        assert_eq!((m.challenge.at, m.sel), (1, 0));
        assert_eq!(m.challenge.rating_words(1), "67 pts");
        assert_eq!(m.challenge.rating_words(2), "-- pts");
        // card 2 is locked: ✕ refuses
        m.step(Dev::Keys, key(|k| k.down = true));
        let out = m.step(Dev::Keys, key(|k| k.ok = true));
        assert_eq!((m.challenge.page, out.contains(&Effect::Sound(1))), (Page::List, true));
        m.step(Dev::Keys, key(|k| k.up = true));
        m.step(Dev::Keys, key(|k| k.ok = true));
        assert_eq!((m.challenge.page, m.challenge.at, m.sel), (Page::Choice, 1, 0));
        m.step(Dev::Keys, key(|k| k.down = true));
        assert_eq!((m.challenge.at, m.sel), (1, 0), "a locked Doubles can't be highlighted");
        m.step(Dev::Keys, key(|k| k.ok = true));
        assert_eq!(m.screen, Screen::Chars);
        (m.screen, m.contest) = (Screen::Challenge, None);
        m.challenge_back_to_list();
        assert_eq!((m.challenge.page, m.sel), (Page::Choice, 0));
        // the Singles cleared: Doubles opens and the conditions follow the highlight
        let p = m.challenge.progress.as_mut().unwrap();
        p.states[1] = State::Cleared;
        p.refresh(&m.challenge.table.clone(), false);
        m.step(Dev::Keys, key(|k| k.right = true));
        assert_eq!((m.challenge.at, m.sel), (2, 1));
        m.step(Dev::Keys, key(|k| k.back = true));
        assert_eq!((m.challenge.page, m.challenge.at, m.sel), (Page::List, 1, 0));
    }
}
