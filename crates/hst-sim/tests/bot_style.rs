//! F112: the human-like computer player's playstyles: home spots, phases, the memory's nudge, the pick from a
//! character, and that the bot heads home and holds there until its eyes have a read.

use hst_sim::bot::dials::{HumanBot, Level};
use hst_sim::bot::style::{self, NUDGE, Phase, Style};
use hst_sim::bot::{Around, Bot, Moment, View, VirtualPad};
use hst_sim::lines::{BASELINE, SERVICE_LINE, SINGLES_SIDELINE};

#[test]
fn a_centred_opponent_puts_home_on_the_centre_line_at_the_styles_depth() {
    for st in Style::ALL {
        for ph in [Phase::Rally, Phase::AtNet] {
            let h = style::home(st, ph, 1.0, [0.0, -BASELINE]);
            assert!(h[0].abs() < 1e-4, "{st:?} {ph:?}: {h:?}");
            assert_eq!(h[1], st.depth(ph));
            // the other half mirrors it
            assert_eq!(style::home(st, ph, -1.0, [0.0, BASELINE]), [0.0, -h[1]].map(|v| v + 0.0));
        }
    }
}

#[test]
fn home_halves_the_angle_of_the_opponents_widest_shots() {
    // the opponent hitting from the far right: the line halving the angle to the two corners of the bot's baseline
    let them = [3.0, -BASELINE];
    let h = style::home(Style::Baseliner, Phase::Rally, 1.0, them);
    let ang = |p: [f32; 2]| (p[0] - them[0]).atan2(p[1] - them[1]);
    let (a, b) = (ang([-SINGLES_SIDELINE, BASELINE]), ang([SINGLES_SIDELINE, BASELINE]));
    assert!((ang(h) - (a + b) / 2.0).abs() < 1e-4, "{h:?}");
    // mirrored opponent, mirrored spot
    let m = style::home(Style::Baseliner, Phase::Rally, 1.0, [-3.0, -BASELINE]);
    assert!((m[0] + h[0]).abs() < 1e-4);
    // at the net it covers the sharp passing shots: the sidelines at the service line, so it sits nearer the
    // opponent's side of the centre than from the back
    let n = style::home(Style::NetRusher, Phase::AtNet, 1.0, them);
    assert!(n[1] == Style::NET && n[0] > h[0], "{n:?} {h:?}");
}

#[test]
fn the_return_spot_covers_the_box_it_is_served_into() {
    // served from the right of the far centre mark: cross-court, into the box at the bot's x < 0
    let h = style::home(Style::AllCourt, Phase::Returning, 1.0, [0.7, -BASELINE]);
    assert!(h[0] < -1.0 && h[0] > -SINGLES_SIDELINE, "{h:?}");
    let m = style::home(Style::AllCourt, Phase::Returning, 1.0, [-0.7, -BASELINE]);
    assert!((m[0] + h[0]).abs() < 1e-4);
}

#[test]
fn styles_stand_at_their_own_depths() {
    let d = |s: Style, p| s.depth(p);
    assert!(d(Style::Counterpuncher, Phase::Rally) > d(Style::Baseliner, Phase::Rally));
    assert!(d(Style::Baseliner, Phase::Rally) > d(Style::AllCourt, Phase::Rally));
    assert!(d(Style::AllCourt, Phase::Rally) > BASELINE);
    assert!(d(Style::NetRusher, Phase::Serving) < BASELINE - 1.0);
    for s in Style::ALL {
        assert!(d(s, Phase::AtNet) < SERVICE_LINE);
    }
}

#[test]
fn who_comes_in_after_which_ball() {
    use Phase::*;
    // the serve: only the serve-and-volleyer follows it
    assert_eq!(Style::NetRusher.after_shot(Rally, BASELINE, true), Serving);
    for s in [Style::Baseliner, Style::AllCourt, Style::Counterpuncher] {
        assert_eq!(s.after_shot(Rally, BASELINE, true), Rally);
    }
    // a ball met two and a half metres inside the baseline: only the net rusher comes in
    let mid = BASELINE - 2.5;
    assert_eq!(Style::NetRusher.after_shot(Rally, mid, false), AtNet);
    for s in [Style::AllCourt, Style::Baseliner, Style::Counterpuncher] {
        assert_eq!(s.after_shot(Rally, mid, false), Rally);
    }
    // drawn inside the service line the all-court player comes in, the baseliner only on a short ball, the
    // counterpuncher never
    assert_eq!(Style::AllCourt.after_shot(Rally, SERVICE_LINE - 0.5, false), AtNet);
    assert_eq!(Style::Baseliner.after_shot(Rally, SERVICE_LINE - 0.5, false), Rally);
    assert_eq!(Style::Baseliner.after_shot(Rally, SERVICE_LINE - 2.0, false), AtNet);
    assert_eq!(Style::Counterpuncher.after_shot(Rally, SERVICE_LINE - 2.0, false), Rally);
    assert_eq!(Style::Counterpuncher.after_shot(AtNet, SERVICE_LINE - 1.0, false), Rally);
    // a volley keeps it at the net; a lob that sent it back to its baseline ends that
    assert_eq!(Style::AllCourt.after_shot(AtNet, Style::NET, false), AtNet);
    assert_eq!(Style::NetRusher.after_shot(AtNet, BASELINE, false), Rally);
    // its first volley after the serve keeps the serve-and-volleyer coming
    assert_eq!(Style::NetRusher.after_shot(Serving, BASELINE - 2.5, false), AtNet);
}

#[test]
fn memory_only_nudges_the_spot() {
    let h = [0.5, 12.0];
    assert_eq!(style::nudged(h, None), h);
    assert_eq!(style::nudged(h, Some(0.2)), [0.7, 12.0]);
    assert_eq!(style::nudged(h, Some(9.0)), [0.5 + NUDGE, 12.0]);
    assert_eq!(style::nudged(h, Some(-9.0)), [0.5 - NUDGE, 12.0]);
}

#[test]
fn each_character_gets_a_style() {
    assert_eq!(Style::pick(0, [3; 5]), Style::AllCourt);
    assert_eq!(Style::pick(1, [3, 4, 2, 3, 3]), Style::Baseliner);
    assert_eq!(Style::pick(1, [3, 3, 2, 3, 5]), Style::Counterpuncher);
    assert_eq!(Style::pick(2, [3; 5]), Style::NetRusher);
    assert_eq!(Style::pick(3, [5, 3, 3, 4, 2]), Style::NetRusher);
    for s in Style::ALL {
        assert_eq!(Style::from_word(s.word()), Some(s));
    }
}

fn view(me: [f32; 3], ball: [f32; 3], vel: [f32; 3], tick: u32) -> View {
    View { tick, moment: Moment::Rally, serving: false, me, ball, ball_vel: vel, flipped: false }
}

/// The bot's stick over `ticks` ticks with the ball doing `ball(t)`, and where it means to stand at the end.
fn drive(bot: &mut HumanBot, me: [f32; 3], ball: impl Fn(u32) -> ([f32; 3], [f32; 3]), them: [f32; 3], ticks: u32) -> (Vec<(u8, u8)>, Option<[f32; 2]>) {
    let mut pad = VirtualPad::default();
    let sticks = (0..ticks)
        .map(|t| {
            let (b, v) = ball(t);
            bot.tick_around(&view(me, b, v, t), &Around { them, score: Default::default() }, &mut pad);
            let s = pad.send();
            (s.lx, s.ly)
        })
        .collect();
    (sticks, bot.stance().map(|s| s.0))
}

#[test]
fn off_its_spot_with_no_ball_coming_it_heads_home() {
    let mut bot = HumanBot::at(Level::Ace, 3).with_style(Style::Baseliner);
    // the ball on its way to the opponent; the bot stands left of its home, on its baseline
    let me = [-3.0, 0.0, BASELINE];
    let (sticks, home) = drive(&mut bot, me, |t| ([0.0, -1.0, 2.0 - 0.3 * t as f32], [0.0, 0.0, -0.3]), [0.0, 0.0, -BASELINE], 20);
    let home = home.unwrap();
    assert_eq!(home, [0.0, Style::Baseliner.depth(Phase::Rally)]);
    let (lx, _) = *sticks.last().unwrap();
    assert!(lx > 0x80, "it pushes toward its home (+x): {sticks:?}");
}

#[test]
fn a_toss_on_the_far_side_is_no_read() {
    // the opponent's ball rising slowly over their own half (a toss drifting a little its way): the bot holds
    // its home spot and does not run for it
    let mut bot = HumanBot::at(Level::Ace, 4).with_style(Style::AllCourt);
    let home = style::home(Style::AllCourt, Phase::Rally, 1.0, [0.0, -BASELINE]);
    let me = [home[0], 0.0, home[1]];
    let (sticks, _) = drive(&mut bot, me, |t| ([2.0, -1.0 - 0.02 * t as f32, -BASELINE], [0.0, -0.02, 0.01]), [2.0, 0.0, -BASELINE], 30);
    assert!(sticks.iter().all(|&(x, y)| x == 0x80 && y == 0x80), "{sticks:?}");
}
