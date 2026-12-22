//! F71a: a pad bot plays a headless match through its pad alone (`hst_play::play::bot_pad`): the test bot
//! (`hst_sim::bot::Chaser`) on 2P against the stock computer player. Needs the user's disc; skipped without.

use hst_play::play::bot_pad::{Tick, headless};
use hst_sim::bot::{Chaser, Moment};

const TICKS: usize = 3000;

fn run() -> Option<Vec<Tick>> {
    hst_data::fixture::has_iso().then(|| headless(hst_data::fixture::ISO_PATH, [6, 1], Chaser::default(), TICKS))
}

#[test]
fn bot_pad_plays_a_match_through_its_pad() {
    let Some(ticks) = run() else { return };
    // it moved its player with the stick
    let moved = ticks.windows(2).filter(|w| w[0].me != w[1].me && w[1].pad.lx != 0x80).count();
    // its presses reached the game: its player struck the ball (a serve or a return)
    let struck = ticks.windows(2).filter(|w| w[1].hitter == 1 && w[0].hitter != 1).count();
    let presses = ticks.windows(2).filter(|w| w[1].pad.buttons & !w[0].pad.buttons != 0).count();
    let rallies = ticks.iter().filter(|t| t.moment == Moment::Rally).count();
    let end = ticks.last().unwrap();
    eprintln!("moved {moved}, presses {presses}, struck {struck}, rally ticks {rallies}, points {:?} games {:?}", end.points, end.games);
    assert!(moved > 0, "the bot's stick never moved its player");
    assert!(struck > 0, "the bot's presses never hit the ball");
    assert!(end.points != [0, 0] || end.games != [0, 0], "no point was played");
}

#[test]
fn bot_pad_match_is_the_same_every_run() {
    let Some(a) = run() else { return };
    assert_eq!(a, run().unwrap());
}
