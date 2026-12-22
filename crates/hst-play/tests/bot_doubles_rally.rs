//! F112a: human-like computer partners share the court in a doubles rally, headless against the stock computer
//! players. For every ball the opponents hit at a team with two players in it, at most one of them goes for it (presses
//! a shot, or runs in on where the team meets the ball), and where each stands as the opponents hit stays near where
//! the stock computer players stand. Also with a bot beside a person who only serves. Needs the user's disc; skipped
//! without. `DUMP=1` prints every ball both went for.

use hst_play::play::bot_pad::{DoublesTick, PadBots, headless_doubles};
use hst_sim::bot::dials::{HumanBot, Level};
use hst_sim::bot::style::Style;
use hst_sim::bot::{Bot, Moment, View, VirtualPad, pad};

const TICKS: usize = 12000;
const CHARS: [usize; 4] = [6, 1, 3, 2];
/// The team the bots play on: players 1 and 3.
const TEAM: [usize; 2] = [1, 3];

/// A person who only serves and otherwise leaves the pad alone.
#[derive(Default)]
struct IdleHuman {
    tossed: Option<u32>,
}

impl Bot for IdleHuman {
    fn tick(&mut self, v: &View, p: &mut VirtualPad) {
        p.centre();
        if v.moment == Moment::Serve && v.serving {
            if self.tossed.is_none_or(|t| v.tick.wrapping_sub(t) >= 30) && p.press(pad::CROSS) {
                self.tossed = Some(v.tick);
            }
        } else {
            self.tossed = None;
        }
    }
}

/// One ball the opponents hit at the team in a rally (the serve's return on): the tick of their contact and the tick
/// the ball was done with (the team's contact, or the point's end).
struct Incoming {
    from: usize,
    to: usize,
    /// The team's player who hit it back (none: the point ended).
    hit_by: Option<usize>,
}

fn incoming(t: &[DoublesTick]) -> Vec<Incoming> {
    let mut out = Vec::new();
    for k in 1..t.len() {
        let hit = t[k].shots > t[k - 1].shots && t[k].shots >= 2;
        if !(hit && t[k].hitter >= 0 && !TEAM.contains(&(t[k].hitter as usize))) {
            continue;
        }
        let end = (k + 1..t.len()).find(|&j| t[j].shots != t[j - 1].shots || t[j].moment != Moment::Rally || t[j].points != t[k].points);
        let Some(to) = end else { break };
        let hit_by = (t[to].shots > t[to - 1].shots && t[to].moment == Moment::Rally).then_some(t[to].hitter as usize).filter(|h| TEAM.contains(h));
        out.push(Incoming { from: k, to, hit_by });
    }
    out
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Whether team player `p` went for ball `b`: pressed a shot, or ran in to where the ball was met (or ended up) from
/// more than `FAR` metres off to within `NEAR` of it.
fn went_for(t: &[DoublesTick], b: &Incoming, p: usize, pressed: bool) -> bool {
    const FAR: f32 = 3.0;
    const NEAR: f32 = 1.5;
    let spot = t[b.to].ball;
    let pressed = pressed && (b.from..b.to).any(|j| t[j].pads[p].buttons != 0);
    let ran = dist(t[b.from].players[p], spot) > FAR && dist(t[b.to].players[p], spot) < NEAR;
    pressed || ran
}

/// The team's players at an opponent's contact, seen from the team's end (its baseline at +z), the one nearer the net
/// first: x, z each.
fn spots(t: &[DoublesTick], k: usize) -> [[f32; 2]; 2] {
    let f = if t[k].players[TEAM[0]][2] + t[k].players[TEAM[1]][2] < 0.0 { -1.0 } else { 1.0 };
    let mut s = TEAM.map(|p| [t[k].players[p][0] * f, t[k].players[p][2] * f]);
    s.sort_by(|a, b| a[1].total_cmp(&b[1]));
    s
}

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    if v.is_empty() { f32::NAN } else { v[v.len() / 2] }
}

/// The team's shape as the opponents hit, by formation: one up and one back (`UP_BACK`: the two more than this far
/// apart along the court) or side by side; per shape how often and each place's median (|x|, z) for the front and the
/// back player.
const UP_BACK: f32 = 4.0;

/// Fewest contacts in one shape for its median spot to count.
const SAMPLES: usize = 10;

#[derive(Debug, Default)]
struct Shape {
    n: [usize; 2],
    front: [Vec<[f32; 2]>; 2],
    back: [Vec<[f32; 2]>; 2],
}

impl Shape {
    fn of(t: &[DoublesTick], balls: &[Incoming]) -> Shape {
        let mut s = Shape::default();
        for b in balls {
            let [f, k] = spots(t, b.from);
            let shape = usize::from(k[1] - f[1] > UP_BACK);
            s.n[shape] += 1;
            s.front[shape].push([f[0].abs(), f[1]]);
            s.back[shape].push([k[0].abs(), k[1]]);
        }
        s
    }

    fn medians(&self) -> [[Option<[f32; 2]>; 2]; 2] {
        let m = |v: &Vec<[f32; 2]>| (!v.is_empty()).then(|| [median(v.iter().map(|p| p[0]).collect()), median(v.iter().map(|p| p[1]).collect())]);
        [[m(&self.front[0]), m(&self.back[0])], [m(&self.front[1]), m(&self.back[1])]]
    }
}

fn bot(seed: u64, style: Style) -> HumanBot {
    HumanBot::at(Level::Pro, seed).with_style(style)
}

#[test]
fn bot_doubles_rally_partners_share_the_court() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let iso = hst_data::fixture::ISO_PATH;
    let dump = std::env::var_os("DUMP").is_some();
    let stock = headless_doubles(iso, CHARS, PadBots::default(), [false; 4], TICKS);
    let stock_balls = incoming(&stock);
    let stock_shape = Shape::of(&stock, &stock_balls);
    let want = stock_shape.medians();
    let both_stock = stock_balls.iter().filter(|b| TEAM.iter().all(|&p| went_for(&stock, b, p, false))).count();
    println!("stock: {} balls at the team, both ran in on {both_stock}; shapes (side by side, up and back) {:?}; spots [side by side, up and back] x [front, back] (|x|, z): {want:?}", stock_balls.len(), stock_shape.n);
    // seats 2 and 3 play players 1 and 3
    let runs: [(&str, PadBots); 3] = [
        ("bot+bot all-court", PadBots::default().seat(2, bot(21, Style::AllCourt)).seat(3, bot(22, Style::AllCourt))),
        ("bot+bot net+base", PadBots::default().seat(2, bot(23, Style::NetRusher)).seat(3, bot(24, Style::Baseliner))),
        ("bot+idle person", PadBots::default().seat(2, bot(25, Style::AllCourt)).seat(3, IdleHuman::default())),
    ];
    for (name, bots) in runs {
        let idle = name.contains("idle");
        let t = headless_doubles(iso, CHARS, bots, [false; 4], TICKS);
        let balls = incoming(&t);
        let both: Vec<usize> = balls.iter().filter(|b| TEAM.iter().all(|&p| went_for(&t, b, p, true))).map(|b| b.from).collect();
        let returned = balls.iter().filter(|b| b.hit_by.is_some()).count();
        let shape = Shape::of(&t, &balls);
        let got = shape.medians();
        let mut off = Vec::new();
        // a shape compared only where both took it often enough for a median to mean something
        for k in 0..2 {
            if shape.n[k] < SAMPLES || stock_shape.n[k] < SAMPLES {
                continue;
            }
            for (g, w) in got[k].iter().zip(&want[k]) {
                if let (Some(g), Some(w)) = (g, w) {
                    off.push(((g[0] - w[0]).powi(2) + (g[1] - w[1]).powi(2)).sqrt());
                }
            }
        }
        println!(
            "{name}: {} balls at the team, {returned} hit back, both went for {} {both:?}; shapes (side by side, up and back) {:?}; spots {got:?}; off stock {off:.2?}",
            balls.len(),
            both.len(),
            shape.n
        );
        if dump {
            for &k in &both {
                let b = balls.iter().find(|b| b.from == k).unwrap();
                let presses = |p: usize| (b.from..b.to).filter(|&j| t[j].pads[p].buttons != 0).map(|j| (j, t[j].players[p], t[j].ball)).collect::<Vec<_>>();
                println!(" ball {k}..{} hit by {:?} spot {:?}: p1 {:?} ran {} | p3 {:?} ran {}", b.to, b.hit_by, t[b.to].ball, presses(1), went_for(&t, b, 1, false), presses(3), went_for(&t, b, 3, false));
            }
        }
        assert!(balls.len() >= 20, "{name}: too few rally balls at the team: {}", balls.len());
        assert!(both.is_empty(), "{name}: both partners went for {} balls: {both:?}", both.len());
        assert!(!off.is_empty() && off.iter().all(|o| *o < 1.5), "{name}: spots off stock {off:?}");
        if idle {
            // the person stands where it was put; only the bot's own spot is compared, above, with it
            continue;
        }
    }
}
