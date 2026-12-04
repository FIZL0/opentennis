//! A pad bot's memory (`hst_sim::bot::memory`): it learns the opponent's habits from what it sees during the match,
//! leans toward their usual ball before they hit it, and is caught out when they break the habit.

use hst_sim::bot::eyes::{Bounce, Sight};
use hst_sim::bot::hands::{Hands, Plan, Spot, meet};
use hst_sim::bot::head::{Habits, Head, Score, Shot, Situation, TacticsDepth};
use hst_sim::bot::memory::Memory;
use hst_sim::bot::pad::VirtualPad;
use hst_sim::bot::{Moment, View};

/// The bot on the −z end, at the middle of its baseline.
const ME: [f32; 3] = [0.0, 0.0, -11.5];
/// How far behind the bot's eyes are in these tests (ticks).
const DELAY: u32 = 12;

fn view(moment: Moment, serving: bool, me: [f32; 3], ball: [f32; 3], ball_vel: [f32; 3]) -> View {
    View { tick: 0, moment, serving, me, ball, ball_vel, flipped: me[2] > 0.0 }
}

/// Flies a ball from `from` to a bounce at `to` (x, z) in `ticks`, arcing 1.5 m up, then one tick up off the
/// bounce, showing each tick to `mem` with the opponent at `them`.
fn fly(mem: &mut Memory, me: [f32; 3], them: [f32; 3], from: [f32; 2], to: [f32; 2], ticks: u32) {
    let at = |t: f32| {
        let s = t / ticks as f32;
        [from[0] + (to[0] - from[0]) * s, -(1.0 - s) - 6.0 * s * (1.0 - s) - 0.064, from[1] + (to[1] - from[1]) * s]
    };
    let mut last = at(-1.0);
    for t in 0..=ticks {
        let p = at(t as f32);
        mem.watch(&view(Moment::Rally, false, me, p, [p[0] - last[0], p[1] - last[1], p[2] - last[2]]), them);
        last = p;
    }
    // up off the bounce, still going the same way
    let v = [(to[0] - from[0]) / ticks as f32, -0.05, (to[1] - from[1]) / ticks as f32];
    mem.watch(&view(Moment::Rally, false, me, [to[0] + v[0], -0.1, to[1] + v[2]], v), them);
}

/// One rally ball each way: the opponent at `them` hits to `reply` on the bot's half, the bot plays topspin back
/// to `back`. Ends with a point over.
fn exchange(mem: &mut Memory, them: [f32; 3], reply: [f32; 2], back: [f32; 2]) {
    fly(mem, ME, them, [them[0], them[2]], reply, 60);
    mem.played(Shot::Topspin);
    fly(mem, ME, them, [reply[0], ME[2] + 0.6], back, 60);
}

/// A cross-court habit: from their right (x +3 on the far end) the opponent always goes cross-court, to the bot's
/// left (x −3).
fn cross_court_habit(mem: &mut Memory, n: usize) {
    let them = [3.0, 0.0, 11.0];
    for _ in 0..n {
        exchange(mem, them, [-3.0, -9.0], [3.0, 9.0]);
    }
    mem.watch(&view(Moment::Between, false, ME, [0.0; 3], [0.0; 3]), them);
}

/// The bot's own ball on its way to the opponent at x +3, as its eyes show it.
fn ball_to_their_right() -> Sight {
    Sight { ball: [2.0, -1.5, 0.0], ball_vel: [0.03, 0.0, 0.3], bounce: Some(Bounce { at: [3.0, 9.0], ticks: 30, error: 0.0 }) }
}

/// The opponent's reply from (3, 11) to a bounce at `to`, `DELAY` ticks after their hit (when the bot first sees
/// it), at `pace` m/tick along the court.
fn reply_seen(to: [f32; 2], pace: f32) -> Sight {
    let (from, ticks) = ([3.0, 11.0], (11.0 - to[1]) / pace);
    let v = [(to[0] - from[0]) / ticks, (to[1] - from[1]) / ticks];
    let t = DELAY as f32;
    Sight {
        ball: [from[0] + v[0] * t, -1.2, from[1] + v[1] * t],
        ball_vel: [v[0], 0.0, v[1]],
        bounce: Some(Bounce { at: to, ticks: (ticks - 2.0 * t) as u32, error: 0.0 }),
    }
}

/// Whether a bot standing at x `stand` can get a racket on the read ball before it passes (running `Head::RUN`,
/// reaching `Head::REACH`).
fn reaches(stand: f32, s: &Sight) -> bool {
    let m = meet([stand, 0.0, ME[2]], s, DELAY, false).expect("the reply is coming");
    (m.x - stand).abs() - Head::REACH <= m.ticks * Head::RUN
}

#[test]
fn it_starts_empty() {
    let m = Memory::new();
    assert_eq!(m.habits(), &Habits::default());
    let v = view(Moment::Rally, false, ME, [2.0, -1.5, 0.0], [0.03, 0.0, 0.3]);
    assert_eq!(m.lean(&v, [3.0, 0.0, 11.0], Some(&ball_to_their_right())), None);
    assert_eq!(m.replies_from(2), (0, None));
    assert_eq!(m.net_rushes(), (0, 0.0));
}

#[test]
fn it_leans_cross_court_after_a_run_of_cross_court_returns_and_a_down_the_line_ball_catches_it_out() {
    let mut mem = Memory::new();
    cross_court_habit(&mut mem, 6);
    let (n, usual) = mem.replies_from(2);
    assert_eq!(n, 6);
    let usual = usual.unwrap();
    assert!((usual[0] + 3.0).abs() < 0.2 && (usual[1] + 9.0).abs() < 0.5, "{usual:?}");
    assert_eq!(mem.habits().reply(2), (0, 1.0));

    // the next point: the bot's ball goes to the opponent's right; before they hit it, the bot leans cross-court
    let them = [3.0, 0.0, 11.0];
    let v = view(Moment::Rally, false, ME, [2.0, -1.5, 0.0], [0.03, 0.0, 0.3]);
    let lean = mem.lean(&v, them, Some(&ball_to_their_right())).expect("a habit to lean on");
    assert!(lean.at[0] < -2.0, "{lean:?}");
    assert!(lean.sure > 0.7, "{lean:?}");
    // the hands go there: the stick pushes left (toward −x)
    let (mut hands, mut pad) = (Hands::exact(1), VirtualPad::default());
    hands.tick(&v, Some(&ball_to_their_right()), DELAY, &Plan { to: Spot::At(lean.at), ..Plan::default() }, &mut pad);
    assert!(pad.send().lx < 0x80);
    // a ball to the other side leans nowhere: nothing seen from there
    let other = Sight { ball: [-2.0, -1.5, 0.0], ball_vel: [-0.03, 0.0, 0.3], bounce: None };
    assert_eq!(mem.lean(&v, [-3.0, 0.0, 11.0], Some(&other)), None);

    // the usual cross-court reply: easy from the lean; down the line: out of reach from the lean, where a bot that
    // learnt nothing (standing in the middle) gets there
    let cross = reply_seen([-3.4, -9.0], 0.5);
    let line = reply_seen([3.4, -9.0], 0.5);
    assert!(reaches(lean.at[0], &cross));
    assert!(!reaches(lean.at[0], &line), "lean {lean:?} reaches the down-the-line ball");
    assert!(reaches(ME[0], &line));
}

#[test]
fn it_trusts_a_habit_more_the_more_it_sees_it() {
    let them = [3.0, 0.0, 11.0];
    let v = view(Moment::Rally, false, ME, [2.0, -1.5, 0.0], [0.03, 0.0, 0.3]);
    let mut xs = Vec::new();
    for n in [1, 3, 8] {
        let mut mem = Memory::new();
        cross_court_habit(&mut mem, n);
        xs.push(mem.lean(&v, them, Some(&ball_to_their_right())).unwrap().at[0]);
    }
    assert!(xs[0] > xs[1] && xs[1] > xs[2], "{xs:?}");
    // a habit broken half the time leans less than a steady one
    let mut mixed = Memory::new();
    for i in 0..8 {
        let to = if i % 2 == 0 { [-3.0, -9.0] } else { [3.0, -9.0] };
        exchange(&mut mixed, them, to, [3.0, 9.0]);
    }
    let l = mixed.lean(&v, them, Some(&ball_to_their_right())).unwrap();
    assert!(l.at[0].abs() < 0.3, "{l:?}");
}

#[test]
fn it_keeps_what_it_learnt_across_points_and_ends() {
    let mut mem = Memory::new();
    cross_court_habit(&mut mem, 4);
    for _ in 0..3 {
        mem.watch(&view(Moment::Between, false, ME, [0.0; 3], [0.0; 3]), [0.0, 0.0, 11.0]);
    }
    assert_eq!(mem.replies_from(2).0, 4);
    // after changing ends the same habit, seen from the +z end, is still cross-court
    let me = [-ME[0], 0.0, -ME[2]];
    let them = [-3.0, 0.0, -11.0];
    let v = view(Moment::Rally, false, me, [-2.0, -1.5, 0.0], [-0.03, 0.0, -0.3]);
    let s = Sight { ball: [-2.0, -1.5, 0.0], ball_vel: [-0.03, 0.0, -0.3], bounce: None };
    let lean = mem.lean(&v, them, Some(&s)).unwrap();
    assert!(lean.at[0] > 1.8 && lean.at[1] == me[2], "{lean:?}");
}

#[test]
fn it_learns_where_they_serve_from_each_side() {
    let mut mem = Memory::new();
    let me = [1.0, 0.0, -11.8];
    for _ in 0..5 {
        // they serve from x −0.8 (their right) out wide to the bot's x −3.5, and the bot returns
        let them = [-0.8, 0.0, 11.9];
        mem.watch(&view(Moment::Serve, false, me, [them[0], -2.5, them[2]], [0.0, 0.02, 0.0]), them);
        fly(&mut mem, me, them, [them[0], them[2]], [-3.5, -5.5], 40);
        mem.watch(&view(Moment::Between, false, me, [0.0; 3], [0.0; 3]), them);
    }
    let (n, at) = mem.serves_from(0);
    assert_eq!(n, 5);
    assert!((at.unwrap()[0] + 3.5).abs() < 0.2, "{at:?}");
    assert_eq!(mem.serves_from(1).0, 0);
    // serves aren't rally replies
    assert_eq!((0..3).map(|l| mem.replies_from(l).0).sum::<u32>(), 0);
    // waiting on the next serve from there it leans wide
    let v = view(Moment::Serve, false, me, [-0.8, -2.5, 11.9], [0.0; 3]);
    let lean = mem.lean(&v, [-0.8, 0.0, 11.9], None).unwrap();
    assert!(lean.at[0] < -2.0 && lean.at[1] == me[2], "{lean:?}");
    // from the other side it has seen nothing
    assert_eq!(mem.lean(&v, [0.8, 0.0, 11.9], None), None);
}

#[test]
fn it_learns_where_they_go_after_each_shot_and_the_head_aims_away() {
    // after the bot's topspin the opponent always rushes in to the net on its left (x −2, 3 m out)
    let mut mem = Memory::new();
    for _ in 0..4 {
        fly(&mut mem, ME, [0.0, 0.0, 11.0], [0.0, 11.0], [0.0, -9.0], 60);
        mem.played(Shot::Topspin);
        fly(&mut mem, ME, [-2.0, 0.0, 3.0], [0.0, -10.9], [0.0, 9.0], 60);
        // they volley it back from there
        fly(&mut mem, ME, [-2.0, 0.0, 3.0], [-2.0, 3.0], [1.0, -9.0], 30);
        mem.watch(&view(Moment::Between, false, ME, [0.0; 3], [0.0; 3]), [0.0, 0.0, 11.0]);
    }
    let after = mem.habits().after(Shot::Topspin).expect("learnt");
    assert!((after[0] + 2.0).abs() < 0.1 && (after[1] - 3.0).abs() < 0.1, "{after:?}");
    assert_eq!(mem.habits().after(Shot::Slice), None);
    assert_eq!(mem.net_rushes(), (4, 1.0));
    // the head, fed what it learnt, plays the next drive away from where they will be, not where they stand
    let head = Head::new(TacticsDepth::OpenCourt);
    let sight = Sight { ball: [0.0, -1.0, -2.0], ball_vel: [0.0, 0.01, -0.3], bounce: Some(Bounce { at: [0.0, -8.0], ticks: 20, error: 0.0 }) };
    let them = [0.0, 0.0, 11.0];
    let pick = |habits: &Habits| {
        let s = Situation { me: ME, them, sight: &sight, delay: DELAY, score: Score::default(), habits };
        head.weigh(&s).into_iter().filter(|c| c.shot == Shot::Topspin).reduce(|a, c| if c.value > a.value { c } else { a }).unwrap()
    };
    let learnt = pick(mem.habits());
    assert!(learnt.target[0] > 1.0, "{learnt:?}");
}

#[test]
fn a_volleyed_reply_counts_where_it_was_headed_not_where_the_bot_met_it() {
    let mut mem = Memory::new();
    let them = [3.0, 0.0, 11.0];
    // a cross-court reply headed for the bot's left corner, cut off by the bot at the net at x −1.4 (z −4)
    let (from, to) = ([3.0f32, 11.0f32], [-3.0f32, -11.5f32]);
    let v = [(to[0] - from[0]) / 75.0, 0.0, (to[1] - from[1]) / 75.0];
    let me = [-1.4, 0.0, -4.0];
    for t in 0..=50 {
        let p = [from[0] + v[0] * t as f32, -1.5, from[1] + v[2] * t as f32];
        mem.watch(&view(Moment::Rally, false, me, p, v), them);
    }
    let back = [0.05, -0.02, 0.3];
    mem.watch(&view(Moment::Rally, false, me, [-1.0, -1.5, -4.0], back), them);
    let (n, at) = mem.replies_from(2);
    assert_eq!(n, 1);
    let at = at.unwrap();
    assert!(at[0] < -2.0, "counted where it was met: {at:?}");
}
