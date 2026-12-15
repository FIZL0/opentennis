//! Pad bots in the match (`hst_sim::bot`): a seat played by a bot that works a pad instead of a person. Each fixed
//! tick, before the input source reads the seats, `drive` shows every pad bot its `View` of the match and puts the
//! pad it sent into its seat as a local pad (`Pads::slots`), latched presses included; from there it goes the way a
//! person's pad goes (`tick_input`, `control`). The seat counts as human, so `control` plays its player from the pad
//! like any human's; nothing here touches a player or the ball.
//!
//! With no `PadBots` resource nothing runs: the stock match is untouched. `HST_PAD_BOT=2` (seat numbers 1..4,
//! comma-separated) puts the test bot (`Chaser`) in those seats, to try it.
//!
//! F71f: `--human-cpu 2:pro:7,3:club` (seat 1..4, a level, `hst_sim::bot::dials::Level`, and optionally the bot's
//! seed) seats the human-like computer player (`HumanBot`) in those seats; the character select's Human-like CPU
//! choice passes it, with a seed from the menu's dice so a recorded session plays back the same.

use super::{Game, Pads, Phase, tick_input};
use bevy::prelude::*;
use hst_sim::bot::dials::{HumanBot, Level};
use hst_sim::bot::doubles::{Doubles, Role};
use hst_sim::bot::head::Score;
use hst_sim::bot::style::Style;
use hst_sim::bot::{Around, Bot, Chaser, Moment, View, VirtualPad};
use hst_sim::replay::Pad;

/// The seats (1P..4P) a pad bot plays, each with the pad it holds.
#[derive(Resource, Default)]
pub struct PadBots {
    seats: [Option<(Box<dyn Bot>, VirtualPad)>; 4],
    tick: u32,
    /// The pads sent last tick, seats 1P..4P (idle for seats with no bot).
    sent: [Option<Pad>; 4],
}

impl PadBots {
    /// Seat `s` (0 = 1P) played by `bot`.
    pub fn seat(mut self, s: usize, bot: impl Bot + 'static) -> Self {
        self.seats[s] = Some((Box::new(bot), VirtualPad::default()));
        self
    }

    /// The pad seat `s`'s bot sent this tick.
    pub fn sent(&self, s: usize) -> Option<Pad> {
        self.sent[s]
    }

    /// `HST_PAD_BOT`'s seats (1-based, comma-separated) with the test bot.
    fn from_env() -> Option<Self> {
        let v = std::env::var("HST_PAD_BOT").ok()?;
        let seats: Vec<usize> = v.split(',').filter_map(|s| s.trim().parse::<usize>().ok()).filter(|s| (1..=4).contains(s)).collect();
        (!seats.is_empty()).then(|| seats.into_iter().fold(PadBots::default(), |b, s| b.seat(s - 1, Chaser::default())))
    }
}

/// A human-like computer player's seat (0 = 1P), level and seed (`None`: drawn at the match's start).
pub type HumanCpu = (usize, Level, Option<u64>);

/// `--human-cpu`'s value: each `seat:level[:seed]` (seat 1..4); bad entries are skipped.
pub fn human_cpus(v: &str) -> Vec<HumanCpu> {
    v.split(',')
        .filter_map(|e| {
            let mut p = e.split(':');
            let s = p.next()?.trim().parse::<usize>().ok().filter(|s| (1..=4).contains(s))?;
            let l = Level::from_word(p.next()?)?;
            Some((s - 1, l, p.next().and_then(|n| n.trim().parse().ok())))
        })
        .collect()
}

/// `--human-cpu`'s value for `seats`, the inverse of `human_cpus`.
pub fn human_cpu_flag(seats: &[HumanCpu]) -> String {
    let one = |&(s, l, seed): &HumanCpu| match seed {
        Some(n) => format!("{}:{}:{n}", s + 1, l.word()),
        None => format!("{}:{}", s + 1, l.word()),
    };
    seats.iter().map(one).collect::<Vec<_>>().join(",")
}

/// The human-like computer players among a match's flags (`--human-cpu`); a seat with no seed of its own draws
/// from `seed`.
/// F112: the playstyles in a `--human-cpu` value: any style word after an entry's level (`2:pro:42:net`, `3:ace:base`),
/// by seat (0-based). A seat with none plays all-court.
pub fn human_cpu_styles(v: &str) -> Vec<(usize, Style)> {
    v.split(',')
        .filter_map(|e| {
            let mut p = e.split(':');
            let s = p.next()?.trim().parse::<usize>().ok().filter(|s| (1..=4).contains(s))?;
            p.next()?;
            p.find_map(Style::from_word).map(|st| (s - 1, st))
        })
        .collect()
}

/// F112: `flag` (a `--human-cpu` value) with each seat's style in `styles` after its entry.
pub fn with_styles(flag: &str, styles: &[(usize, Style)]) -> String {
    let one = |e: &str| {
        let seat = e.split(':').next().and_then(|s| s.trim().parse::<usize>().ok());
        match styles.iter().find(|(s, _)| Some(s + 1) == seat) {
            Some((_, st)) => format!("{e}:{}", st.word()),
            None => e.to_string(),
        }
    };
    flag.split(',').map(one).collect::<Vec<_>>().join(",")
}

fn from_flags(flags: &[String], seed: u64) -> Option<PadBots> {
    let i = flags.iter().position(|f| f == "--human-cpu")?;
    let seats = human_cpus(flags.get(i + 1)?);
    let styles = human_cpu_styles(flags.get(i + 1)?);
    let style = |s: usize| styles.iter().find(|(q, _)| *q == s).map_or(Style::AllCourt, |(_, st)| *st);
    (!seats.is_empty()).then(|| {
        seats.into_iter().fold(PadBots::default(), |b, (s, l, own)| {
            b.seat(s, HumanBot::at(l, own.unwrap_or(seed ^ (s as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))).with_style(style(s)))
        })
    })
}

/// What else player `i` knows: the opponent nearer the ball and the score, its side's first.
fn around(g: &Game, i: usize) -> Around {
    let ball = g.flight.ball.pos;
    let far = |k: &usize| {
        let p = g.players[*k].pos;
        (p[0] - ball[0]).powi(2) + (p[2] - ball[2]).powi(2)
    };
    let them = (0..g.players.len()).filter(|k| k % 2 != i % 2).min_by(|a, b| far(a).total_cmp(&far(b))).map_or([0.0; 3], |k| g.players[k].pos);
    let (me, op) = (i % 2, 1 - i % 2);
    let at = |k: usize| g.score.points[k].clamp(0, 9) as u8;
    let won = |k: usize| g.score.games[k].clamp(0, 99) as u8;
    let score = Score { points: [at(me), at(op)], games: [won(me), won(op)], serving: g.score.server.rem_euclid(2) as usize == me };
    let doubles = (g.players.len() == 4).then(|| {
        let (srv, rcv) = (g.score.server.rem_euclid(4) as usize, g.score.receiver.rem_euclid(4) as usize);
        Doubles { role: Role::of(i, srv, rcv), server: g.players[srv].pos, partner: g.players[i ^ 2].pos }
    });
    Around { them, score, doubles }
}

/// The player seat `s` plays among `n` (the inverse of `Pads::slot_of`'s seating, which is its own inverse).
fn player_of(s: usize, n: usize) -> usize {
    if n == 4 { [0, 2, 1, 3][s] } else { s }
}

/// What player `i` sees this tick.
fn view(g: &Game, i: usize, tick: u32) -> View {
    let moment = match g.phase {
        Phase::Serve => Moment::Serve,
        Phase::Rally if super::serve_swinging(g) => Moment::Serve,
        Phase::Rally => Moment::Rally,
        Phase::Post | Phase::ChangeEnds(_) => Moment::Between,
    };
    View {
        tick,
        moment,
        serving: g.score.server == i as i32,
        me: g.players[i].pos,
        ball: g.flight.ball.pos,
        ball_vel: g.flight.ball.vel,
        flipped: super::own_camera::flipped(g, i),
    }
}

/// Every pad bot looks and sends its pad into its seat; the seat is human from here on.
fn drive(bots: Option<ResMut<PadBots>>, g: Option<Res<Game>>, mut pads: ResMut<Pads>) {
    let (Some(mut bots), Some(g)) = (bots, g) else { return };
    let bots = &mut *bots;
    let n = g.players.len();
    let connected = pads.connected;
    let seats = pads.seats.get_or_insert_with(|| std::array::from_fn(|s| s == 0 || connected > s));
    for (s, seat) in bots.seats.iter().enumerate() {
        seats[s] |= seat.is_some() && player_of(s, n) < n;
    }
    for s in 0..4 {
        let Some((bot, pad)) = bots.seats[s].as_mut() else { continue };
        let i = player_of(s, n);
        if i >= n {
            continue;
        }
        let last = bots.sent[s].unwrap_or(tick_input::IDLE);
        bot.tick_around(&view(&g, i, bots.tick), &around(&g, i), pad);
        let out = pad.send();
        bots.sent[s] = Some(out);
        // as a local pad, its press latched: the input source sends it the way it sends a person's
        pads.slots[s] = tick_input::decode(out, last);
    }
    bots.tick = bots.tick.wrapping_add(1);
}

fn from_env(mut commands: Commands, flags: Option<Res<super::save_game::StartFlags>>) {
    // a fresh draw for each match: the bots' own seed, never the sim's RNG
    let seed = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    if let Some(b) = flags.and_then(|f| from_flags(&f.0, seed)).or_else(PadBots::from_env) {
        commands.insert_resource(b);
    }
}

pub fn plugin(app: &mut App) {
    // FixedPreUpdate: before every fixed tick's input source and after the frame's device reads
    app.add_systems(Startup, from_env).add_systems(FixedPreUpdate, drive.run_if(resource_exists::<PadBots>));
}

/// One tick of a headless pad-bot match (`headless`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    /// The pad the bot sent.
    pub pad: Pad,
    pub moment: Moment,
    /// The bot's player and the ball.
    pub me: [f32; 3],
    pub ball: [f32; 3],
    /// Who struck the ball last (player index, −1 none yet).
    pub hitter: i32,
    pub points: [i32; 2],
    pub games: [i32; 2],
    /// F112: the opponent (1P), and where the bot means to stand between shots and the phase it is for.
    pub them: [f32; 3],
    pub stance: Option<([f32; 2], hst_sim::bot::style::Phase)>,
}

/// A headless singles match on the user's disc (`iso`): 1P the stock computer player, 2P `bot` through its pad;
/// `ticks` fixed ticks, one `Tick` each. For the end-to-end test (`tests/bot_pad.rs`).
pub fn headless(iso: &str, chars: [usize; 2], player: impl Bot + 'static, ticks: usize) -> Vec<Tick> {
    headless_with(iso, chars, PadBots::default().seat(1, player), ticks)
}

/// F112: the same match with the stock computer player on both sides (2P's `Tick`s: its moves, an idle pad), to
/// compare a pad bot's running with.
pub fn headless_stock(iso: &str, chars: [usize; 2], ticks: usize) -> Vec<Tick> {
    headless_with(iso, chars, PadBots::default(), ticks)
}

fn headless_with(iso: &str, chars: [usize; 2], bots: PadBots, ticks: usize) -> Vec<Tick> {
    let mut app = match_app(iso, &chars, bots, [false; 4]);
    (0..ticks)
        .map(|_| {
            app.world_mut().run_schedule(FixedUpdate);
            let (g, b) = (app.world().resource::<Game>(), app.world().resource::<PadBots>());
            Tick {
                pad: b.sent(1).unwrap_or(tick_input::IDLE),
                moment: view(g, 1, 0).moment,
                me: g.players[1].pos,
                ball: g.flight.ball.pos,
                hitter: g.last_hitter,
                points: g.score.points,
                games: g.score.games,
                them: g.players[0].pos,
                stance: b.seats[1].as_ref().and_then(|(bot, _)| bot.stance()),
            }
        })
        .collect()
}

/// F112: one tick of a headless doubles match (`headless_doubles`), every player's side of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoublesTick {
    pub moment: Moment,
    /// Players 0..3 (teams 0, 2 and 1, 3) on the court.
    pub players: [[f32; 3]; 4],
    /// The pad each player's seat sent (idle for a stock or idle seat).
    pub pads: [Pad; 4],
    pub ball: [f32; 3],
    pub ball_vel: [f32; 3],
    /// Who serves and receives this point, who struck the ball last (−1 none yet), and the shots hit this point
    /// (the serve is the first).
    pub server: i32,
    pub receiver: i32,
    pub hitter: i32,
    pub shots: i32,
    pub points: [i32; 2],
    pub games: [i32; 2],
}

/// F112: a headless doubles match on the user's disc: `chars` for players 0..3, `bots` in their seats (1P..4P; seat
/// `s` plays player `player_of(s)`), `idle` seats human with no pad input, the rest the stock computer players.
pub fn headless_doubles(iso: &str, chars: [usize; 4], bots: PadBots, idle: [bool; 4], ticks: usize) -> Vec<DoublesTick> {
    let mut app = match_app(iso, &chars, bots, idle);
    (0..ticks)
        .map(|_| {
            app.world_mut().run_schedule(FixedUpdate);
            let (g, b) = (app.world().resource::<Game>(), app.world().resource::<PadBots>());
            let pad = |i: usize| b.sent((0..4).find(|&s| player_of(s, 4) == i).unwrap_or(0)).unwrap_or(tick_input::IDLE);
            DoublesTick {
                moment: view(g, 0, 0).moment,
                players: std::array::from_fn(|i| g.players[i].pos),
                pads: std::array::from_fn(pad),
                ball: g.flight.ball.pos,
                ball_vel: g.flight.ball.vel,
                server: g.score.server,
                receiver: g.score.receiver,
                hitter: g.last_hitter,
                shots: g.shots,
                points: g.score.points,
                games: g.score.games,
            }
        })
        .collect()
}

/// A headless match app (singles for two `chars`, doubles for four), set up and one update in.
fn match_app(iso: &str, chars: &[usize], bots: PadBots, idle: [bool; 4]) -> App {
    use super::*;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(crate::Args { iso: iso.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 1, stage: None, play: true, singles: chars.len() == 2, chars: chars.to_vec(), outfits: vec![], viewer: None, sound: None, music: false, umpire: 0, sets: 1, games: 4, pads: None });
    app.insert_resource(Pads { seats: Some(idle), autoplay: false, ..default() });
    app.insert_resource(bots);
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((crate::GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.add_systems(FixedUpdate, (remember, drive, tick_input::systems(), effects::tick, control, simulate, start_effects, motions, character::tick, swing_after_step::apply, played_out, held_ball, bodyhit::pose, doubles_ai::scratch::after_pose).chain());
    app.init_resource::<bodyhit::Posed>().init_resource::<bodyhit::Bones>();
    app.update();
    app
}
