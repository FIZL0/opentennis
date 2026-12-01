//! F24: the Special Class's cards (R19 spec). The class's 28 matches are 14 cards, one per opponent character, each
//! holding a Singles match and a Doubles match with progress of their own. Here: the grouping read from the match
//! table ([`cards`]) and each match's best Match Rating, kept in the progress ([`Progress::note_rating`]). The card
//! list and the Singles / Doubles choice page that show them are drawn by `challenge_screen`.

use hst_data::challenge::Match;

use crate::play::challenge::Progress;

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
#[allow(dead_code)] // F24a: the card list and choice page read it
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
    #[allow(dead_code)] // F24a: the cards show it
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
}
