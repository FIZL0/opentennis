//! Challenge mode's match table read from the user's disc: the ladder's shape as the R15 spec reads it (66 matches
//! in 7 ranks, each rank's wins needed, one reward per match covering every locked item once, the waits pointing
//! back down the ladder). Skips without the ISO.

use hst_data::challenge::{self, Item, ITEMS, MATCHES};
use hst_data::exe::Release;
use hst_data::fixture;
use std::collections::HashSet;

#[test]
fn challenge_table_from_disc() {
    for disc in fixture::discs() {
        let mut iso = disc.iso();
        let t = challenge::read(&mut iso).unwrap();
        assert_eq!(t.len(), MATCHES);

        // ranks 0..5 need 4, 4, 5, 6, 7, 6 wins; every match of a rank says the same; the last rank's say 0
        let wins = [4, 4, 5, 6, 7, 6, 0];
        let mut per_rank = [0; 7];
        for m in &t {
            assert_eq!(m.wins_needed, wins[m.rank as usize], "match {}", m.id);
            per_rank[m.rank as usize] += 1;
            // ranks never go down along the table, and a wait names an earlier match of the same rank
            if m.id > 0 {
                assert!(m.rank >= t[m.id as usize - 1].rank);
            }
            for n in m.needs.iter().flatten() {
                assert!(*n < m.id && t[*n as usize].rank == m.rank, "match {} waits on {n}", m.id);
            }
            assert_eq!(m.opponents.len(), 1 + m.doubles as usize, "match {}", m.id);
            assert!(matches!((m.sets, m.games), (1, 4) | (1, 6) | (3, 2)), "match {}", m.id);
            // a match that unlocks a court is played on it
            if let Some(Item::Court(k)) = m.reward {
                assert_eq!(m.court, Some(k), "match {}", m.id);
            }
        }
        assert_eq!(per_rank, [5, 5, 6, 8, 8, 6, 28]);

        // one reward each, all different; with the items owned from the start they make up the whole list
        let start = [Item::Character(0), Item::Character(1), Item::Umpire(0), Item::Court(0), Item::Court(3), Item::Court(5)];
        let mut seen: HashSet<usize> = start.iter().map(|i| i.number()).collect();
        for m in &t {
            let r = m.reward.unwrap_or_else(|| panic!("match {} pays nothing", m.id));
            assert!(seen.insert(r.number()), "match {} pays {r:?} twice", m.id);
        }
        assert_eq!(seen.len(), ITEMS);

        // spot checks against the spec's decoded rows
        let m = &t[4];
        assert_eq!((m.doubles, m.court, m.needs, m.reward), (true, Some(7), [Some(2), Some(3)], Some(Item::Court(7))));
        assert_eq!((m.opponents[0].ai_row, m.opponents[0].costume, m.opponents[0].weak_row), (2, Some(1), Some(58)));
        assert_eq!((m.opponents[1].ai_row, m.opponents[1].weak_row), (5, Some(61)));
        // the Japanese ladder fixes no opponent's grade
        let grades = match disc.release {
            Release::Us | Release::Europe => (Some(0), Some(1)),
            Release::Japan => (None, None),
        };
        assert_eq!(((t[16].grade, t[35].grade), t[15].fixed_camera, t[11].markers_off), (grades, true, true), "{}", disc.name());
        assert_eq!((t[43].opponents[0].formation, t[47].opponents[0].formation), (1, 2));
        assert_eq!((t[38].opponents[0].ai_row, t[38].opponents[0].costume, t[38].opponents[0].weak_row), (42, Some(4), None));
        assert_eq!(t[10].opponents[1].weak_row, None);
        assert_eq!(t[65].reward, Some(Item::Costume9(11)));
    }
}
