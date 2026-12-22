//! F112: the human-like computer player in doubles, headless against the stock computer players: each point starts
//! from the stock formation (server, server's partner at the net, receiver, receiver's partner), and only the
//! receiver sets up for and plays the serve. Needs the user's disc; skipped without. `DUMP=1` prints the spots.

use hst_play::play::bot_pad::{DoublesTick, headless_doubles, PadBots};
use hst_sim::bot::dials::{HumanBot, Level};
use hst_sim::bot::doubles::Role;
use hst_sim::bot::style::Style;
use hst_sim::bot::{Bot, Moment, View, VirtualPad, pad};

const TICKS: usize = 9000;
const CHARS: [usize; 4] = [6, 1, 3, 2];

/// The four roles of a point, in this order: server, server's partner, receiver, receiver's partner.
fn roles(t: &DoublesTick) -> [usize; 4] {
    let (s, r) = (t.server as usize, t.receiver as usize);
    [s, s ^ 2, r, r ^ 2]
}

/// `p` seen from the serving end with the server on the +x half: the serving team at −z.
fn formed(t: &DoublesTick, p: [f32; 3]) -> [f32; 2] {
    let srv = t.players[t.server as usize];
    let fz = if srv[2] < 0.0 { 1.0 } else { -1.0 };
    let fx = if srv[0] * fz >= 0.0 { fz } else { -fz };
    [p[0] * fx, p[2] * fz]
}

/// The ticks of every serve contact (the first shot of a point).
fn serves(ticks: &[DoublesTick]) -> Vec<usize> {
    (1..ticks.len()).filter(|&k| ticks[k].shots == 1 && ticks[k - 1].shots == 0).collect()
}

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    if v.is_empty() { f32::NAN } else { v[v.len() / 2] }
}

/// Each role's median spot (formed) at the serve contacts.
fn spots(ticks: &[DoublesTick]) -> [[f32; 2]; 4] {
    let at = serves(ticks);
    std::array::from_fn(|role| {
        let f = |c: usize| median(at.iter().map(|&k| formed(&ticks[k], ticks[k].players[roles(&ticks[k])[role]])[c]).collect());
        [f(0), f(1)]
    })
}

/// A person who only serves (two presses, as `Chaser` does) and otherwise leaves the pad alone: the match goes on
/// through their service games, and their bot partner has to play beside someone who stands still.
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

/// What a match shows of the bots' serves: per role its spots at the serve contacts (formed), and every serve where a
/// partner of the receiver or of the server pressed a button, ran more than `SET_UP` metres, or hit the ball before
/// the return.
#[derive(Default)]
struct Serves {
    spots: [Vec<[f32; 2]>; 4],
    /// Serves a bot partner sat out, and the ones it didn't (tick, player, what it did).
    sat_out: u32,
    wrong: Vec<(usize, usize, &'static str)>,
    /// The most a partner moved between the serve's contact and the return.
    most: f32,
}

/// A partner moving more than this (m) while the serve is on its way sets up for it.
const SET_UP: f32 = 1.0;

fn serves_of(t: &[DoublesTick], bots: &[usize]) -> Serves {
    let mut s = Serves::default();
    for k in serves(t) {
        let r = roles(&t[k]);
        for &b in bots {
            let role = r.iter().position(|&p| p == b).unwrap();
            s.spots[role].push(formed(&t[k], t[k].players[b]));
            if role != 1 && role != 3 {
                continue;
            }
            // from the serve's toss (the point's first serve tick) to the return, or the point's end
            let start = (0..k).rev().take_while(|&j| t[j].moment == Moment::Serve || t[j].shots == 0).last().unwrap_or(k);
            let end = (k..t.len()).find(|&j| t[j].shots >= 2 || t[j].moment == Moment::Between || t[j].points != t[k].points).unwrap_or(t.len());
            let ran = (k..end).map(|j| ((t[j].players[b][0] - t[k].players[b][0]).powi(2) + (t[j].players[b][2] - t[k].players[b][2]).powi(2)).sqrt()).fold(0.0, f32::max);
            s.most = s.most.max(ran);
            let pressed = (start..end).any(|j| t[j].pads[b].buttons != 0);
            let hit = (k..end).any(|j| t[j].hitter == b as i32 && t[j].shots >= 2);
            match () {
                _ if pressed => s.wrong.push((k, b, "pressed")),
                _ if hit => s.wrong.push((k, b, "hit")),
                _ if ran > SET_UP => {
                    if std::env::var_os("DUMP").is_some() {
                        for j in (k..end).step_by(6) {
                            println!("    {j} p{b} {:?} ball {:?} vel {:?} shots {} hitter {} moment {:?}", t[j].players[b], t[j].ball, t[j].ball_vel, t[j].shots, t[j].hitter, t[j].moment);
                        }
                    }
                    s.wrong.push((k, b, "ran"))
                }
                _ => s.sat_out += 1,
            }
        }
    }
    s
}

fn bot(seed: u64, style: Style) -> HumanBot {
    HumanBot::at(Level::Pro, seed).with_style(style)
}

#[test]
fn bot_doubles_partners_leave_the_serve_and_start_in_formation() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let iso = hst_data::fixture::ISO_PATH;
    let dump = std::env::var_os("DUMP").is_some();
    let stock = headless_doubles(iso, CHARS, PadBots::default(), [false; 4], TICKS);
    let want = spots(&stock);
    println!("stock: {} serves, spots (server, partner, receiver, partner) {want:?}", serves(&stock).len());
    // players 1 and 3 (seats 3P and 4P... seats 2 and 3 play players 1 and 3): two bots, then a bot beside an idle person
    let runs: [(&str, PadBots); 3] = [
        ("bot+bot all-court", PadBots::default().seat(2, bot(11, Style::AllCourt)).seat(3, bot(12, Style::AllCourt))),
        ("bot+bot net+base", PadBots::default().seat(2, bot(13, Style::NetRusher)).seat(3, bot(14, Style::Baseliner))),
        ("bot+idle person", PadBots::default().seat(2, bot(15, Style::AllCourt)).seat(3, IdleHuman::default())),
    ];
    for (name, bots) in runs {
        let mine: &[usize] = if name.contains("idle") { &[1] } else { &[1, 3] };
        // beside a person who stands still the points are short and the bot is rarely a partner: a longer match
        let t = headless_doubles(iso, CHARS, bots, [false; 4], if mine.len() == 1 { 2 * TICKS } else { TICKS });
        let s = serves_of(&t, mine);
        let got: Vec<Option<[f32; 2]>> = s.spots.iter().map(|v| (!v.is_empty()).then(|| [median(v.iter().map(|p| p[0]).collect()), median(v.iter().map(|p| p[1]).collect())])).collect();
        let off: Vec<Option<f32>> = got.iter().zip(want).map(|(g, w)| g.map(|g| ((g[0] - w[0]).powi(2) + (g[1] - w[1]).powi(2)).sqrt())).collect();
        println!("{name}: {} serves, points {:?}, spots {got:?}, off stock {off:?}, partner sat out {} serves, moved at most {:.2} m, wrong {:?}", serves(&t).len(), t.last().map(|t| (t.games, t.points)), s.sat_out, s.most, s.wrong);
        if dump {
            for k in serves(&t) {
                println!("  {k}: roles {:?} players {:?}", roles(&t[k]), t[k].players.map(|p| formed(&t[k], p)));
            }
        }
        assert!(s.wrong.is_empty(), "{name}: a partner went for the serve: {:?}", s.wrong);
        assert!(s.sat_out >= 3, "{name}: too few serves with a bot partner: {}", s.sat_out);
        for (role, o) in off.iter().enumerate() {
            if let Some(o) = o {
                assert!(*o < 1.5, "{name}: {:?} stands {o:.2} m off the stock spot", [Role::Server, Role::ServerPartner, Role::Receiver, Role::ReceiverPartner][role]);
            }
        }
    }
}
