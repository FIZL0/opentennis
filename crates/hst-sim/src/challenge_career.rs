//! Challenge progress at the end of a match: the player's tier step and the per-character career stats
//! (played, best score, grade). Pure functions plus the per-match score-sum counter [`ScoreSums`].
//! Behaviour from `research/journal/2026-11-30-r16-challenge-tier-career/SPEC.md`.

#![deny(clippy::float_arithmetic)]

use crate::ps2::F;

/// Highest tier.
pub const TOP_TIER: u8 = 16;
/// Characters in the roster.
pub const CHARACTERS: usize = 14;

/// One career entry, keyed `2 × character + hand`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Entry {
    pub played: bool,
    pub best_score: u8,
    pub grade: u8,
}

/// The 28 career entries.
pub type Entries = [Entry; CHARACTERS * 2];

/// `trunc(x + 0.5)` in PS2 float ops.
fn round(x: F) -> i32 {
    (x + 0.5).to_i32()
}

/// Running per-game score sums of both sides, fed once per finished game (tie-break included).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ScoreSums {
    pub sum: [i32; 2],
    pub games: i32,
}

impl ScoreSums {
    /// A game ended with these point counts (winning point included).
    pub fn game_ended(&mut self, points: [u32; 2]) {
        let m = points[0].max(points[1]).max(1);
        let share = F(100.0) / F(m as f32);
        for (sum, p) in self.sum.iter_mut().zip(points) {
            *sum += round(share * F(p as f32));
        }
        self.games += 1;
    }

    /// Side 0's and side 1's score 0..100 (sum 100), the winner always ahead.
    pub fn scores(&self, winner: usize) -> [u8; 2] {
        let n = F(self.games.max(1) as f32);
        let avg = |s: usize| F(round(F(self.sum[s] as f32) / n) as f32);
        let (a0, a1) = (avg(0), avg(1));
        let total = a0 + a1;
        let mut s0 = if total == 0.0 { 50 } else { round(a0 / total * 100.0) };
        let mut s1 = 100 - s0;
        let (w, l) = if winner == 0 { (&mut s0, &mut s1) } else { (&mut s1, &mut s0) };
        if *w <= 50 {
            *w = 51;
            *l = 49;
        }
        [s0 as u8, s1 as u8]
    }
}

/// Grade 0..5 from the winner's score (51..100).
pub fn grade(winner_score: u8, human_won: bool) -> u8 {
    let band = match winner_score {
        ..=64 => 0,
        65..=79 => 1,
        _ => 2,
    };
    if human_won { 3 + band } else { 2 - band }
}

/// What a finished Challenge match changes besides the stored values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub tier: u8,
    pub tier_up: bool,
    pub new_record: bool,
}

/// Tier step on a win: one step up when the match's roster tier is above the player's.
pub fn tier_step(tier: u8, match_tier: u8, human_won: bool) -> (u8, bool) {
    if human_won && tier < match_tier { (tier + 1, true) } else { (tier, false) }
}

/// The end of a Challenge match. `career` is `Some((scores, character, hand))` for a rank-6 match only
/// (`scores` as from [`ScoreSums::scores`], human = side 0).
pub fn end_of_match(
    tier: u8,
    match_tier: u8,
    human_won: bool,
    career: Option<([u8; 2], usize, usize)>,
    entries: &mut Entries,
) -> Outcome {
    let (mut tier, mut tier_up) = tier_step(tier, match_tier, human_won);
    let mut new_record = false;
    if let Some((scores, character, hand)) = career {
        let winner_score = scores[if human_won { 0 } else { 1 }];
        let e = &mut entries[2 * character + hand];
        new_record = e.played && scores[0] > e.best_score;
        e.played = true;
        e.best_score = e.best_score.max(scores[0]);
        e.grade = e.grade.max(grade(winner_score, human_won));
        if human_won && tier == 15 && (0..CHARACTERS).all(|c| entries[2 * c].best_score >= 80) {
            tier = TOP_TIER;
            tier_up = true;
        }
    }
    Outcome { tier, tier_up, new_record }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_table() {
        for (w, win, g) in [(51, true, 3), (64, true, 3), (65, true, 4), (79, true, 4), (80, true, 5), (100, true, 5),
            (51, false, 2), (64, false, 2), (65, false, 1), (79, false, 1), (80, false, 0), (100, false, 0)] {
            assert_eq!(grade(w, win), g, "{w} {win}");
        }
    }

    #[test]
    fn tier_rises_one_on_win_only() {
        // roster tiers of the spec: Kaito row 3 = 4, Gloria row 40 = 13
        assert_eq!(tier_step(0, 4, true), (1, true));
        assert_eq!(tier_step(3, 4, true), (4, true));
        assert_eq!(tier_step(4, 4, true), (4, false));
        assert_eq!(tier_step(9, 3, true), (9, false));
        assert_eq!(tier_step(0, 15, false), (0, false));
    }

    #[test]
    fn scores_from_games() {
        let mut s = ScoreSums::default();
        s.game_ended([4, 0]);
        s.game_ended([4, 2]);
        // sums: 100+0, 100+50; averages 100 and 25 -> 80/20
        assert_eq!(s.sum, [200, 50]);
        assert_eq!(s.scores(0), [80, 20]);
        // a loser ahead on average is forced under the winner
        assert_eq!(s.scores(1), [49, 51]);
    }

    #[test]
    fn tie_and_low_winner_fixed() {
        let mut s = ScoreSums::default();
        s.game_ended([4, 4]);
        assert_eq!(s.scores(1), [49, 51]);
        assert_eq!(s.scores(0), [51, 49]);
    }

    #[test]
    fn career_update_and_record() {
        let mut e = [Entry::default(); 28];
        let o = end_of_match(0, 0, true, Some(([70, 30], 3, 1)), &mut e);
        assert!(!o.new_record && !o.tier_up);
        assert_eq!(e[7], Entry { played: true, best_score: 70, grade: 4 });
        let o = end_of_match(0, 0, true, Some(([75, 25], 3, 1)), &mut e);
        assert!(o.new_record);
        let o = end_of_match(0, 0, false, Some(([40, 60], 3, 1)), &mut e);
        assert!(!o.new_record);
        assert_eq!(e[7], Entry { played: true, best_score: 75, grade: 4 });
    }

    #[test]
    fn tier_sixteen() {
        let mut e = [Entry::default(); 28];
        for c in 0..14 {
            e[2 * c].best_score = 80;
        }
        e[0].best_score = 79;
        let o = end_of_match(15, 15, true, Some(([85, 15], 0, 0)), &mut e);
        assert_eq!((o.tier, o.tier_up), (16, true));
        let mut e2 = e;
        e2[2].best_score = 10;
        assert_eq!(end_of_match(15, 15, true, Some(([85, 15], 0, 0)), &mut e2).tier, 15);
        assert_eq!(end_of_match(15, 15, false, Some(([20, 80], 0, 0)), &mut e).tier, 15);
    }
}
