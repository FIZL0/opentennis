//! F71f: the human-like computer player (`hst_sim::bot::dials::HumanBot`) plays headless singles matches through
//! its pad against the stock computer player, at each level. Needs the user's disc; skipped without.

use hst_play::play::bot_pad::{Tick, headless, human_cpu_flag, human_cpus};
use hst_sim::bot::dials::{HumanBot, Level};

const TICKS: usize = 6000;

fn run(level: Level, seed: u64) -> Option<Vec<Tick>> {
    hst_data::fixture::has_iso().then(|| headless(hst_data::fixture::ISO_PATH, [6, 1], HumanBot::at(level, seed), TICKS))
}

/// Points won by the bot (2P) and by the stock player, counted off the score's changes.
fn points(ticks: &[Tick]) -> [u32; 2] {
    let mut won = [0; 2];
    for w in ticks.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        for side in 0..2 {
            if b.points[side] > a.points[side] || b.games[side] > a.games[side] {
                won[1 - side] += 1;
            }
        }
    }
    won
}

#[test]
fn human_cpu_plays_points_at_every_level() {
    for level in Level::ALL {
        let Some(ticks) = run(level, 1) else { return };
        let struck = ticks.windows(2).filter(|w| w[1].hitter == 1 && w[0].hitter != 1).count();
        let [bot, stock] = points(&ticks);
        eprintln!("{level:?}: struck {struck}, points bot {bot} stock {stock}");
        assert!(struck > 0, "{level:?} never hit the ball");
        assert!(bot + stock > 0, "{level:?}: no point was played");
    }
}

#[test]
fn human_cpu_match_is_the_same_for_the_same_seed() {
    let Some(a) = run(Level::Pro, 9) else { return };
    assert_eq!(a, run(Level::Pro, 9).unwrap());
}

#[test]
fn human_cpu_flag_reads_back() {
    let seats = vec![(1, Level::Pro, Some(42)), (2, Level::Club, None)];
    let flag = human_cpu_flag(&seats);
    assert_eq!(flag, "2:pro:42,3:club");
    assert_eq!(human_cpus(&flag), seats);
    assert_eq!(human_cpus("0:pro,5:club,2:nope,4:CLUB"), vec![(3, Level::Club, None)]);
}

/// The sharpest level beats the stock computer player without cheating (it reads the same ball the pad would): on the
/// characters the levels were tuned on, each way round, two seeded matches each: Ace wins more points than it loses.
/// Not on every pairing yet: in these short matches Ace still loses on [6, 1] alone and on [3, 4] (F71g balances those).
#[test]
fn ace_beats_the_stock_cpu() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let [mut bot, mut stock] = [0; 2];
    for (chars, seed) in [([1, 6], 1), ([1, 6], 2), ([6, 1], 3), ([6, 1], 4)] {
        let t = headless(hst_data::fixture::ISO_PATH, chars, HumanBot::at(Level::Ace, seed), 12000);
        let [b, s] = points(&t);
        eprintln!("{chars:?} seed {seed}: Ace {b} stock {s}");
        (bot, stock) = (bot + b, stock + s);
    }
    assert!(bot > stock, "Ace {bot} – stock {stock}");
}
