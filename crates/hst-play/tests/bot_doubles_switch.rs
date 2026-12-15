//! F112b: human-like computer partners switch sides in a doubles rally, headless. The other team are human-like bots
//! that lob over a net player whenever they can (the stock computer players rarely lob one in), aimed over the net
//! player's head. On a lob over the net player that lands in, the back partner takes it, crossing to the other half
//! when it comes down there; the net player doesn't chase back for it too; and both stand on their own halves again
//! within a few of the team's shots. A partner pulled wide has the other step in toward the middle. Needs the user's
//! disc; skipped without. `DUMP=1` prints every lob.

use hst_play::play::bot_pad::{DoublesTick, PadBots, headless_doubles};
use hst_sim::bot::dials::{HumanBot, Level};
use hst_sim::bot::style::Style;
use hst_sim::bot::{Around, Bot, Moment, View, VirtualPad, pad};
use hst_sim::lines::{BASELINE, DOUBLES_SIDELINE, SINGLES_SIDELINE};

const TICKS: usize = 12000;
const CHARS: [usize; 4] = [6, 1, 3, 2];
/// The team the bots play on: players 1 and 3.
const TEAM: [usize; 2] = [1, 3];
const SHOTS: u16 = pad::CROSS | pad::CIRCLE | pad::SQUARE | pad::TRIANGLE;
/// A ball over the net player's head: higher than this (m) as it passes the net player.
const OVER: f32 = 2.8;
/// The team is up and back when its players are more than this far (m) apart along the court.
const UP_BACK: f32 = 4.0;
/// Both must be back on their own halves within this many of the team's shots after the lob.
const BACK_WITHIN: usize = 3;
/// Standing this far (m) over the centre line is being on that half.
const ON: f32 = 0.5;
/// The back partner met the ball this far (m) over the centre line on the net player's half: it crossed.
const CROSSED: f32 = 1.0;

/// An opponent that lobs over a net player whenever one stands at the net: a human-like bot whose every rally shot,
/// with the nearer opponent inside `NET` metres of the net, becomes a lob aimed deep over that opponent.
struct Lobber {
    bot: HumanBot,
    /// Ticks it keeps the stick on the lob's aim after the press.
    hold: u32,
    aim: [f32; 2],
}

impl Lobber {
    const NET: f32 = 6.0;
    const HOLD: u32 = 20;

    fn new(seed: u64) -> Lobber {
        Lobber { bot: HumanBot::at(Level::Pro, seed).with_style(Style::AllCourt), hold: 0, aim: [0.0; 2] }
    }
}

impl Bot for Lobber {
    fn tick(&mut self, v: &View, p: &mut VirtualPad) {
        self.tick_around(v, &Around { them: [-v.me[0], v.me[1], -v.me[2]], ..Default::default() }, p);
    }

    fn tick_around(&mut self, v: &View, a: &Around, p: &mut VirtualPad) {
        let before = *p;
        self.bot.tick_around(v, a, p);
        let pressed = { let mut copy = *p; copy.send().buttons & SHOTS != 0 };
        if v.moment == Moment::Rally && pressed && a.them[2].abs() < Self::NET {
            // deep over the net player's head: across at its x, up the court toward their baseline
            self.aim = [(a.them[0] / SINGLES_SIDELINE).clamp(-0.9, 0.9), -v.me[2].signum() * 0.4];
            self.hold = Self::HOLD;
            *p = before;
            p.press(pad::TRIANGLE);
        }
        if self.hold > 0 {
            self.hold -= 1;
            p.run(self.aim, v.flipped);
        }
    }
}

/// A person who only serves and otherwise leaves the pad alone: never switches, never goes back.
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

/// One ball the other team hits at the team in a rally: the tick of their contact, the tick it was done with, and the
/// team's player who hit it back (none: the point ended).
struct Incoming {
    from: usize,
    to: usize,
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

/// The tick the point of tick `k` started (its last serve tick).
fn point_start(t: &[DoublesTick], k: usize) -> usize {
    (0..=k).rev().find(|&j| t[j].moment == Moment::Serve).unwrap_or(0)
}

/// Each team player's own half (the sign of x) for the point: the side of its partner it stood on at the serve.
fn own_halves(t: &[DoublesTick], k: usize) -> [f32; 2] {
    let s = point_start(t, k);
    let [a, b] = TEAM.map(|p| t[s].players[p][0]);
    if a < b { [-1.0, 1.0] } else { [1.0, -1.0] }
}

/// Whether both team players stand on their own halves at tick `k`.
fn on_own(t: &[DoublesTick], k: usize, own: [f32; 2]) -> bool {
    (0..2).all(|i| t[k].players[TEAM[i]][0] * own[i] > ON)
}

/// The team's front (nearer the net) and back player at tick `k`, by index into `TEAM`, when it stands up and back.
fn up_back(t: &[DoublesTick], k: usize) -> Option<(usize, usize)> {
    let d = TEAM.map(|p| t[k].players[p][2].abs());
    let (f, b) = if d[0] < d[1] { (0, 1) } else { (1, 0) };
    (d[b] - d[f] > UP_BACK).then_some((f, b))
}

/// The tick ball `b` first bounced, if it did before it was done with.
fn bounce(t: &[DoublesTick], b: &Incoming) -> Option<usize> {
    (b.from + 1..b.to).find(|&j| t[j - 1].ball_vel[1] > 0.0 && t[j].ball_vel[1] <= 0.0)
}

/// Whether ball `b` came down in: met out of the air, or its first bounce inside the doubles court.
fn lands_in(t: &[DoublesTick], b: &Incoming) -> bool {
    match bounce(t, b) {
        Some(j) => t[j].ball[0].abs() <= DOUBLES_SIDELINE + 0.1 && t[j].ball[2].abs() <= BASELINE + 0.1,
        None => b.hit_by.is_some(),
    }
}

/// A lob over the team's net player: up and back at the other team's contact, the ball passes over the front player
/// higher than `OVER`, and comes down in.
fn over_net_player(t: &[DoublesTick], b: &Incoming) -> Option<(usize, usize)> {
    let (f, k) = up_back(t, b.from)?;
    let z = t[b.from].players[TEAM[f]][2];
    let passes = (b.from..b.to).find(|&j| t[j].ball[2] * z.signum() >= z.abs())?;
    (-t[passes].ball[1] > OVER && lands_in(t, b)).then_some((f, k))
}

/// What happened on one lob over the net player.
#[derive(Debug)]
struct Lob {
    at: usize,
    /// The back partner hit it back, and from well over on the net player's half.
    back_took: bool,
    crossed: bool,
    /// The net player pressed a shot, hit it, or ran back more than 3 m toward its baseline for it.
    net_chased: bool,
    /// The team's shots after the lob until both stood on their own halves at the other team's contact (`None`: not
    /// within `BACK_WITHIN`).
    back_after: Option<usize>,
    /// The point ended before `BACK_WITHIN` more shots with them not back yet.
    cut_short: bool,
}

fn lob(t: &[DoublesTick], balls: &[Incoming], i: usize, f: usize, k: usize) -> Lob {
    let b = &balls[i];
    let own = own_halves(t, b.from);
    let (front, back) = (TEAM[f], TEAM[k]);
    let back_took = b.hit_by == Some(back);
    let crossed = back_took && t[b.to].players[back][0] * own[k] < -CROSSED;
    let pressed = (b.from..b.to).any(|j| t[j].pads[front].buttons & SHOTS != 0);
    let ran = t[b.to].players[front][2].abs() - t[b.from].players[front][2].abs() > 3.0;
    let net_chased = pressed || ran || b.hit_by == Some(front);
    // the team's later balls in the same point: at each of the other team's contacts, are both on their own halves?
    let point = point_start(t, b.from);
    let later: Vec<&Incoming> = balls[i + 1..].iter().take_while(|n| point_start(t, n.from) == point).take(BACK_WITHIN).collect();
    let back_after = later.iter().position(|n| on_own(t, n.from, own)).map(|n| n + 1);
    Lob { at: b.from, back_took, crossed, net_chased, back_after, cut_short: back_after.is_none() && later.len() < BACK_WITHIN }
}

/// Balls the team meets wide (past the singles sideline): the other partner's median distance from the centre line at
/// that contact, and at the team's other contacts.
fn wide_cover(t: &[DoublesTick], balls: &[Incoming]) -> (usize, f32, f32) {
    let (mut wide, mut rest) = (Vec::new(), Vec::new());
    for b in balls {
        let Some(h) = b.hit_by else { continue };
        let other = TEAM[usize::from(TEAM[0] == h)];
        let x = t[b.to].players[other][0].abs();
        if t[b.to].players[h][0].abs() > SINGLES_SIDELINE { wide.push(x) } else { rest.push(x) }
    }
    (wide.len(), median(wide), median(rest))
}

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    if v.is_empty() { f32::NAN } else { v[v.len() / 2] }
}

fn bot(seed: u64, style: Style) -> HumanBot {
    HumanBot::at(Level::Pro, seed).with_style(style)
}

#[test]
fn bot_doubles_switch_partners_cross_for_a_lob_and_go_back() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let iso = hst_data::fixture::ISO_PATH;
    let dump = std::env::var_os("DUMP").is_some();
    // seats 0 and 1 play players 0 and 2 (the lobbers), seats 2 and 3 players 1 and 3: a net rusher stands at the net
    let runs: [(&str, PadBots); 3] = [
        ("net+base", PadBots::default().seat(0, Lobber::new(11)).seat(1, Lobber::new(12)).seat(2, bot(31, Style::NetRusher)).seat(3, bot(32, Style::Baseliner))),
        ("net+all-court", PadBots::default().seat(0, Lobber::new(13)).seat(1, Lobber::new(14)).seat(2, bot(33, Style::NetRusher)).seat(3, bot(34, Style::AllCourt))),
        // the same rules beside a person who stands where the point put it
        ("base+idle person", PadBots::default().seat(0, Lobber::new(15)).seat(1, Lobber::new(16)).seat(2, bot(37, Style::Baseliner)).seat(3, IdleHuman::default())),
    ];
    let mut lobs = Vec::new();
    for (name, bots) in runs {
        let t = headless_doubles(iso, CHARS, bots, [false; 4], TICKS);
        let balls = incoming(&t);
        let found: Vec<Lob> = (0..balls.len()).filter_map(|i| over_net_player(&t, &balls[i]).map(|(f, k)| lob(&t, &balls, i, f, k))).collect();
        let (n_wide, wide_x, rest_x) = wide_cover(&t, &balls);
        let count = |f: &dyn Fn(&Lob) -> bool| found.iter().filter(|l| f(l)).count();
        println!(
            "{name}: {} balls at the team, {} lobs over the net player: back took {}, crossed {}, net player chased {}, back on own halves within {BACK_WITHIN} shots {} (after 1/2/3: {}/{}/{}), point over first {}; {n_wide} balls met wide: partner |x| {wide_x:.2} (else {rest_x:.2})",
            balls.len(),
            found.len(),
            count(&|l| l.back_took),
            count(&|l| l.crossed),
            count(&|l| l.net_chased),
            count(&|l| l.back_after.is_some()),
            count(&|l| l.back_after == Some(1)),
            count(&|l| l.back_after == Some(2)),
            count(&|l| l.back_after == Some(3)),
            count(&|l| l.cut_short),
        );
        if dump {
            for l in &found {
                let b = balls.iter().find(|b| b.from == l.at).unwrap();
                let p = |k: usize| TEAM.map(|q| [t[k].players[q][0], t[k].players[q][2]]);
                println!("  [{name}] {l:?} own {:?} hit by {:?} team at {:?} -> {:?} ball {:?} bounce {:?}", own_halves(&t, b.from), b.hit_by, p(b.from), p(b.to), t[b.to].ball, bounce(&t, b).map(|j| (j - b.from, t[j].ball)));
            }
        }
        lobs.extend(found);
    }
    // a partner pulled wide: against the stock computer players, who play wide more than they lob
    let t = headless_doubles(iso, CHARS, PadBots::default().seat(2, bot(35, Style::NetRusher)).seat(3, bot(36, Style::Baseliner)), [false; 4], TICKS);
    let (n_wide, wide_x, rest_x) = wide_cover(&t, &incoming(&t));
    println!("stock opponents: {n_wide} balls met wide: partner |x| {wide_x:.2} (else {rest_x:.2})");
    assert!(n_wide >= 3, "too few balls met wide: {n_wide}");
    assert!(wide_x < rest_x - 1.0, "the partner didn't step in toward the middle: |x| {wide_x:.2} at wide balls, {rest_x:.2} else");
    let crossed: Vec<&Lob> = lobs.iter().filter(|l| l.crossed).collect();
    assert!(crossed.len() >= 3, "the back partner crossed to take too few lobs over the net player: {lobs:?}");
    assert!(lobs.iter().all(|l| !l.net_chased), "the net player chased back: {:?}", lobs.iter().filter(|l| l.net_chased).collect::<Vec<_>>());
    assert!(crossed.iter().any(|l| l.back_after.is_some()), "no switch was seen going back before its point ended: {crossed:?}");
    let late: Vec<&&Lob> = crossed.iter().filter(|l| l.back_after.is_none() && !l.cut_short).collect();
    assert!(late.is_empty(), "not back on their own halves within {BACK_WITHIN} shots: {late:?}");
}
