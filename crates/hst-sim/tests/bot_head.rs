//! A pad bot's head (`hst_sim::bot::head`): the shot and target it picks from its read of the ball, the score,
//! where both players stand and the opponent's habits, and the plan it hands to the hands.

use hst_sim::bot::eyes::{Bounce, Sight};
use hst_sim::bot::hands::Hands;
use hst_sim::bot::head::{Choice, Habits, Head, Score, Shot, Situation, TacticsDepth, contact, frame};
use hst_sim::bot::pad::{self, VirtualPad};
use hst_sim::bot::{Moment, View};

/// A rally ball coming at a bot on the −z end: crossing z −2 at 1 m up, 0.3 m/tick, read to bounce at (`x`, −8)
/// in 20 ticks.
fn deep_ball(x: f32) -> Sight {
    Sight {
        ball: [x, -1.0, -2.0],
        ball_vel: [0.0, 0.01, -0.3],
        bounce: Some(Bounce { at: [x, -8.0], ticks: 20, error: 0.0 }),
    }
}

/// The same court turned end for end (the bot on the +z end).
fn turned(s: Sight) -> Sight {
    Sight {
        ball: [-s.ball[0], s.ball[1], -s.ball[2]],
        ball_vel: [-s.ball_vel[0], s.ball_vel[1], -s.ball_vel[2]],
        bounce: s.bounce.map(|b| Bounce { at: [-b.at[0], -b.at[1]], ..b }),
    }
}

fn pick(head: &Head, me: [f32; 3], them: [f32; 3], sight: &Sight, habits: &Habits) -> Choice {
    let s = Situation { me, them, sight, delay: 12, score: Score::default(), habits };
    head.choose(&s).expect("a coming ball gets a choice")
}

#[test]
fn it_aims_away_from_an_opponent_stuck_on_one_side() {
    let none = Habits::default();
    for depth in [TacticsDepth::OpenCourt, TacticsDepth::NextBall] {
        let head = Head::new(depth);
        for side in [-1.0f32, 1.0] {
            for ball_x in [-1.5, 0.0, 1.5] {
                let me = [0.0, 0.0, -11.5];
                let them = [3.5 * side, 0.0, 11.0];
                let c = pick(&head, me, them, &deep_ball(ball_x), &none);
                assert!(c.target[0] * side < -1.0, "{depth:?} opponent at x {}: {c:?}", them[0]);
                assert!(c.target[1] > 0.0, "on the other half: {c:?}");
                // from the other end it is the same thinking, mirrored
                let t = pick(&head, [-me[0], 0.0, -me[2]], [-them[0], 0.0, -them[2]], &turned(deep_ball(ball_x)), &none);
                assert_eq!((t.shot, t.target), (c.shot, [-c.target[0], -c.target[1]]), "{depth:?}");
            }
        }
    }
}

#[test]
fn it_smashes_a_short_high_ball_near_the_net() {
    let head = Head::default();
    let me = [0.5, 0.0, -3.0];
    // floating over the net, 3.5 m up and slow: still about 2.5 m up when it reaches the bot
    let high = Sight { ball: [0.3, -3.5, -1.0], ball_vel: [0.0, 0.0, -0.05], bounce: None };
    let c = contact(me, &high, 12).unwrap();
    assert!(c.volley && c.height > Head::SMASH_HEIGHT, "{c:?}");
    for them in [[0.0, 0.0, 11.0], [-3.0, 0.0, 9.0], [2.0, 0.0, 5.0]] {
        let pick = pick(&head, me, them, &high, &Habits::default());
        assert_eq!(pick.shot, Shot::Smash, "opponent at {them:?}: {pick:?}");
        assert_eq!(pick.plan().shot, pad::CROSS);
    }
    // the same ball at waist height is no smash
    let low = Sight { ball: [0.3, -1.0, -1.0], ball_vel: [0.0, -0.01, -0.05], ..high };
    assert_ne!(pick(&head, me, [0.0, 0.0, 11.0], &low, &Habits::default()).shot, Shot::Smash);
}

#[test]
fn it_lobs_a_player_at_the_net_and_drops_one_far_back() {
    let head = Head::default();
    let none = Habits::default();
    // at the net and square in the middle: the passing lanes are covered, over them is not
    let c = pick(&head, [0.0, 0.0, -11.5], [0.0, 0.0, 2.0], &deep_ball(0.0), &none);
    assert_eq!(c.shot, Shot::Lob, "{c:?}");
    assert!(c.target[1] > 7.0, "deep: {c:?}");
    // the bot in at the service line on a slow ball, the opponent camped well behind their baseline
    let slow = Sight {
        ball: [0.0, -1.0, -1.0],
        ball_vel: [0.0, 0.01, -0.15],
        bounce: Some(Bounce { at: [0.0, -5.0], ticks: 10, error: 0.0 }),
    };
    let c = pick(&head, [0.0, 0.0, -6.5], [0.0, 0.0, 14.0], &slow, &none);
    assert_eq!(c.shot, Shot::Drop, "{c:?}");
    assert!(c.target[1] < 4.0, "short: {c:?}");
}

#[test]
fn it_aims_away_from_where_the_opponent_habitually_goes() {
    let head = Head::default();
    let (me, them) = ([0.0, 0.0, -11.5], [0.0, 0.0, 11.0]);
    for lean in [-3.0f32, 3.0] {
        let mut habits = Habits::default();
        for shot in Shot::ALL {
            habits.set_after(shot, frame(me, [lean, 11.0]));
        }
        let c = pick(&head, me, them, &deep_ball(0.0), &habits);
        assert!(c.target[0] * lean < -1.0, "they go to x {lean}: {c:?}");
        // the same habit seen from the other end (kept in the bot's frame) means the same thing
        let me2 = [0.0, 0.0, 11.5];
        let mut h2 = Habits::default();
        for shot in Shot::ALL {
            h2.set_after(shot, [lean, 11.0]);
        }
        let t = pick(&head, me2, [0.0, 0.0, -11.0], &turned(deep_ball(0.0)), &h2);
        assert_eq!(t.target, [-c.target[0], -c.target[1]]);
    }
}

#[test]
fn looking_a_ball_ahead_steers_clear_of_their_usual_reply() {
    // the bot stands on its right (x +3 from the −z end, lane 2 as it looks) and the opponent in the middle
    let (me, them) = ([3.0, 0.0, -11.5], [0.0, 0.0, 11.0]);
    let open = pick(&Head::new(TacticsDepth::OpenCourt), me, them, &deep_ball(2.0), &Habits::default());
    let ahead = pick(&Head::new(TacticsDepth::NextBall), me, them, &deep_ball(2.0), &Habits::default());
    // looking ahead it drags them wide, at least as wide as for the open court alone
    assert!(ahead.target[0].abs() >= open.target[0].abs(), "{open:?} {ahead:?}");
    // the opponent always answers a ball to the bot's left (as it looks: x < 0) by going to the bot's lane 0, far
    // from where it stands, so a head that looks ahead stops feeding them that ball
    let mut habits = Habits::default();
    for _ in 0..10 {
        habits.add_reply(0, 0);
    }
    let base = pick(&Head::new(TacticsDepth::NextBall), me, them, &deep_ball(2.0), &Habits::default());
    let wary = pick(&Head::new(TacticsDepth::NextBall), me, them, &deep_ball(2.0), &habits);
    assert!(base.target[0] < -1.0, "{base:?}");
    assert!(wary.target[0] > -1.0, "{wary:?}");
    // just the open court: habits of replies don't come into it
    let blind = pick(&Head::new(TacticsDepth::OpenCourt), me, them, &deep_ball(2.0), &habits);
    assert_eq!(blind, open);
}

#[test]
fn it_plays_safer_on_a_big_point() {
    let head = Head::new(TacticsDepth::OpenCourt);
    let (me, them) = ([0.0, 0.0, -11.5], [2.5, 0.0, 11.0]);
    let none = Habits::default();
    let sight = deep_ball(0.0);
    let at = |score| head.choose(&Situation { me, them, sight: &sight, delay: 12, score, habits: &none }).unwrap();
    let calm = at(Score::default());
    // break point against, serving at 5-5
    let big = at(Score { points: [2, 3], games: [5, 5], serving: true });
    let margin = |c: Choice| (4.115 - c.target[0].abs()).min(11.885 - c.target[1]);
    assert!(margin(big) > margin(calm), "{calm:?} {big:?}");
    // a lead to play with swings freer than a deficit, at the same point
    let ahead = at(Score { points: [1, 1], games: [4, 1], serving: false });
    let behind = at(Score { points: [1, 1], games: [1, 4], serving: false });
    assert!(Score { games: [4, 1], ..Score::default() }.caution() < Score { games: [1, 4], ..Score::default() }.caution());
    assert!(margin(ahead) <= margin(behind), "{ahead:?} {behind:?}");
}

#[test]
fn the_hands_point_the_stick_at_the_heads_target_as_they_press() {
    let head = Head::default();
    let none = Habits::default();
    // from the −z end, and from the +z end with the camera looking from there (the stick turned through the screen)
    for (end, them_x, want) in [(1.0f32, 3.5f32, -1.0f32), (1.0, -3.5, 1.0), (-1.0, 3.5, -1.0), (-1.0, -3.5, 1.0)] {
        let me = [0.0, 0.0, -11.5 * end];
        let flipped = end < 0.0;
        let mut hands = Hands::exact(7);
        let mut pad = VirtualPad::default();
        let mut pressed = None;
        // a flat volley-height ball straight down the middle; the bot's eyes read it perfectly
        for t in 0..80u32 {
            let ball = [0.0, -1.0, (6.0 - 0.3 * t as f32) * end];
            let sight = Sight { ball, ball_vel: [0.0, 0.0, -0.3 * end], bounce: None };
            let choice = pick(&head, me, [them_x, 0.0, 11.0 * end], &sight, &none);
            let v = View { tick: t, moment: Moment::Rally, serving: false, me, ball, ball_vel: sight.ball_vel, flipped };
            hands.tick(&v, Some(&sight), 0, &choice.plan(), &mut pad);
            let out = pad.send();
            if out.buttons != 0 {
                pressed = Some((out, choice));
                break;
            }
        }
        let (out, choice) = pressed.expect("it presses");
        assert_eq!(out.buttons, choice.shot.button());
        // the stick leans the way the target lies: away from the opponent
        assert!(choice.target[0] * want > 0.0 && choice.aim[0] * want > 0.0, "{choice:?}");
        // through the screen: seen from the +z end, court +x is stick left
        let screen = if flipped { -want } else { want };
        assert!((out.lx as f32 - 128.0) * screen > 20.0, "{out:?} {choice:?}");
        // and the stick's along-court part points the way the ball goes (toward their end: stick up on screen)
        if choice.aim[1].abs() > 0.2 {
            assert_eq!(out.ly < 0x80, choice.aim[1] * end > 0.0, "{out:?} {choice:?}");
        }
    }
}

#[test]
fn no_ball_coming_no_choice() {
    let going = Sight { ball: [0.0, -1.0, -2.0], ball_vel: [0.0, 0.0, 0.3], bounce: None };
    let s = Situation {
        me: [0.0, 0.0, -11.5],
        them: [0.0, 0.0, 11.0],
        sight: &going,
        delay: 12,
        score: Score::default(),
        habits: &Habits::default(),
    };
    assert_eq!(Head::default().choose(&s), None);
}

