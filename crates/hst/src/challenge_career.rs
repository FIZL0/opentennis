//! F16: Challenge mode's tier and career stats (R16 spec). What a finished Challenge match does to them is one pure
//! function, [`finish`]: a win steps the tier up by one toward the match's tier ([`tier_step`]); a rank-6 match, won or
//! lost, records the human's score and grade in the character's career entry ([`update_career`]) and can lift the
//! tier from 15 to 16 ([`reaches_tier_16`]). The score comes from a [`ScoreSums`] fed once per finished game.
//!
//! Every computer player's roster tier is its AI row's 段位 (rank) cell (`hst_sim::ai::AiParams::rank`), read from the
//! disc. The result screen and the match setup that call this come later (F13, F14).
// Nothing calls it yet outside its tests: the match setup and the result screen will.
#![allow(dead_code)]

use crate::play::challenge::Career;
use hst_data::challenge::{CHARACTERS, Match};
use hst_sim::ai::AiParams;
use hst_sim::ps2::{add, div, mul, utof};

/// The highest tier a win against a stronger opponent reaches; [`TOP_TIER`] needs every character's 80.
pub const LADDER_TOP: u8 = 15;
pub const TOP_TIER: u8 = 16;
/// The tier the match screens show for a player outside the ladder (a human outside Challenge).
pub const NO_TIER: u8 = 17;
/// Career entries: one per character and hand choice (`2 × character + hand`).
pub const CAREERS: usize = 2 * CHARACTERS;
/// The best score every character needs for [`TOP_TIER`].
const TOP_TIER_SCORE: u32 = 80;

/// The tier of a match: the roster tier of its first opponent's own row (the weaker row a twice-lost match swaps in
/// doesn't count).
pub fn match_tier(m: &Match, roster: &[AiParams]) -> u8 {
    m.opponents.first().and_then(|o| roster.get(o.ai_row as usize)).map_or(0, |a| a.rank)
}

/// The tier a match screen shows beside a player: a human in Challenge has the saved tier (17 when that player row is
/// marked computer-controlled), any other human 17, a computer player its roster tier.
pub fn shown_tier(human: bool, challenge: bool, cpu_marked: bool, saved: u8, roster_tier: u8) -> u8 {
    match (human, challenge && !cpu_marked) {
        (false, _) => roster_tier,
        (true, true) => saved,
        (true, false) => NO_TIER,
    }
}

/// A win's tier step: one up while below the match's tier, never more, never down. Also whether it rose.
pub fn tier_step(tier: u8, match_tier: u8) -> (u8, bool) {
    if tier < match_tier { (tier + 1, true) } else { (tier, false) }
}

/// `round(x)` the way the game rounds a positive float: add a half, drop the fraction.
fn round(x: f32) -> u32 {
    add(x, 0.5) as u32
}

/// The running score of a match: per game, each side's points as a percentage of the game winner's, summed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScoreSums {
    sums: [u32; 2],
    games: u32,
}

impl ScoreSums {
    /// A game (or tie-break) has ended with the two sides' points in it, the winning point counted.
    pub fn game(&mut self, points: [u32; 2]) {
        let most = points[0].max(points[1]);
        if most == 0 {
            return;
        }
        let unit = div(100.0, utof(most));
        for (sum, p) in self.sums.iter_mut().zip(points) {
            *sum += round(mul(unit, utof(p)));
        }
        self.games += 1;
    }

    /// The two sides' scores (out of 100, summing to 100) once side `winner` has won: the winner always shows at least
    /// 51 and the loser at most 49.
    pub fn scores(&self, winner: usize) -> [u32; 2] {
        let mut s0 = 50;
        if self.games > 0 {
            let games = utof(self.games);
            let [a0, a1] = self.sums.map(|s| utof(round(div(utof(s), games))));
            s0 = round(mul(div(a0, add(a0, a1)), 100.0));
        }
        let mut s = [s0, 100 - s0];
        if s[winner] <= 50 {
            s[winner] = 51;
            s[1 - winner] = 49;
        }
        s
    }
}

/// The grade (0 worst .. 5 best) of a rank-6 match from the winner's score (51..100) and who won.
pub fn grade(human_won: bool, winner_score: u32) -> u8 {
    let band = match winner_score {
        ..65 => 0,
        65..80 => 1,
        _ => 2,
    };
    if human_won { 3 + band } else { 2 - band }
}

/// The career entry of a character and the pick screen's hand choice (0/1).
pub fn career_key(character: u8, hand: u8) -> usize {
    2 * character as usize + (hand & 1) as usize
}

/// Records a rank-6 match's score and grade in an entry: played, the best score and grade so far. True when it is a
/// new record (the entry had been played and the score beats its best).
pub fn update_career(entry: &mut Career, score: u32, grade: u8) -> bool {
    let record = entry.played && score > entry.best_score;
    *entry = Career { played: true, best_score: entry.best_score.max(score), grade: entry.grade.max(grade) };
    record
}

/// Whether a won rank-6 match lifts a tier-15 player to 16: every character's hand-0 entry has a best of 80 or more.
pub fn reaches_tier_16(tier: u8, human_won: bool, careers: &[Career]) -> bool {
    human_won
        && tier == LADDER_TOP
        && (0..CHARACTERS as u8).all(|c| careers.get(career_key(c, 0)).is_some_and(|e| e.best_score >= TOP_TIER_SCORE))
}

/// What a finished Challenge match was.
#[derive(Clone, Copy, Debug)]
pub struct Finished {
    pub human_won: bool,
    /// A rank-6 match (its rank's wins-to-rank-up is 0).
    pub last_rank: bool,
    /// The match's tier ([`match_tier`]).
    pub tier: u8,
    /// The human's character and the pick screen's hand choice.
    pub character: u8,
    pub hand: u8,
    /// The match's score sums (the human is side 0).
    pub sums: ScoreSums,
}

/// What the result screen lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Messages {
    /// "Tier up" (at most once a match).
    pub tier_up: bool,
    /// A new record for the character (rank-6 matches the character had played before).
    pub new_record: bool,
}

/// The tier and career entries after a Challenge match, run after its rank and reward handling. Pads a career list
/// shorter than [`CAREERS`] (an older save) first.
pub fn finish(m: &Finished, tier: &mut u8, careers: &mut Vec<Career>) -> Messages {
    let mut msg = Messages::default();
    if m.human_won {
        (*tier, msg.tier_up) = tier_step(*tier, m.tier);
    }
    if !m.last_rank {
        return msg;
    }
    if careers.len() < CAREERS {
        careers.resize(CAREERS, Career::default());
    }
    let winner = if m.human_won { 0 } else { 1 };
    let scores = m.sums.scores(winner);
    let g = grade(m.human_won, scores[winner]);
    msg.new_record = update_career(&mut careers[career_key(m.character, m.hand)], scores[0], g);
    if reaches_tier_16(*tier, m.human_won, careers) {
        *tier = TOP_TIER;
        msg.tier_up = true;
    }
    msg
}

#[cfg(test)]
mod tests {
    use super::*;
    use hst_data::{fixture, xb::Archive};

    fn sums(games: &[[u32; 2]]) -> ScoreSums {
        let mut s = ScoreSums::default();
        games.iter().for_each(|g| s.game(*g));
        s
    }

    fn won(tier: u8, last_rank: bool, human_won: bool, sums: ScoreSums) -> Finished {
        Finished { human_won, last_rank, tier, character: 3, hand: 0, sums }
    }

    #[test]
    fn game_percentages() {
        // 4-2: 100 and 50; 3-5 (deuce game): 60 and 100; 7-6 tie-break: 100 and round(14.285… × 6) = 86
        let s = sums(&[[4, 2], [3, 5], [7, 6]]);
        assert_eq!(s.sums, [260, 236]);
        assert_eq!(s.games, 3);
        // 1-4: 25 exactly; 3-4: 75; 1-7 tie-break: 100/7 × 1 = 14.28… → 14
        assert_eq!(sums(&[[1, 4]]).sums, [25, 100]);
        assert_eq!(sums(&[[3, 4]]).sums, [75, 100]);
        assert_eq!(sums(&[[1, 7]]).sums, [14, 100]);
        // a game nobody scored in feeds nothing
        assert_eq!(sums(&[[0, 0]]), ScoreSums::default());
    }

    #[test]
    fn match_scores() {
        // averages 87 (260/3 = 86.67) and 79 (236/3 = 78.67): 87/166 = 52.4 %
        let s = sums(&[[4, 2], [3, 5], [7, 6]]);
        assert_eq!(s.scores(0), [52, 48]);
        // a love match: 100 against 0
        let love = sums(&[[4, 0], [4, 0]]);
        assert_eq!(love.scores(0), [100, 0]);
        // the loser of a close match never shows 50 or more
        let even = sums(&[[4, 2], [2, 4]]);
        assert_eq!(even.scores(0), [51, 49]);
        assert_eq!(even.scores(1), [49, 51]);
        assert_eq!(s.scores(1), [49, 51]);
        // no game counted: an even split, then the winner's fix
        assert_eq!(ScoreSums::default().scores(1), [49, 51]);
    }

    #[test]
    fn grades() {
        for (w, win, lose) in [(51, 3, 2), (64, 3, 2), (65, 4, 1), (79, 4, 1), (80, 5, 0), (100, 5, 0)] {
            assert_eq!(grade(true, w), win, "{w}");
            assert_eq!(grade(false, w), lose, "{w}");
        }
    }

    #[test]
    fn tier_steps() {
        assert_eq!(tier_step(0, 4), (1, true));
        assert_eq!(tier_step(3, 4), (4, true));
        assert_eq!(tier_step(4, 4), (4, false));
        assert_eq!(tier_step(9, 2), (9, false));
        // a win steps it, a loss doesn't; neither touches careers outside rank 6
        let (mut tier, mut careers) = (2, vec![Career::default(); CAREERS]);
        let msg = finish(&won(9, false, true, sums(&[[4, 0]])), &mut tier, &mut careers);
        assert_eq!((tier, msg), (3, Messages { tier_up: true, new_record: false }));
        finish(&won(9, false, false, sums(&[[0, 4]])), &mut tier, &mut careers);
        assert_eq!(tier, 3);
        assert!(careers.iter().all(|c| *c == Career::default()));
    }

    #[test]
    fn career_updates() {
        let (mut tier, mut careers) = (15, vec![Career::default(); CHARACTERS]);
        // a loss in rank 6 is recorded too (and pads an old 14-entry list)
        let msg = finish(&won(15, true, false, sums(&[[2, 4], [4, 3], [1, 4]])), &mut tier, &mut careers);
        assert_eq!(careers.len(), CAREERS);
        let e = careers[career_key(3, 0)];
        assert!(e.played && e.best_score < 50 && e.grade == 2);
        assert_eq!(msg, Messages::default());
        // a better score on a played entry is a new record; a worse one keeps best and grade
        let msg = finish(&won(15, true, true, sums(&[[4, 0], [4, 1]])), &mut tier, &mut careers);
        assert!(msg.new_record && !msg.tier_up);
        assert_eq!(careers[career_key(3, 0)], Career { played: true, best_score: 88, grade: 5 });
        let msg = finish(&won(15, true, false, sums(&[[0, 4]])), &mut tier, &mut careers);
        assert_eq!(careers[career_key(3, 0)], Career { played: true, best_score: 88, grade: 5 });
        assert!(!msg.new_record);
        // the other hand is its own entry, and a first play is no record
        let mut m = won(15, true, true, sums(&[[4, 0]]));
        m.hand = 1;
        assert!(!finish(&m, &mut tier, &mut careers).new_record);
        assert_eq!(careers[career_key(3, 1)], Career { played: true, best_score: 100, grade: 5 });
    }

    #[test]
    fn tier_16() {
        let top = Career { played: true, best_score: 80, grade: 5 };
        let mut careers = vec![Career::default(); CAREERS];
        for c in 0..CHARACTERS as u8 {
            careers[career_key(c, 0)] = top;
        }
        careers[career_key(3, 0)] = Career::default();
        // only hand-0 entries count
        let mut low = careers.clone();
        low[career_key(3, 1)] = top;
        assert!(!reaches_tier_16(15, true, &low));
        // the last character's 80+ win lifts 15 to 16 with one tier-up message
        let mut tier = 15;
        let msg = finish(&won(15, true, true, sums(&[[4, 0]])), &mut tier, &mut careers);
        assert_eq!((tier, msg.tier_up), (TOP_TIER, true));
        // not below 15 or on a loss; but the test runs after this match's own step, so 14 to 16 in one win can happen
        assert!(!reaches_tier_16(14, true, &careers));
        assert!(!reaches_tier_16(15, false, &careers));
        let mut tier = 14;
        let msg = finish(&won(15, true, true, sums(&[[4, 0]])), &mut tier, &mut careers);
        assert_eq!((tier, msg.tier_up), (TOP_TIER, true));
        let mut tier = 14;
        finish(&won(14, true, true, sums(&[[4, 0]])), &mut tier, &mut careers);
        assert_eq!(tier, 14);
        // a winner's score of 79 isn't enough
        careers[career_key(3, 0)] = Career { played: true, best_score: 79, grade: 4 };
        assert!(!reaches_tier_16(15, true, &careers));
    }

    /// A save after a rank-6 match (28 entries) and one from before this (14) both load.
    #[test]
    fn careers_saved() {
        use crate::play::challenge::Progress;
        let mut p = Progress::default();
        p.careers.truncate(CHARACTERS);
        assert!(Progress::from_text(&p.to_text()).is_some());
        let mut tier = 15;
        finish(&won(15, true, true, sums(&[[4, 0]])), &mut tier, &mut p.careers);
        assert_eq!(p.careers.len(), CAREERS);
        assert_eq!(Progress::from_text(&p.to_text()), Some(p.clone()));
        assert_eq!(Progress::default().careers.len(), CAREERS);
    }

    #[test]
    fn shown_tiers() {
        assert_eq!(shown_tier(true, true, false, 7, 3), 7);
        assert_eq!(shown_tier(true, true, true, 7, 3), NO_TIER);
        assert_eq!(shown_tier(true, false, false, 7, 3), NO_TIER);
        assert_eq!(shown_tier(false, true, false, 7, 3), 3);
    }

    /// The roster tiers of rows 0..56 the original holds in RAM (R16 spec, read over PINE), from the disc's AIParam.csv.
    #[test]
    fn roster_tiers_from_disc() {
        let Some(csv) = fixture::iso().ok().and_then(|mut iso| {
            let data = iso.read("PCDATA/PCDATA.XB").ok()?;
            let arc = Archive::parse(&data).ok()?;
            let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("aiparam.csv"))?;
            arc.read(e).ok()
        }) else {
            return fixture::skip("disc missing, roster tiers skipped");
        };
        let block = [12, 12, 12, 13, 13, 12, 13, 13, 14, 14, 14, 15, 13, 12];
        let want: Vec<u8> = [[0, 0, 0, 4, 3, 1, 5, 6, 8, 9, 9, 10, 7, 3], [1, 1, 2, 7, 6, 2, 8, 9, 10, 10, 11, 12, 9, 5], block, block].concat();
        let roster = AiParams::table(&csv);
        assert_eq!(roster[..56].iter().map(|a| a.rank).collect::<Vec<_>>(), want);
    }

    /// Rank-6 Challenge matches recorded in the original over PINE (research/f17_challenge_match.py, converted by
    /// research/f17_fixture.py): fed the same game counts from the same starting sums, the scores equal the Match
    /// Ratings the original stored and showed.
    #[test]
    fn ratings_match_the_original() {
        let Ok(text) = fixture::read_to_string("fixtures/challenge/f17_ratings.txt") else {
            return fixture::skip("fixtures/challenge/f17_ratings.txt missing, recorded ratings skipped");
        };
        let mut matches = 0;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let (head, games) = line.split_once(':').expect("rating line has a ':'");
            let n: Vec<u32> = head.split_whitespace().map(|w| w.parse().unwrap()).collect();
            let games: Vec<[u32; 2]> = games
                .split_whitespace()
                .map(|g| {
                    let (a, b) = g.split_once('-').unwrap();
                    [a.parse().unwrap(), b.parse().unwrap()]
                })
                .collect();
            let mut s = ScoreSums { sums: [n[2], n[3]], games: n[4] };
            games.iter().for_each(|g| s.game(*g));
            let won = |side: usize| games.iter().filter(|g| g[side] > g[1 - side]).count();
            let winner = if won(0) > won(1) { 0 } else { 1 };
            assert_eq!(s.scores(winner), [n[0], n[1]], "{line}");
            matches += 1;
        }
        assert!(matches > 0, "no recorded matches in the fixture");
    }
}
