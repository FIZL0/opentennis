//! Playable test mode (`--play`): doubles (four players, `--singles` for two) on the ported ball physics, rules,
//! serve placement, contact search and the game's own shot tables. Players 1 and 3 (one team; 1 and 2 in singles) are
//! humans on controllers 1 and 2, players 2 and 4 on controllers 3 and 4 (`Pads::slot_of`; the keyboard also drives
//! player 1, or its own seat with `--pads`); every other slot is a stand-in AI. Players are
//! original stand-in athletes (`figure.rs`); movement tuning, AI and the serve motion are placeholders until those
//! systems are ported (see TODO.md).
//!
//! The view is the original's match camera, behind the −z baseline; the stick moves and aims screen-relative.
//! A red dot marks where the ball will bounce.
//!
//! Keyboard (player 1): WASD move (aim while swinging), J topspin, K slice, L lob, J/Space serve, C swaps the
//! hand at character select, Esc pause (`play/menu.rs`).
//! Gamepad: left stick or d-pad move/aim, A (✕) topspin, B (○) slice, Y (△) lob, A serve, Start pause, Select swaps the
//! hand at character select. The camera is the original's match camera only (B218). As the original, there is no flat or drop button: the stick toward the
//! net at contact makes a topspin flat, pulled back makes a slice a drop shot (`shot::stick_kind`).

use bevy::prelude::*;
use hst_data::{exe::ScoreboardTiming, iso::Iso, tim2, xb::Archive};
use hst_sim::ball::{Ball, COURTS, Flight, Material, Shot, V3, rows4};
use hst_sim::camera::{Camera, Scene, View};
use hst_sim::court;
use hst_sim::effect::{PathEntry, SmashSearch};
use hst_sim::flow::{Next, PostPoint, serve_placement};
use hst_sim::judge::{BallState, Lines, Rally};
use hst_sim::mesh::World;
use hst_sim::motion;
use hst_sim::rng::{Mt, Rand, Rngs};
use hst_sim::npc;
use hst_sim::params::{self, ShotParams};
use hst_sim::player::{self as loco, Stats};
use hst_sim::pose::{ArmIk, contact_solve};
use hst_sim::score::{Event, Rules, Score};
use hst_sim::serve::{self, Balloon, ServeData, Toss};
use hst_sim::shot::{Bounds, Table, lookup};
use hst_sim::sound;
use hst_sim::swing::{self, PathPoint, Reach};
use hst_sim::umpire::Umpire;
use hst_sim::{ai::style, lines::{DEG, SERVICE_LINE}, rally::msg, shot::{branch, class, kind}};

use crate::audio::{
    CourtBank, GalleryBank, MusicBanks, Sound, SoundBank, VoiceBanks, umpire_bank, voice_bank,
};
use crate::character::{self, CharacterData, Motion};
use crate::effects;
use crate::{Args, GameSpace, Orbit};
use snapshot::Const;

#[cfg(any(target_os = "android", test))]
pub mod background;
mod ball_shadow;
mod mid_match_load;
mod smooth;
mod build_rules;
mod dive_ik;
mod swing_after_step;
mod release_art;
mod bounce_debris;
mod smash_marker;
mod bodyhit;
mod look;
mod change_ends;
/// F19: a Challenge match's own rules (match flags).
pub mod challenge_setup;
/// F40: a computer player's own stats and skill level (match flag).
pub mod cpu_override;
pub mod controls;
pub mod drop_in;
mod cutaway;
mod cutaway_dissolve;
mod foot_fx;
mod heard;
#[cfg(test)]
mod hit_fx;
mod intro;
pub mod key_hints;
mod instant_replay;
mod doubles_ai;
mod ai_setup;
mod flare;
mod markers;
pub mod name_tags;
pub mod conditions_art;
mod mod_match;
mod skeleton_reach;
pub mod hand_swap;
pub mod handicap;
pub mod first_server;
pub mod offbeat;
pub mod net_hide;
mod own_camera;
pub mod split_view;
mod camera_hint;
mod alt_camera;
pub mod match_stats;
pub mod player_stats;
pub mod front_end;
pub mod word_label;
pub mod saving;
pub mod glyph_sheet;
pub mod legend;
pub mod netplay;
mod rollback;
mod resync;
mod recover;
mod score_carry;
mod npcs;
pub mod panel;
pub mod menu_art;
pub mod pill;
mod popups;
mod reaction_voices;
#[cfg(test)]
mod singles_reactions_tests;
#[cfg(test)]
mod doubles_line_up_tests;
pub mod emote;
mod replay_camera;
mod surprise;
pub mod rumble;
pub(crate) mod snapshot;
mod serve_check;
mod ball_spin;
mod smash_ik;
mod partner_ball;
pub mod tick_input;
mod timing;
mod tornado;
mod tick_cost;
pub mod touch_pad;
mod umpire_mod;
#[cfg(test)]
mod court_mod_match;
mod replay_pace;
mod weather;
pub mod no_hud;
pub mod mod_test;
mod phase_code;
mod court_load;
mod carts;
mod serve_retime;
mod fifty_hz;
#[cfg(test)]
mod heavy_tests;
mod doubles_lob;
pub mod save_game;
/// F8: a computer-only match played out unseen (the tournament's Skip to result).
pub mod play_out;
pub mod bot_pad;
pub use hst_base::widescreen;

/// The original's default exhibition: one set to 4 games, deuce on.
const SINGLES: Rules = Rules {
    sets: 1,
    games: 4,
    no_deuce: false,
    one_point_games: false,
    players: 2,
};
const DOUBLES: Rules = Rules {
    players: 4,
    ..SINGLES
};
/// The umpire's calls by verdict code.
const CALLS: [&str; 7] = [
    "Point",
    "Out",
    "Fault",
    "Double fault",
    "Let",
    "Out",
    "Illegal hit",
];
/// The contact is graded against this frame after the press (the timing table's sweet spot).
const SWEET_FRAME: i32 = serve::SWEET_FRAME;
/// The game's field of view is the horizontal half-angle of its 4:3 picture; shown, the vertical is this much
/// of it (measured on the court lines against the real game).
const SHOWN_ASPECT: f32 = 0.75;

#[derive(Clone, Copy, Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Player {
    pos: V3,
    prev: V3,
    vel: Vec2,
    /// +1: this player's end is the −z half and it faces +z; −1 the other end.
    end: f32,
    /// Yaw of the figure; 0 faces −z.
    facing: f32,
    /// `facing` one tick earlier (drawing blends the two).
    prev_facing: f32,
    stride: f32,
    /// Frames into the current swing; it lasts through the follow-through.
    swing: Option<u32>,
    /// The follow-through: frames since contact, frames before a stick or press may break it off, and whether the
    /// motion has played to its end (as of the last tick).
    after: Option<u32>,
    recover: u32,
    played: bool,
    /// The server's follow-through after the serve's contact: frames since contact (it stays put, `serve_follow`).
    served: Option<u32>,
    swung: bool,
    backhand: bool,
    /// Serve animation progress (0..1) while this player serves.
    serve_anim: Option<f32>,
    kind: i32,
    aim: Vec2,
    /// The d-pad's held directions with `aim` (`SlotPad::dpad`).
    dpad: u16,
    /// A shot press still looking for its contact (frames it stays live).
    pending: Option<u32>,
    /// The auto-approach's run direction (game x, z) while `pending` counts down to its one search.
    approach: Option<Vec2>,
    /// Ran on the frame before the press (`swing::dive_run`): the dive check reads it.
    dive_run: bool,
    contact: Option<Contact>,
    /// Frames of wind-up before contact (sets the animation clock).
    wind: u32,
    /// Distance off centre at this player's last toss: where they serve from next time.
    stance: f32,
    /// Where the player was put for this point (the stand-in AI's home spot).
    home: V3,
    /// The ball where the racket meets it (game space), while a stroke is locked.
    hit_at: Option<V3>,
    /// Where the swing (or dive) started (x, z): the aim's angle is measured from it.
    aim_from: [f32; 2],
    /// The timing balloon over this player's head and its age in frames.
    balloon: Option<(Balloon, u32)>,
    /// The AI was caught off guard this tick (a change-of-pace or fast-ball reaction, a wrong guess): `surprise`.
    surprised: bool,
    /// B58: this tick's hit was framed (the forced "death lob"): `surprise` raises the skull over the player.
    framed: bool,
    /// This player's AIParam.csv row when the computer plays it (`hst_sim::ai`).
    ai: hst_sim::ai::AiParams,
    /// Its doubles formation (`hst_sim::position::Team::pick`, 0 staggered, 1 attacking, 2 defensive): picked at
    /// the match's first point, kept for the match.
    formation: u8,
    /// The AI's memory of the opponents' last two shots and last two serves' velocities, whether its team has hit
    /// since the match began (its stroke error is halved until then), and the timing errors it drew last.
    ai_seen: [Option<hst_sim::ai::Seen>; 2],
    ai_serves: [Option<V3>; 2],
    ai_hit: bool,
    ai_timing: hst_sim::ai::Timing,
    /// A doubles bot's place in the formation and its walk back there (`hst_sim::position`), placed afresh every
    /// point; the frames since it last looked again while waiting, and the shot count it last re-picked on.
    ai_form: hst_sim::position::Formation,
    ai_back: hst_sim::position::Return,
    ai_tick: u32,
    ai_shot: i32,
    /// The AI's guess at the serve and where it stood when it drew it (`hst_sim::ai::Guess`), and the frames it
    /// holds before reading the ball: the guess's move frames, or the stuck frames after a wrong guess.
    ai_guess: Option<(hst_sim::ai::Guess, [f32; 2])>,
    /// The side of the ball the AI stands on for the shot it is after (the shot count, true: ball x − reach·side).
    ai_side: Option<(i32, bool)>,
    ai_hold: i32,
    /// A singles bot's centre spot, net dash and walk back (`hst_sim::position::Single`), placed afresh every point,
    /// and the branch of the swing it last had on (its after-hit reads it).
    ai_single: Option<hst_sim::position::Single>,
    ai_branch: Option<swing::Branch>,
    /// A singles bot's net dash off its own serve (`AiParams::serve_aim_singles`): the spot it dashes to.
    ai_serve_dash: Option<[f32; 2]>,
    /// Its serve swing plan while the aim waits for the frame before the contact.
    ai_serve_swing: Option<u8>,
    /// The AI object (`hst_sim::ai::Mind`), kept across points (None until the match's first point); this point's
    /// messages heard so far (0 none, 1 the reset, 2 the point over, 3 the players' reaction); its serve spot (x)
    /// and the frames it still waits there before the toss.
    ai_mind: Option<hst_sim::ai::Mind>,
    ai_heard: u8,
    ai_serve: (f32, i32),
    /// The AI's shot-choice picks drawn with its timing errors (`hst_sim::ai::Picks`); whether that draw takes the
    /// dive chance after its own team's hit (None: a reset, always); the stick and button it chose at its press
    /// (the button after the singles kind lock); its character's strong-toss chance (%) on a second serve.
    ai_picks: hst_sim::ai::Picks,
    ai_dove: Option<bool>,
    ai_press: Option<(Vec2, u8)>,
    ai_second: i32,
    /// +1 right-handed, −1 left-handed (the game mirrors left-handers' models).
    pub hand: f32,
    /// The motion the game's code last set (number, speed, loop, start frame), restarted on every set.
    cmd: Cmd,
    /// A swing waiting for 8 frames before contact while the body turns, and a soft follow-through due next frame.
    wait_swing: Option<i32>,
    follow: Option<i32>,
    /// The swing update's motion changes due after this tick's motion step (B773).
    #[serde(default)]
    after_step: swing_after_step::AfterStep,
    /// A swing at nothing (`motion::Whiff`), and a pending press's whiff to come is a re-press (no shout).
    whiff: Option<motion::Whiff>,
    whiff_quiet: bool,
    /// The player's last swing ended in its miss motion and no swing has started since: the next whiff is quiet.
    /// Cleared by a stroke press or a serve swing, not by the point's end (the game's re-press window outlives it).
    missed: bool,
    /// Movement stats from TParam.csv.
    stats: Stats,
    /// Run, stamina, stand/run motion and facing as the game's play state (`hst_sim::player::Body`).
    body: loco::Body,
    /// The post-point reaction carrying the player along its root path, if any.
    root: Option<Root>,
    /// The contact IK after a stroke's solve (the body's step into the shot, the arm's turn toward the ball),
    /// and this frame's arm turn and weight for drawing.
    ik: Option<ArmIk>,
    arm: Option<([[f32; 4]; 4], f32)>,
    /// A dive under way (the press found no stroke while running).
    dive: Option<swing::Dive>,
    /// A contact dive's arm solve (`dive_ik`), and this tick's turned `Racket` local, if turned.
    dive_ik: Option<hst_sim::pose::DiveIk>,
    racket: Option<[[f32; 4]; 4]>,
    /// Ticks left of a right-stick emote (`emote`, ours): no run, no stroke until it's out.
    emote: u32,
}

/// A reaction's root motion: its motion number, the spot it started from and the accumulated spot (game space,
/// w carried as the game's), and the frames it has run.
#[derive(Clone, Copy, Default, Debug, serde::Serialize, serde::Deserialize)]
struct Root {
    motion: usize,
    base: [f32; 4],
    acc: [f32; 4],
    t: f32,
}

/// A motion set by the game's code (the motion setter): number, speed, looping, crossfade hold.
#[derive(Clone, Copy, Default, Debug, serde::Serialize, serde::Deserialize)]
struct Cmd {
    id: usize,
    speed: f32,
    looping: bool,
    hold: Option<i32>,
    serial: u32,
}

/// The game's motion setter: a looping motion already playing keeps going, anything else restarts.
fn set_motion(p: &mut Player, id: i32, speed: f32, looping: bool, hold: Option<i32>) {
    if looping && p.cmd.serial > 0 && p.cmd.id == id as usize {
        return;
    }
    p.cmd = Cmd {
        id: id as usize,
        speed,
        looping,
        hold,
        serial: p.cmd.serial + 1,
    };
}

/// A pressed swing locked onto the ball: frames until contact, the game's contact search result, the grade
/// and the body's step into the shot.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Contact {
    frames: u32,
    swing: swing::Swing,
    grade: u8,
    offset: i32,
    /// The ball was touched since the lock (the net, another player's hit): at contact the swing misses.
    cancelled: bool,
}

#[derive(PartialEq, Clone, Debug, serde::Serialize, serde::Deserialize)]
enum Phase {
    Serve,
    Rally,
    /// The point is over (or a fault or let called): the umpire's call and the scoreboard's turn (`Game::post`).
    Post,
    ChangeEnds(u32),
}

#[derive(Resource, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub rules: Rules,
    /// The game build whose rules the match plays by (the disc's release; `build_rules`).
    #[serde(default)]
    pub build: hst_sim::build::Build,
    /// Serve trajectory tables, kinds 0..3 (topspin, slice, flat, underhand).
    /// Per player: the character's serve trajectory tables with their launch spin, [strong/underhand, weak toss]
    /// by kind (topspin, slice, flat, underhand; the weak toss's `dw1` tables have no underhand).
    serve_tables: Const<Vec<[Vec<(Table, f32, f32)>; 2]>>,
    /// Per player: the character's special-shot effects and, when its special slice serve flies by the `up1`
    /// variant, that table with its spin and side angle (see `serve_specials`).
    specials: Const<Vec<(hst_data::exe::ShotEffects, Option<(Table, f32, f32)>)>>,
    /// Per player: the character's smash trajectory tables, smash kinds 0 (✕/○) and 1 (△).
    smash_tables: Const<Vec<Vec<Table>>>,
    /// Per player: the spin of the character's smash records, smash kinds 0 and 1.
    smash_spins: Vec<[f32; 2]>,
    /// Per player: the character's [stroke, volley] trajectory tables by kind (see `rally_tables`).
    rally_tables: Const<Vec<[Vec<Table>; 2]>>,
    /// Per player: the character's stroke and volley shot records (classes 1, 2) by kind, for their spins.
    rally_records: Const<Vec<[[[f32; 13]; 5]; 2]>>,
    /// Per player: its character's timing data (see `timing`).
    timing: Const<Vec<timing::Timing>>,
    /// The timing error of the stroke or volley being struck, set at its contact.
    timing_error: Option<swing::TimingError>,
    /// The mis-hit roll of the stroke, volley or dive being struck, set at its contact.
    mis_hit: Option<swing::MisHit>,
    /// The last human aim's leftovers for the launch (nudge, short-only, a smash's held depth).
    aim: hst_sim::shot::Aim,
    /// The smash being struck's timing scatter and launch blend (`timing::smash`), set at its contact.
    smash_scatter: Option<(f32, f32, f32)>,
    /// Per player: the serve (see `serve_data`).
    serve_data: Const<Vec<ServeData>>,
    /// The serve in progress (server's toss and swing).
    serving: Serving,
    reach: Reach,
    flight: Flight,
    shot: Shot,
    /// B40g2: the match's offbeat rules (`offbeat.rs`).
    pub offbeat: offbeat::Offbeat,
    prev_ball: V3,
    pub players: Vec<Player>,
    phase: Phase,
    /// Player who hit last (−1: none yet).
    last_hitter: i32,
    /// The match's last real stroke, as every AI reads it at a hit message (`ai_heard_stroke`); a toss doesn't write
    /// it and a new point doesn't clear it, so a later point's toss is heard as this stroke again.
    #[serde(default)]
    last_stroke: Option<Stroke>,
    /// The serve's swing has asked the match for the rally phase; it turns before the next ball step (`enter_rally`).
    #[serde(default)]
    rally_due: bool,
    since_hit: u32,
    /// The ball as it was struck, for the prediction the original held when the ball touched the net.
    hit_flight: Flight,
    /// Court contacts the original's predicted path keeps after the ball touches the net (0 before).
    path_base: i32,
    pub score: Score,
    rally: Rally,
    /// Shots this rally (1 = the serve).
    shots: i32,
    /// The last shot was on the sweet spot (not a dive, |offset| < 2): its record's flag the next aim reads.
    last_sweet: bool,
    /// The match statistics (`match_stats`).
    pub match_stats: hst_sim::stats::Stats,
    /// Per player: the character's aim values (see `aim_stats`).
    aim_stats: Vec<hst_sim::shot::AimStats>,
    /// Line tolerance from the game program.
    line_margin: f32,
    /// How far inside the lines a rally shot's aim is pulled, from the game program.
    margins: hst_sim::shot::Margins,
    post: Option<PostPoint>,
    /// The rally check has ended the point (B723): ticks until it is scored and the point-over phase starts, and the
    /// body hit it was judged with.
    #[serde(default)]
    deciding: Option<(u8, Option<i32>)>,
    /// A human pressed a face button while the point is over (`post_press`), for the next simulation tick.
    post_press: bool,
    board: ScoreboardTiming,
    /// The stage's collision world (`--stage`, else court 10's) and the material table: court, net, posts, walls.
    world: Const<(World, Vec<Material>)>,
    /// The court's moving structures' clocks; `world`'s carts follow them (`carts`).
    carts: carts::Carts,
    court: usize,
    message: String,
    /// The game's generators (`hst_sim::rng`): every draw the app shares with the original comes from one.
    rng: Rngs,
    /// The sound generator as a reseed found it: the hit sparks roll their table afresh from it.
    respark: Option<Mt>,
    /// The match's effects seed: drawn at the setup (`set_effects_seed`) and redrawn at every change of ends; each
    /// serve restarts the effects LCG from it. Match state, so a rollback over a change of ends keeps it.
    #[serde(default)]
    effects_seed: Option<u32>,
    /// Sounds due this tick, at a game-space position.
    sounds: Vec<(sound::Play, V3)>,
    /// Swing whooshes and dive thuds waiting to play: ticks left, the player (played at their position) and the sound.
    whooshes: Vec<(u32, usize, sound::Play)>,
    /// B473: emote and post-point reaction voice lines due this tick (`emote::play_lines`), each cutting emote lines.
    lines: Vec<emote::Line>,
    /// The ball's bounce sounds, and whether the last shot was a smash in a game of more than one player.
    bounces: sound::Bounces,
    smashed: bool,
    /// The flight whistle (`sound::FLIGHT`) is on, and how many have started (a new one restarts it).
    whistle: (bool, u32),
    /// What the flight sound plays (whistle or rush), set at each hit that starts one.
    flight_sound: Option<sound::Flight>,
    /// The last hit was a special serve (the AI's reaction adds its special-serve frames).
    special_serve: bool,
    /// The original's match camera, stepped with the simulation.
    cam: Camera,
    /// Its view one tick earlier (drawing blends the two); `cam_cut` makes the next step start from the new view.
    prev_view: View,
    cam_cut: bool,
    /// The human whose end the camera follows (the original turns round to stay behind its human).
    cam_owner: Option<usize>,
    /// Online: per player, the player whose end its machine's camera follows (`own_camera`); empty offline.
    #[serde(default)]
    cam_of: Vec<usize>,
    /// Per player: the character's pelvis forward row per motion at its first frame (the body turn's input).
    pelvis: Const<Vec<Vec<[f32; 2]>>>,
    /// Each player's character number and data.
    pub chars: Vec<i32>,
    /// Each player's last shouts.
    voices: Vec<sound::Voice>,
    /// No serve struck yet this match: the singles server's voice on the coming new point.
    first_serve: bool,
    /// Who has made their match-point serve call this match (`serve_call`).
    serve_called: [bool; 4],
    data: Const<Vec<std::sync::Arc<CharacterData>>>,
    /// The team that won the last point.
    post_winner: i32,
    /// The chair umpire, and the ticks her word still counts as sounding (0 none).
    umpire: Umpire,
    umpire_voice: u64,
    /// The court number (the gallery's banks and keys).
    pub stage: u8,
    /// The gallery, the errors in a row it has seen, whether the last point won a game, and its plays due (with
    /// their bearings).
    gallery: sound::Gallery,
    errors: u32,
    gallery_game: bool,
    cheers: Vec<(sound::Play, i32)>,
    /// The decided point's reaction, for the gallery to take before the walkers step.
    applause: Option<sound::Reaction>,
    /// The court's ambient sound emitters.
    emitters: Vec<npc::Emitter>,
    /// Which players are on a controller (the gallery favours their side).
    humans: Vec<bool>,
    /// F19: the match's Challenge rules (`challenge_setup`); all off outside Challenge.
    #[serde(default)]
    challenge: challenge_setup::Flags,
    /// The racket impact a shot started this tick.
    hit_effect: Option<effects::Hit>,
    /// Per player its character's smash top and window middle (TParam, m) and the landing markers' state.
    smash_heights: Vec<[f32; 2]>,
    /// Per player a mod's swing pace (character standard §6 `swing_speed`, M11); missing is 1, the original's.
    swing_pace: Vec<f32>,
    /// Per player the contact search's reach: `reach` with the character's TParam reach and heights and its hand.
    pub reaches: Vec<Reach>,
    /// Per player its character's lowest underhand contact (TParam, m): the AI's scoop height (`ReachStats::under_min`).
    pub under_min: Vec<f32>,
    /// Per player TParam's hand (+1 right, −1 left) before the select's hand toggle (`hand_swap`): the AI's strong side.
    pub strong_hand: [f32; 4],
    /// The doubles AI's rally state (`doubles_ai`).
    doubles_ai: doubles_ai::Shared,
    marks: Marks,
    /// The finish and Set / Match Point banners (`popups`).
    finish: popups::Finish,
    /// The player the ball hit this point, if any (`bodyhit`).
    body_hit: Option<i32>,
    /// A body hit the computer players haven't heard yet (`bodyhit::broadcast`).
    body_heard_due: bool,
    /// The jingle due (slot 8 key: 0 change ends, 1 game, 2 set, 3 match won by a player's side, 4 lost), and whether the BGM
    /// stays faded until the next point.
    jingle: Option<u8>,
    music_hold: bool,
    /// The instant replay's decision and what it reads (`instant_replay`).
    instant: instant_replay::Instant,
    /// B743: the weather this tick plays (0 clear): `Weather`'s as the tick starts, before the tick's own weather
    /// step can move it on (`weather::tick_start`), so a tick sees the weather the last one ended with. The ticks'
    /// weather checks (the flare's `rand()` draws, footstep and dive sounds, the NPCs' rain checks) read it, not the
    /// render-side `crate::weather::now()`, so a rollback's re-run ticks play the weather they had the first time.
    #[serde(default)]
    weather: u8,
}

/// The landing markers, as the original: the red one at the shot's aim (from the serve return on), the yellow one
/// where a receiving human can smash the ball, searched along a predicted path grown 15 entries a frame.
#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Marks {
    red: Option<[f32; 2]>,
    /// A build that shows the red marker on the serve too (`Build::marker_on_serve`): where it shows when `red`
    /// doesn't. Drawn only: the singles CPU still positions from `red`.
    #[serde(default)]
    serve_red: Option<[f32; 2]>,
    /// The smash search, its path so far (y up) and the predictor's flight at the path's end.
    smash: Option<(SmashSearch, Vec<PathEntry>, Flight)>,
    /// The search found its first point this frame (the yellow marker's play starts).
    start: bool,
    /// The path was built by a strike this frame: the original searches it but grows it only from the next frame.
    fresh: bool,
}

const PATH_MAX: usize = 600;

/// `--no-shot-markers` (the match settings' Markers Off, online the host's): the red and yellow landing marks are
/// never drawn. Presentation only: the match still tracks them.
pub static NO_MARKS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The predictor's path entry for `f` (the game stores it y up).
fn path_entry(f: &Flight) -> PathEntry {
    let (p, v) = (f.ball.pos, f.ball.vel);
    PathEntry {
        pos: [p[0], -p[1], p[2]],
        vel: [v[0], -v[1], v[2]],
        bounces: f.bounces,
    }
}

/// The serve being set up, as the original's server sub-states: standing or walking the baseline, toss
/// (ball in the hand until the toss animation releases it), and the swing locked onto a contact frame.
#[derive(Clone, Copy, Default, Debug, serde::Serialize, serde::Deserialize)]
struct Serving {
    toss: Option<Toss>,
    /// Frames since the toss press (or, before it, since the serve was set up).
    t: u32,
    tossed: bool,
    swing: Option<ServeSwing>,
    whiffed: bool,
    /// `t` at the whiffed press: its swing reaches the contact pose `SWEET_FRAME` ticks on (`serve_whiff`).
    whiff_t: u32,
    /// Stand-in AI: its press countdown to its contact pick, and its aim.
    bot_due: Option<serve::AiPress>,
    bot_aim: Vec2,
    /// The serve's error off its aim (mistimed swing, contact off the ideal height), set at contact.
    scatter: V3,
}

/// A real stroke as the AIs hear it (`Game::last_stroke`): who hit, its swing branch (`branch::*`), whether it was a
/// lob, the ball's launch velocity and where the hitter stood.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct Stroke {
    who: usize,
    branch: u8,
    lob: bool,
    vel: V3,
    at: V3,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
struct ServeSwing {
    left: u32,
    frames: u32,
    offset: i32,
    grade: u8,
    kind: i32,
    /// Where the server stood on the press tick: the serve's aim is built from there.
    #[serde(default)]
    from: [f32; 3],
}

/// One controller slot's state, gathered every display frame and consumed by the 60 Hz simulation.
#[derive(Clone, Copy, Default, Debug)]
pub struct SlotPad {
    /// The left stick alone (after the pad driver, `pad_stick`).
    pub stick: Vec2,
    /// D-pad (and direction keys) held, as the pad's bits (`loco::pad_dir`: 0x10 up, 0x20 right, 0x40 down,
    /// 0x80 left): the original runs and aims by them only while the stick sits in its dead square.
    pub dpad: u16,
    /// Latched shot press (kind), so a press between fixed steps is never lost.
    pub shot: Option<i32>,
    /// Latched □ (`controls::Action::Replay`, the wire's SQUARE): the post-point's replay request; serves take `shot`.
    pub serve: bool,
    /// The right stick flicked fully (0 up, 1 down, 2 left, 3 right) or keys 1–4: latched as `shot`; a new
    /// direction on the wire is an emote (`emote`).
    pub emote: Option<u8>,
}

/// Controller slots 1P..4P (without `--pads` the keyboard and the first gamepad drive 1P). See `slot_of` for which
/// player each drives.
#[derive(Resource, Clone)]
pub struct Pads {
    pub slots: [SlotPad; 4],
    /// Gamepads connected.
    pub connected: usize,
    /// Which seats (1P..4P) are human, fixed for the match: with `--pads` at startup (`controls::load`), else at the
    /// match's first tick (`tick_input`).
    pub seats: Option<[bool; 4]>,
    /// `HST_AUTOPLAY`: every player a bot.
    pub autoplay: bool,
}

/// `HST_AUTOPLAY` set from code: tests turn it on here, since changing the environment while other test threads
/// read it is undefined behaviour.
pub static AUTOPLAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl Default for Pads {
    fn default() -> Self {
        Pads { slots: default(), connected: 0, seats: None, autoplay: AUTOPLAY.load(std::sync::atomic::Ordering::Relaxed) || std::env::var_os("HST_AUTOPLAY").is_some() }
    }
}

impl Pads {
    /// Which slot controls player `i` of `n`, if any. Slot s is the menu's (s+1)P: in singles player s; in doubles
    /// 1P→0, 2P→2 (1P's partner, teams are {1,3} vs {2,4}), 3P→1, 4P→3. Without seats slot 1 is always human and
    /// slot s > 1 while s+1 gamepads are connected.
    pub fn slot_of(&self, i: usize, n: usize) -> Option<usize> {
        if self.autoplay {
            return None;
        }
        let s = if n == 4 { [0, 2, 1, 3][i] } else { i };
        let human = match self.seats {
            Some(seats) => seats[s],
            None => s == 0 || self.connected > s,
        };
        human.then_some(s)
    }
}

#[derive(Component)]
struct Figure(usize);
/// The ball model, or (`true`) its shadow.
#[derive(Component)]
struct BallView(bool);
/// A balloon billboard over player `.0`'s head (its own material).
#[derive(Component)]
struct BalloonView(usize, Handle<StandardMaterial>);
/// The balloon textures by `Balloon` (bunny, turtle, note, sweet).
#[derive(Resource)]
struct BalloonArt([Handle<Image>; 4]);

pub fn plugin(app: &mut App) {
    app.add_plugins(bodyhit::plugin);
    app.add_plugins(mid_match_load::plugin);
    app.add_plugins(look::plugin);
    app.add_plugins(controls::plugin);
    app.add_plugins(drop_in::plugin);
    app.add_plugins(cutaway::plugin);
    app.add_plugins(replay_camera::plugin);
    app.add_plugins(cutaway_dissolve::plugin);
    app.add_plugins(change_ends::plugin);
    app.add_plugins(ball_shadow::plugin);
    app.add_plugins(ball_spin::plugin);
    app.add_plugins(smooth::plugin);
    app.add_plugins(net_hide::plugin);
    app.add_plugins(court_load::plugin);
    app.add_plugins(crate::stage::plugin);
    app.add_plugins(carts::plugin);
    app.add_plugins(own_camera::plugin);
    app.add_plugins(alt_camera::plugin);
    app.add_plugins(split_view::plugin);
    app.add_plugins(camera_hint::plugin);
    app.add_plugins(foot_fx::plugin);
    app.add_plugins(instant_replay::plugin);
    app.add_plugins(markers::plugin);
    app.add_plugins(name_tags::plugin);
    app.add_plugins(match_stats::plugin);
    app.add_plugins(front_end::plugin);
    app.add_plugins(netplay::plugin);
    app.add_plugins(npcs::plugin);
    app.add_plugins(panel::plugin);
    app.add_plugins(popups::plugin);
    app.add_plugins(flare::plugin);
    app.add_plugins(reaction_voices::plugin);
    app.add_plugins(surprise::plugin);
    app.add_plugins(rumble::plugin);
    app.add_plugins(tick_input::plugin);
    app.add_plugins(bot_pad::plugin);
    app.add_plugins(tornado::plugin);
    app.add_plugins(replay_pace::plugin);
    app.add_plugins(offbeat::plugin);
    app.add_plugins(handicap::plugin);
    app.add_plugins(weather::plugin);
    app.add_plugins(widescreen::plugin);
    app.add_plugins(heard::plugin);
    app.add_plugins(intro::plugin);
    app.add_plugins(key_hints::plugin);
    app.add_plugins(umpire_mod::plugin);
    app.add_plugins(no_hud::plugin);
    app.add_plugins(mod_test::plugin);
    app.add_plugins(save_game::plugin);
    app.add_systems(Update, hair_after_match.before(hst_base::hair_chain::bend));
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Last, |g: Option<Res<Game>>| crate::web::in_match(g.is_some()));
    // M176: the match's ticks a second (`--match-hz`: 60, or 50 for the European original)
    app.insert_resource(crate::match_speed::MatchHz::now());
    app.insert_resource(crate::match_speed::MatchHz::now().fixed())
        .init_resource::<Pads>()
        .add_systems(PostStartup, setup) // after the court's game-space root exists
        .add_systems(PostUpdate, effects::collapse_hidden.before(bevy::transform::TransformSystems::Propagate))
        .add_systems(
            Update,
            (
                read_input,
                camera,
                draw,
                effects::draw,
                effects::draw_sparks,
                effects::draw_trails,
                effects::draw_flight,
                effects::draw_bounce,
                effects::draw_marks,
                balloons,
                character::animate,
                character::racket_shown,
                character::seats,
            )
                .chain(),
        )
        .add_systems(
            FixedUpdate,
            (
                remember,
                effects::tick,
                control,
                simulate,
                start_effects,
                age_balloons,
                motions,
                character::tick,
                effects::tick_trails,
                played_out,
                held_ball,
                play_sounds,
            )
                .chain(),
        );
    app.add_systems(FixedUpdate, flare_tick.after(remember).before(control));
    app.init_resource::<ReactionRoots>().add_systems(FixedUpdate, (react_first.after(effects::tick).before(control), reaction_roots.after(control).before(simulate)));
    app.add_systems(FixedUpdate, swing_after_step::apply.after(character::tick).before(effects::tick_trails));
    app.add_systems(FixedUpdate, doubles_ai::scratch::after_pose.after(bodyhit::pose).after(play_sounds));
    app.add_systems(FixedUpdate, (bounce_debris::set_up.after(simulate).before(start_effects), bounce_debris::throw.after(start_effects).after(foot_fx::tick)));
    app.add_systems(Update, emote::hide_ball.after(draw));
    app.add_systems(Update, emote::own_facing.before(character::animate));
    app.add_systems(FixedUpdate, emote::play_lines.after(play_sounds));
}

/// The players' reaction to the point reaches them at the start of the tick the scoreboard's pause ends, before
/// anyone moves (the game sends it ahead of its players' update): a player still running after the point stops on
/// that tick instead of taking one more step, and the reaction's root motion moves them from the next tick on (its
/// roots wait in [`ReactionRoots`] through this tick's `control`). Whether the post-point step flips `reacted` is
/// checked on copies, so `simulate`'s own step finds it set and doesn't react again.
fn react_first(mut game: ResMut<Game>, mut held: ResMut<ReactionRoots>) {
    let g = &mut *game;
    let Some(post) = g.post.as_ref().filter(|p| !p.reacted && p.event.is_some()) else { return };
    // B1051: with the game's own replay coming the live post-point sends no reaction (the replay's does)
    if instant_replay::own_coming(g) {
        return;
    }
    let (mut next, mut score, mut rally) = (post.clone(), g.score.clone(), g.rally);
    next.step_with(&mut score, &mut rally, &g.board, false, false);
    if next.reacted {
        let event = post.event.expect("a point to react to");
        g.post.as_mut().expect("post-point state").reacted = true;
        react(g, event);
        held.0 = g.players.iter_mut().map(|p| p.root.take()).collect();
    }
}

/// The reaction's roots [`react_first`] held back through its tick's `control`, given back.
#[derive(Resource, Default)]
struct ReactionRoots(Vec<Option<Root>>);

fn reaction_roots(mut game: ResMut<Game>, mut held: ResMut<ReactionRoots>) {
    for (p, r) in game.players.iter_mut().zip(std::mem::take(&mut held.0)) {
        p.root = r;
    }
}

/// The sun's lens flare's `rand()` draws each tick it shows (clear or cloudy).
fn flare_tick(game: Option<ResMut<Game>>) {
    if let Some(mut g) = game
        && g.weather < 2
    {
        g.rng.flare_tick();
    }
}

static EFFECTS_SEED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

/// The match's effects seed at its start (`Rngs::setup_rand`), drawn when main.rs sets the match up (`Game::effects_seed`
/// carries it on, redrawn at each change of ends).
pub fn set_effects_seed(s: u32) {
    EFFECTS_SEED.store(s as u64, std::sync::atomic::Ordering::Relaxed);
}

/// The effects seed, once the match setup has drawn it.
pub fn effects_seed() -> Option<u32> {
    u32::try_from(EFFECTS_SEED.load(std::sync::atomic::Ordering::Relaxed)).ok()
}

/// Character `c`'s trajectory tables `tr_pc<c>_<name><k><suffix>.dat`, k in 0..n, from its archive `TRAJ<c><ab>.XB`.
fn character_tables(
    iso: &mut Iso,
    c: usize,
    ab: &str,
    name: &str,
    suffix: &str,
    n: usize,
) -> Vec<Table> {
    let data = iso
        .read(&format!("TRAJ/TRAJ{c:02}{ab}.XB"))
        .expect("trajectory archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    (0..n)
        .map(|k| {
            let file = format!("tr_pc{c:02}_{name}{k}{suffix}.dat");
            let e = arc
                .entries
                .iter()
                .find(|e| e.name.to_ascii_lowercase().ends_with(&file))
                .expect("trajectory table");
            Table::parse(&arc.read(e).expect("table bytes")).expect("16^3 table")
        })
        .collect()
}

/// Character `c`'s base stroke tables (`strk` 0..5) and volley tables (`voly` 0..5; 0 and 1 sit in the A
/// archive, 2..4 in B).
// the up1/dw1/dw2 variants are the timing's (`timing::load`)
fn rally_tables(iso: &mut Iso, c: usize) -> [Vec<Table>; 2] {
    let mut volleys = character_tables(iso, c, "A", "voly", "", 2);
    volleys.extend((2..5).map(|k| character_table(iso, c, "B", "voly", "", k)));
    [character_tables(iso, c, "A", "strk", "", 5), volleys]
}

/// Character `c`'s one trajectory table `tr_pc<c>_<name><k><suffix>.dat` from `TRAJ<c><ab>.XB`, naming the file
/// when the archive lacks it.
fn character_table(iso: &mut Iso, c: usize, ab: &str, name: &str, suffix: &str, k: usize) -> Table {
    let data = iso
        .read(&format!("TRAJ/TRAJ{c:02}{ab}.XB"))
        .expect("trajectory archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    let file = format!("tr_pc{c:02}_{name}{k}{suffix}.dat");
    let e = arc
        .entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with(&file))
        .unwrap_or_else(|| panic!("trajectory table {file} not in TRAJ{c:02}{ab}.XB"));
    Table::parse(&arc.read(e).expect("table bytes")).expect("16^3 table")
}

/// Every character's start-up tables (serve, smash, stroke, volley) load from the disc (needs the ISO at the
/// repository root; skipped without it).
#[cfg(test)]
mod every_character_tables {
    use super::*;

    #[test]
    fn load() {
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let params = disc(&mut iso, None, 4).3;
        for c in 0..14 {
            character_tables(&mut iso, c, "B", "smsh", "", 2);
            serve_tables(&mut iso, &params, c);
            rally_tables(&mut iso, c);
            timing::load(&mut iso, &params, c);
        }
    }
}

/// A stroke's or volley's spin, first-bounce spin and restitution from the hitter's base shot record
/// (`params::rally_spin`); a variant record's is `record_spin`.
fn rally_spin(g: &mut Game, who: usize, class: u8, kind: i32, at: V3, target: V3) -> f32 {
    let record = &g.rally_records[who][class as usize - 1][kind as usize];
    let (spin, first, rest) = params::rally_spin(record, class as usize, kind as usize, at, target);
    g.shot.first_bounce_spin = first;
    g.shot.first_bounce_restitution = rest;
    spin
}

/// `rally_spin` from a variant shot record (the timing's table mode).
fn record_spin(g: &mut Game, record: &[f32], class: u8, kind: i32, at: V3, target: V3) -> f32 {
    let (spin, first, rest) = params::rally_spin(record, class as usize, kind as usize, at, target);
    g.shot.first_bounce_spin = first;
    g.shot.first_bounce_restitution = rest;
    spin
}

/// A stroke's (class 1) or volley's (class 2, volleys and dives) launch from player `who`'s character tables (the
/// hitter's own, or on a counter the incoming hitter's).
fn rally_lookup(g: &Game, who: usize, class: u8, kind: i32, at: V3, target: V3) -> hst_sim::shot::Lookup {
    let (volley, k) = (class == class::VOLLEY, kind as usize);
    let bounds = if volley {
        Bounds::volley(kind, at[2])
    } else {
        Bounds::stroke(kind, at[2])
    };
    lookup(&g.rally_tables[who][volley as usize][k], &bounds, at, target)
}

/// A stroke's, volley's or smash's launch off its table lookup: no side angle (a special shot's bend, set by
/// `shot_effect`, only moves a serve's flight frames).
fn rally_launch(class: u8, at: V3, target: V3, l: &hst_sim::shot::Lookup) -> hst_sim::shot::Launch {
    let (at, target) = ([at[0], at[1], at[2], 1.0], [target[0], target[1], target[2], 1.0]);
    hst_sim::shot::launch_turned(class, at, target, l.elevation, l.speed, 0.0, 0.0, 0.0, false, l.frames)
}

/// TParam.csv's row for character `n` as cells.
fn tparam(iso: &mut Iso, n: usize) -> Vec<String> {
    let data = iso
        .read("PCDATA/PCDATA.XB")
        .expect("character archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    let e = arc
        .entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv"))
        .expect("TParam.csv");
    let csv = arc.read(e).expect("TParam.csv bytes");
    let tag = format!("{n},");
    let row = csv
        .split(|&b| b == b'\n')
        .find(|l| l.starts_with(tag.as_bytes()))
        .expect("character row");
    row.split(|&b| b == b',')
        .map(|c| String::from_utf8_lossy(c).trim().to_string())
        .collect()
}

/// A character's movement stats from TParam.csv (SPE, Agili, STA, dive/backhand/smash stamina costs).
/// Clear weather (0): `weather::step` turns the agility to rain's as the games go by.
fn character_stats(iso: &mut Iso, n: usize) -> Stats {
    stats_of(&tparam(iso, n))
}

/// `character_stats` from a TParam.csv row.
fn stats_of(row: &[String]) -> Stats {
    let cell = |i: usize| row[i].parse::<i32>().expect("TParam stat");
    let costs: Vec<i32> = row[42]
        .split('/')
        .map(|v| v.parse().expect("TParam stamina cost"))
        .collect();
    Stats::new(
        cell(40),
        cell(43),
        cell(41),
        [costs[0], costs[1], costs[2]],
        0,
    )
}

/// A character's aim values from TParam.csv: Strk/Voley/Serv CON (columns 20–22), Body/Vbdy ADJ (23, 24),
/// Rizing ADJ (26) and the underhand limit in cm (62).
fn aim_stats(iso: &mut Iso, n: usize) -> hst_sim::shot::AimStats {
    aim_of(&tparam(iso, n))
}

/// `aim_stats` from a TParam.csv row.
fn aim_of(row: &[String]) -> hst_sim::shot::AimStats {
    let cell = |i: usize| row[i].split('/').next().unwrap().parse::<i32>().expect("TParam aim value");
    hst_sim::shot::AimStats {
        con: [cell(20), cell(21), cell(22)],
        body: [cell(23), cell(24)],
        rising: cell(26),
        under: hst_sim::ps2::div(cell(62) as f32, 100.0),
        ..Default::default()
    }
}

/// A computer player's AIParam.csv row: character `n` in `outfit`, as an exhibition match picks it (outfits 4 and 9
/// take the hardest block).
fn ai_params(iso: &mut Iso, n: usize, outfit: usize, doubles: bool) -> hst_sim::ai::AiParams {
    let data = iso
        .read("PCDATA/PCDATA.XB")
        .expect("character archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    let e = arc
        .entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with("aiparam.csv"))
        .expect("AIParam.csv");
    let row =
        hst_sim::ai::Choice::new(hst_sim::ai::menu_row(n as u8, outfit as u8) as u32, n as u8, doubles).row;
    hst_sim::ai::AiParams::table(&arc.read(e).expect("AIParam.csv bytes"))[row]
}

/// AIParam.csv's rows (`hst_sim::ai::AiParams::table`).
fn ai_table(iso: &mut Iso) -> Vec<hst_sim::ai::AiParams> {
    let data = iso.read("PCDATA/PCDATA.XB").expect("character archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with("aiparam.csv")).expect("AIParam.csv");
    hst_sim::ai::AiParams::table(&arc.read(e).expect("AIParam.csv bytes"))
}

/// A character's hand (+1 right, −1 left): right only when TParam.csv's 利き腕 column is exactly 右, as the game's
/// parser. The game keeps it on the model as a left-hand flag, set to (left XOR the player's "switch hand" toggle on
/// character select), and the player's hand follows that flag: Carol (左) picked with the toggle on plays right-handed.
// the toggle is applied after this, by `hand_swap::apply`
fn character_hand(iso: &mut Iso, n: usize) -> f32 {
    let data = iso
        .read("PCDATA/PCDATA.XB")
        .expect("character archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    let e = arc
        .entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv"))
        .expect("TParam.csv");
    let csv = arc.read(e).expect("TParam.csv bytes");
    let tag = format!("{n},");
    let row = csv
        .split(|&b| b == b'\n')
        .find(|l| l.starts_with(tag.as_bytes()));
    // 右 (right) in Shift-JIS
    if row
        .and_then(|r| r.split(|&b| b == b',').nth(6))
        .is_some_and(|c| c.trim_ascii() == [0x89, 0x45])
    {
        1.0
    } else {
        -1.0
    }
}

/// A player's serve: the toss hand and racket from the character's motions, heights, reach, powers and the
/// per-toss timing tables from the player's TParam.csv `row` (B26: once character 0's for everyone).
fn serve_data(row: &[String], data: &CharacterData) -> ServeData {
    let cm = |i: usize| -> [f32; 3] {
        let v: Vec<f32> = row[i]
            .split('/')
            .map(|v| v.parse::<f32>().expect("TParam height") / 100.0)
            .collect();
        [v[0], v[1], v[2]]
    };
    let cell = |i: usize| row[i].parse::<i32>().expect("TParam stat");
    // frame counts "a/b/c" of grades 2, 3, 4 after / before the sweet frame: rally 28/29, strong toss 30/31, weak 32/33
    let counts = |i: usize| -> [i32; 3] {
        let v: Vec<i32> = row[i].split('/').map(|v| v.trim().parse().expect("TParam timing count")).collect();
        [v[0], v[1], v[2]]
    };
    let stroke = hst_sim::swing::timing(counts(28), counts(29));
    let (strong_grades, strong_bias) = serve::timing(counts(30), counts(31), &stroke);
    let (weak_grades, weak_bias) = serve::timing(counts(32), counts(33), &stroke);
    let toss = |k: usize| {
        serve::toss_setup(&data.skeleton, &fifty_hz::file_rate(&data.motions[&k]), &data.motions[&(k + 2)])
    };
    let ((hand_over, racket_over), (hand_under, racket_under)) = (toss(motion::id::TOSS as usize), toss(motion::id::TOSS_UNDER as usize));
    ServeData {
        over: cm(65),
        under: cm(66),
        strong_grades,
        weak_grades,
        hand_over,
        hand_under,
        racket_over,
        racket_under,
        miss: Some([50, 30, 100]),
        strong_bias,
        weak_bias,
        reach: [cell(34), cell(35)],
        short_miss: hst_sim::ai::atof(row[54].as_bytes()),
        power: cell(12),
        low_power: cell(50),
        max_angle: 22.0,
    }
}

/// The timing balloons from the disc (`AZUMA/C_EFF/EFFCT.XB0`).
fn balloon_art(iso: &mut Iso, images: &mut Assets<Image>) -> [Handle<Image>; 4] {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let data = iso
        .read("AZUMA/C_EFF/EFFCT.XB0")
        .expect("effect archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    [
        Balloon::Bunny,
        Balloon::Turtle,
        Balloon::Note,
        Balloon::Sweet,
    ]
    .map(|b| {
        let e = arc
            .entries
            .iter()
            .find(|e| {
                e.name
                    .to_ascii_lowercase()
                    .ends_with(&b.texture().to_ascii_lowercase())
            })
            .expect("balloon texture");
        let bytes = arc.read(e).expect("balloon bytes");
        let mut pic = tim2::decode(&bytes)
            .expect("TIM2")
            .remove(0);
        let img = Image::new(
            Extent3d {
                width: pic.width,
                height: pic.height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            std::mem::take(&mut pic.rgba),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        // through the texture-replacement lookup, so an HD pack's balloon stands in
        let h = crate::textures::add_tim2(images, img, &pic);
        crate::asset_use::source(h.id(), &bytes, b.texture());
        h
    })
}

fn balloon_index(b: Balloon) -> usize {
    match b {
        Balloon::Bunny => 0,
        Balloon::Turtle => 1,
        Balloon::Note => 2,
        Balloon::Sweet => 3,
    }
}

/// Character 0's reach for the contact search: TParam.csv from the disc (reach base, reach, ideal stroke and
/// volley heights, smash window, handedness).
/// …and the middle of its smash window (m).
fn reach(iso: &mut Iso) -> Reach {
    let data = iso
        .read("PCDATA/PCDATA.XB")
        .expect("character archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    let e = arc
        .entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv"))
        .expect("TParam.csv");
    let csv = arc.read(e).expect("TParam.csv bytes");
    // header cells hold quoted line breaks; character rows are plain and start with their number
    let row = csv
        .split(|&b| b == b'\n')
        .find(|l| l.starts_with(b"0,"))
        .expect("character 0 row");
    let cols: Vec<&[u8]> = row.split(|&b| b == b',').collect();
    let num = |i: usize| {
        std::str::from_utf8(cols[i])
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .expect("TParam number")
    };
    let pair = |i: usize, k: usize| -> f32 {
        let s = std::str::from_utf8(cols[i]).expect("TParam cell");
        s.split('/')
            .nth(k)
            .and_then(|v| v.trim().parse().ok())
            .expect("TParam slash cell")
    };
    let right = cols[6].starts_with(&[0x89, 0x45]); // 右 (right) in Shift-JIS
    Reach {
        base: num(55),
        reach: (num(56) + num(57)) / 100.0,
        stroke_height: pair(63, 0) / 100.0,
        volley_height: pair(63, 1) / 100.0,
        smash_top: pair(64, 0) / 100.0,
        smash_bottom: pair(64, 2) / 100.0,
        smash_middle: pair(64, 1) / 100.0,
        // character 0's, as the game derives them from the skeleton at load; each player's own replaces them
        // (`skeleton_reach`)
        ahead: 0.484,
        smash_ahead: 0.3578,
        body_low: 0.5535,
        body_high: 0.5828,
        // character 0's timing grades (28-frame horizon); each player's own replace them (`reach_of`)
        grades: vec![
            0, 0, 4, 4, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4,
        ],
        hand: if right { 1.0 } else { -1.0 },
        // each player's own from its skeleton and motions (`skeleton_reach`)
        dive_arm: [[[0.0; 4]; 4]; 2],
    }
}

/// Character `n`'s reach for the contact search: `base` (character 0's measured contact offsets, body-shot widths,
/// grades and dive arm) with the character's own TParam reach centre, reach, ideal heights and smash window as the
/// game parses them, and the player's hand.
fn character_reach(base: &Reach, iso: &mut Iso, n: usize, hand: f32) -> Reach {
    reach_of(base, &tparam(iso, n), hand)
}

/// `character_reach` from a TParam.csv row.
fn reach_of(base: &Reach, row: &[String], hand: f32) -> Reach {
    let s = loco::ReachStats::from_tparam(&row.join(","));
    Reach {
        base: s.base,
        reach: s.reach,
        stroke_height: s.stroke_height,
        volley_height: s.volley_height,
        smash_top: s.smash[0],
        smash_bottom: s.smash[2],
        smash_middle: s.smash[1],
        hand,
        grades: swing::timing(s.after, s.before).0,
        ..base.clone()
    }
}

/// Character `n`'s smash top and the middle of its smash window (TParam column 64, m): the smash marker's heights.
fn smash_heights(iso: &mut Iso, n: usize) -> [f32; 2] {
    let data = iso
        .read("PCDATA/PCDATA.XB")
        .expect("character archive on disc");
    let arc = Archive::parse(&data).expect("xb archive");
    let e = arc
        .entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().ends_with("tparam.csv"))
        .expect("TParam.csv");
    let csv = arc.read(e).expect("TParam.csv bytes");
    let tag = format!("{n},");
    let row = csv
        .split(|&b| b == b'\n')
        .find(|l| l.starts_with(tag.as_bytes()))
        .expect("character row");
    let cell = row.split(|&b| b == b',').nth(64).expect("TParam smash cell");
    let v: Vec<f32> = std::str::from_utf8(cell)
        .expect("TParam cell")
        .split('/')
        .map(|v| v.trim().parse::<f32>().expect("TParam number") / 100.0)
        .collect();
    [v[0], v[1]]
}

/// Line margin, rally aim margins, scoreboard timing, the stage's collision world with the material table, the shot parameter table,
/// and the umpire.
#[allow(clippy::type_complexity)]
fn disc(
    iso: &mut Iso,
    stage: Option<u32>,
    umpire_n: u8,
) -> (
    (f32, hst_sim::shot::Margins),
    ScoreboardTiming,
    ((World, Vec<Material>), hst_sim::court::Motions),
    ShotParams,
    Umpire,
) {
    let (cnf, bin) = (
        iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"),
        iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"),
    );
    let game = hst_data::exe::Game::new(&cnf, &bin).expect("supported disc");
    let src = game.shot_params_at(build_rules::of(iso).hz());
    let params = ShotParams::build(&src.base, &src.kinds, &src.weights, src.middle_mix);
    // umpire `umpire_n` (`Args::umpire`), voice set a, English; off a stage her chair and the collision world (net, posts,
    // fences) are court 10's
    let n = stage.unwrap_or(10);
    let chair = court::umpire_chair(iso, n).unwrap_or([6.5156, -1.7712, -0.0109]);
    let umpire = Umpire::new(
        chair,
        game.umpire_side(n as usize),
        n as u8,
        game.umpire_words(0, umpire_n, 0),
        [0.0; 3],
    );
    let (lines, angle) = game.court_margins();
    (
        (game.line_margin(), hst_sim::shot::Margins { lines, angle }),
        game.scoreboard_timing(0, umpire_n),
        {
            let (world, motions) = court_load::moving(iso, n, crate::mods_court::OPEN.load(std::sync::atomic::Ordering::Relaxed));
            ((world, court::materials(&game)), motions)
        },
        params,
        umpire,
    )
}

/// Court `n`'s ambient sound emitters: the trigger creatures that only play sounds, each drawing its first gap.
/// They draw from the court's generator.
fn emitters(iso: &mut Iso, n: usize, players: u32, rng: &mut Mt) -> Vec<npc::Emitter> {
    let Some((list, plants)) = crate::court_layout(iso, n) else {
        return Vec::new();
    };
    let (cnf, bin) = (
        iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"),
        iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"),
    );
    let game = hst_data::exe::Game::new(&cnf, &bin).expect("supported disc");
    let mut roll = || rng.next();
    npc::spawn(
        &list,
        &plants,
        &game.npc_roster(n as u32),
        &game.walkers(n as u32),
        players,
    )
    .into_iter()
    .filter_map(|c| match c.kind {
        npc::Kind::Trigger(t) if npc::EMITTERS.contains(&t) => {
            let [x, y, z, _] = c.world[3];
            Some(npc::Emitter::new(t, game.emitter(t), [x, y, z], &mut roll))
        }
        _ => None,
    })
    .collect()
}

/// Character `c`'s serve tables, spins and side angles (see `Game::serve_tables`): the weak toss serves by the
/// `dw1` variant tables and records (weighted −0.5 on disc, −0.4545 for character 10).
fn serve_tables(iso: &mut Iso, params: &ShotParams, c: usize) -> [Vec<(Table, f32, f32)>; 2] {
    let r = params::record_of(c);
    let dw1 = serve_variant_weights(iso, c, 1);
    let turn = |rec: &[f32]| (params::spin(rec), hst_sim::ps2::mul(rec[params::field::SIDE], DEG));
    let base = character_tables(iso, c, "A", "serv", "", 4)
        .into_iter()
        .enumerate()
        .map(|(k, t)| (t, turn(params.record(0, k, r))))
        .map(|(t, (spin, side))| (t, spin, side));
    let weak = character_tables(iso, c, "B", "serv", "_dw1", 3)
        .into_iter()
        .enumerate()
        .map(|(k, t)| (t, turn(&params.variant(0, k, r, dw1[k]))))
        .map(|(t, (spin, side))| (t, spin, side));
    [base.collect(), weak.collect()]
}

/// Character `c`'s serve variant weights by kind for variant table `v` (0 `up1`, 1 `dw1`; 0 where none).
fn serve_variant_weights(iso: &mut Iso, c: usize, v: usize) -> [f32; 4] {
    let (cnf, bin) = (
        iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"),
        iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"),
    );
    let game = hst_data::exe::Game::new(&cnf, &bin).expect("supported disc");
    let mut w = [0.0; 4];
    for e in game.shot_variants(c).iter().filter(|e| e.class == class::SERVE as usize && e.uses[v] != 0) {
        w[e.kind] = e.weight;
    }
    w
}

/// Character `c`'s shot effects, and its special slice serve's `up1` table, spin and side angle when it has one.
fn serve_specials(iso: &mut Iso, params: &ShotParams, c: usize) -> (hst_data::exe::ShotEffects, Option<(Table, f32, f32)>) {
    let (cnf, bin) = (
        iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"),
        iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"),
    );
    let effects = hst_data::exe::Game::new(&cnf, &bin).expect("supported disc").shot_effects(c);
    let up1 = effects.up1_slice.then(|| {
        let data = iso.read(&format!("TRAJ/TRAJ{c:02}B.XB")).expect("trajectory archive on disc");
        let arc = Archive::parse(&data).expect("xb archive");
        let file = format!("tr_pc{c:02}_serv1_up1.dat");
        let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(&file)).expect("up1 slice serve table");
        let rec = params.variant(0, 1, params::record_of(c), serve_variant_weights(iso, c, 0)[1]);
        let table = Table::parse(&arc.read(e).expect("table bytes")).expect("16^3 table");
        (table, params::spin(&rec), hst_sim::ps2::mul(rec[params::field::SIDE], DEG))
    });
    (effects, up1)
}

/// The serve bends (the character bends this kind and the special condition holds): its aim keeps the box
/// margins unscaled.
/// `kind` is the one launched: a topspin the stick turned flat no longer bends.
fn serve_bent(g: &Game, who: usize, toss: Toss, kind: i32, grade: u8, offset: i32) -> bool {
    let bend = g.specials[who].0.bend;
    kind < 2 && bend[kind as usize] != 0.0 && hst_sim::shot::special(0, kind, toss == Toss::Strong, grade, offset)
}

/// A rally shot the character's special effect applies to (the special gate holds and `src`'s effect row for
/// this class and kind bends or curves: a clean stroke lob, a clean slice by a character with a rally-slice bend):
/// the court pull keeps its margins unscaled.
fn special_margins(g: &Game, src: usize, class: u8, kind: i32, grade: u8, offset: i32) -> bool {
    hst_sim::shot::has_effect(&g.specials[src].0, class, kind) && hst_sim::shot::special(class, kind, false, grade, offset)
}

/// The character's special-shot effect on this hit, as launched: (bend, curve, first-bounce turn). `src` is the
/// character whose shot is launched (a counter's is the incoming hitter's), `target` where the ball is sent.
fn shot_effect(g: &Game, who: usize, src: usize, class: u8, kind: i32, (branch, grade, offset): (u8, u8, i32), hit: V3, target: V3) -> (f32, f32, f32) {
    let strong = g.serving.toss == Some(Toss::Strong);
    if !hst_sim::shot::special(class, kind, strong, grade, offset) {
        return (0.0, 0.0, 0.0);
    }
    // a ground stroke or volley played with an odd motion (the other hand's side) bends the other way
    let flip = swing::launch_motion(branch, g.players[who].cmd.id as i32).0;
    hst_sim::shot::effect(&g.specials[src].0, class, kind, hit, target, g.players[who].hand < 0.0, flip)
}

pub fn setup(
    mut commands: Commands,
    args: Res<Args>,
    root: Query<Entity, With<GameSpace>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut bindposes: ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>,
    (match_rng, pads, weather): (Option<Res<MatchRng>>, Res<Pads>, Option<Res<crate::weather::Weather>>),
    mut gallery_used: Local<[bool; 4]>,
    match_mod: Option<Res<crate::mods::MatchMod>>,
    swap: Option<Res<hand_swap::SwapHands>>,
    handicaps: Option<Res<handicap::Handicaps>>,
    challenge: Option<Res<challenge_setup::Flags>>,
    mut fx_materials: Option<ResMut<Assets<effects::Fx>>>,
    first_server: Option<Res<first_server::FirstServer>>,
) {
    // the headless tests register only StandardMaterial: the effects get a store of their own
    let mut own_fx = None;
    let fx_materials: &mut Assets<effects::Fx> = match fx_materials.as_deref_mut() {
        Some(a) => a,
        None => own_fx.insert(Assets::default()),
    };
    hst_sim::shot::regen::install(); // M170: a 50 Hz disc's shot tables at 60 Hz (the match without the menus too)
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let art = balloon_art(&mut iso, &mut images);
    let (mut game, shot_params) = new_game(&mut iso, &args, match_rng.as_deref());
    game.challenge = challenge.as_deref().cloned().unwrap_or_default();
    first_server::apply(&mut game, first_server.as_deref());
    let n = game.players.len();
    // M183: the characters' motions play at the build's rate (the European program's 50 Hz rescale)
    let build = build_rules::of(&mut iso);

    let Ok(root) = root.single() else { return };
    // the characters on court, from the disc (each loaded once)
    let mut voices = Vec::new();
    let mut banks = Vec::new();
    let mut loaded: std::collections::HashMap<(usize, usize), std::sync::Arc<CharacterData>> =
        Default::default();
    for i in 0..n {
        // default line-up: player 1 is Carol (character 6), then characters 1, 2, 3
        let c = args.chars.get(i).copied().unwrap_or([6, 1, 2, 3][i]);
        let outfit = args.outfits.get(i).copied().unwrap_or(0);
        let modded = match_mod.as_deref().and_then(|m| m.get(i));
        let c = modded.map_or(c, |m| m.donor);
        let mod_data = modded.map(|m| mod_match::load(&mut iso, m, outfit, &mut meshes, &mut materials, &mut images, &mut bindposes));
        let mod_data = mod_data.map(|mut d| {
            if let Some(d) = std::sync::Arc::get_mut(&mut d) {
                fifty_hz::retime(d, build);
            }
            d
        });
        let data = mod_data.unwrap_or_else(|| disc_character(&mut loaded, &mut iso, c, outfit, build, &mut meshes, &mut materials, &mut images, &mut bindposes));
        load_player(&mut game, &mut iso, &shot_params, i, c, outfit, &data);
        // the a/b voice pick: 70/30 at random, players of one character kept apart (`rng::voice_bank`)
        let line_up: Vec<u32> = (0..n).map(|k| args.chars.get(k).copied().unwrap_or([6, 1, 2, 3][k]) as u32).collect();
        let drawn = game.rng.shared.r15() % 100 >= 70;
        banks.push(hst_sim::rng::voice_bank(&line_up, i, &banks, drawn));
        voices.push(voice_bank(&mut iso, c, n, game.stage as u32, banks[i]).map(std::sync::Arc::new));
        if let Some(m) = modded {
            mod_match::apply(&mut game, i, &mut iso, &shot_params, m, outfit, &mut voices);
        }
        hand_swap::apply(&mut game, i, swap.as_deref());
        handicap::apply(&mut game, &mut iso, match_mod.as_deref(), i, handicaps.as_deref());
        challenge_setup::apply(&mut game, &mut iso, i, c);
        // a CPU gets an AI object, and so does a human beside a CPU partner; making one restarts the AI generator
        // ponytail: who is human is taken from the pads at setup
        let cpu = |k: usize| pads.slot_of(k, n).is_none();
        if cpu(i) || n == 4 && cpu(i ^ 2) {
            game.rng.new_ai();
        }
        // the player object places itself
        game.rng.shared.next();
        game.serve_data.push(serve_data(&mod_match::row(&mut iso, match_mod.as_deref(), i, c), &data));
        serve_character(&mut iso, c, game.aim_stats[i], game.serve_data.last_mut().unwrap());
        game.data.push(data.clone());
        skeleton_reach::apply(&mut game.reaches[i], &data);
        let f = character::spawn(&mut commands, &data, root);
        commands
            .entity(f)
            .insert((Figure(i), effects::SwingTrail::default(), crate::cull::Never));
        commands.entity(f).insert(crate::shadow::players::OwnShadow);
        let look = (c, outfit, game.players[i].body.handicap, game.players[i].hand < 0.0);
        handicap::wear(&mut commands, &mut iso, f, &data, look, &mut meshes, &mut materials, &mut images);
    }
    cpu_override::apply(&mut game, &mut iso, match_mod.as_deref());
    build_rules::apply(&mut game, build_rules::of(&mut iso));
    match_sounds(&mut commands, &mut iso, &args, &mut game, &mut voices, &mut gallery_used);
    // the match starts (the sound manager's reseed), then its first point
    reseed_sound(&mut game);
    // the intro's lens flare ticks
    if weather.is_some_and(|w| w.today().weather < 2) {
        let ticks = hst_sim::rng::Rngs::intro_ticks_on_disc(&mut iso, game.stage as u32, build).expect("court intro files on disc");
        (0..ticks).for_each(|_| game.rng.flare_tick());
    }
    game.rng.new_point();
    game.humans = (0..n).map(|k| pads.slot_of(k, n).is_some()).collect();
    let draws = placement_draws(&mut game, false);
    doubles_ai::formations(&mut game, &draws);
    ai_setup::match_start(&mut game);
    commands.insert_resource(game);
    commands.insert_resource(VoiceBanks(voices));
    load_effects(&mut commands, &mut iso, root, &args, &mut meshes, fx_materials, &mut images, &mut bindposes);
    if let Some(a) = own_fx {
        commands.insert_resource(a);
    }
    spawn_ball(&mut commands, root, &mut iso, &mut meshes, &mut materials, &mut images);
    commands.spawn((
        DirectionalLight {
            illuminance: 9000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 12.0, -6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    spawn_balloons(&mut commands, &mut meshes, &mut materials, art, n);
}

/// The match before its characters: the rules, the court's data off the disc, the match's generators, the
/// players in place for the first serve. With the shot parameters the characters' tables are read from.
fn new_game(iso: &mut Iso, args: &Args, match_rng: Option<&MatchRng>) -> (Game, ShotParams) {
    let ((line_margin, margins), board, world, shot_params, umpire) = disc(iso, args.stage, args.umpire);
    let rules = Rules { sets: args.sets, games: args.games, ..if args.singles { SINGLES } else { DOUBLES } };
    let reach = reach(iso);
    let mut game = Game {
        rules,
        build: default(),
        serve_tables: default(),
        specials: default(),
        smash_tables: default(),
        smash_spins: Vec::new(),
        rally_tables: default(),
        rally_records: default(),
        timing: default(),
        timing_error: None,
        mis_hit: None,
        aim: Default::default(),
        smash_scatter: None,
        serve_data: default(),
        serving: Serving::default(),
        reach,
        flight: Flight::new(
            Ball {
                pos: [0.0; 3],
                vel: [0.0; 3],
                spin: 0.0,
            },
            [[0.0; 4]; 4],
            [[0.0; 4]; 4],
        ),
        shot: Shot::default(),
        offbeat: default(),
        prev_ball: [0.0; 3],
        players: vec![
            Player {
                stance: 3.0,
                hand: 1.0,
                ..Player::default()
            };
            rules.players as usize
        ],
        phase: Phase::Serve,
        last_hitter: -1,
        last_stroke: None,
        rally_due: false,
        since_hit: 0,
        hit_flight: Flight::new(Ball { pos: [0.0; 3], vel: [0.0; 3], spin: 0.0 }, [[0.0; 4]; 4], [[0.0; 4]; 4]),
        path_base: 0,
        score: Score::new(),
        rally: Rally::default(),
        shots: 0,
        last_sweet: false,
        match_stats: hst_sim::stats::Stats::new(),
        aim_stats: Vec::new(),
        line_margin,
        margins,
        post: None,
        deciding: None,
        post_press: false,
        board,
        world: world.0.into(),
        carts: carts::Carts::new(world.1),
        court: args.court.min(COURTS.len() - 1),
        message: String::new(),
        rng: match_rng.map_or_else(|| Rngs::new(Rand::default(), Mt::new(1)), |r| r.0.clone()),
        respark: None,
        effects_seed: effects_seed(),
        sounds: Vec::new(),
        whooshes: Vec::new(),
        lines: Vec::new(),
        bounces: default(),
        smashed: false,
        whistle: (false, 0),
        flight_sound: None,
        special_serve: false,
        cam: Camera::new(),
        prev_view: Camera::new().view,
        cam_cut: false,
        cam_owner: Some(0),
        cam_of: Vec::new(),
        pelvis: vec![vec![[0.0, 1.0]; 48]; rules.players as usize].into(),
        chars: vec![0; rules.players as usize],
        body_hit: None,
        body_heard_due: false,
        voices: vec![default(); rules.players as usize],
        first_serve: true,
        serve_called: [false; 4],
        data: default(),
        post_winner: 0,
        umpire,
        umpire_voice: 0,
        gallery: default(),
        errors: 0,
        gallery_game: false,
        cheers: Vec::new(),
        applause: None,
        emitters: Vec::new(),
        humans: Vec::new(),
        challenge: default(),
        jingle: None,
        music_hold: false,
        instant: default(),
        weather: 0,
        stage: args.stage.map_or(args.court, |s| s as usize) as u8,
        hit_effect: None,
        smash_heights: Vec::new(),
        swing_pace: Vec::new(),
        reaches: Vec::new(),
        under_min: Vec::new(),
        strong_hand: [1.0; 4],
        doubles_ai: default(),
        marks: Marks::default(),
        finish: default(),
    };
    // dev: `HST_TIEBREAK=1` opens the match in the set's tiebreak (to hear and see its score show)
    if std::env::var("HST_TIEBREAK").is_ok() {
        let s = &mut game.score;
        (s.games, s.set_games[0][0], s.set_games[1][0]) = ([rules.games; 2], rules.games, rules.games);
        (s.tiebreak, s.side, s.tiebreak_count) = (true, hst_sim::score::AD_COURT, 1);
    }
    reset_positions(&mut game);
    game.finish.new_point(&game.score, &game.rules);
    game.emitters = emitters(
        iso,
        args.stage.map_or(args.court, |s| s as usize),
        rules.players as u32,
        &mut game.rng.court,
    );
    (game, shot_params)
}

/// A disc character's models and motions, loaded once a match (`loaded`) however many players are it.
#[allow(clippy::too_many_arguments)]
fn disc_character(
    loaded: &mut std::collections::HashMap<(usize, usize), std::sync::Arc<CharacterData>>,
    iso: &mut Iso,
    c: usize,
    outfit: usize,
    build: hst_sim::build::Build,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    bindposes: &mut Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
) -> std::sync::Arc<CharacterData> {
    if let Some(d) = loaded.get(&(c, outfit)) {
        return d.clone();
    }
    let mut d = crate::preload::load_disc(iso, c, outfit, meshes, materials, images, bindposes).unwrap_or_else(|e| panic!("character {c}: {e}"));
    fifty_hz::retime(&mut d, build);
    let d = std::sync::Arc::new(d);
    loaded.insert((c, outfit), d.clone());
    d
}

/// Player `i`'s data off the disc for character `c`: hand, stats, AI, reach, shot and serve tables.
fn load_player(game: &mut Game, iso: &mut Iso, shot_params: &ShotParams, i: usize, c: usize, outfit: usize, data: &CharacterData) {
    let n = game.players.len();
    game.players[i].hand = character_hand(iso, c);
    game.players[i].stats = character_stats(iso, c);
    game.aim_stats.push(aim_stats(iso, c));
    game.players[i].ai = ai_params(iso, c, outfit, n == 4);
    game.players[i].ai_second = ai_second_toss(iso, c);
    game.players[i].body.stamina = game.players[i].stats.stamina;
    game.pelvis[i] = data.pelvis.clone();
    game.chars[i] = c as i32;
    game.finish.power.push(popups::power(iso, c));
    game.smash_heights.push(smash_heights(iso, c));
    game.reaches.push(character_reach(&game.reach, iso, c, game.players[i].hand));
    game.under_min.push(loco::ReachStats::from_tparam(&tparam(iso, c).join(",")).under_min);
    game.serve_tables
        .push(serve_tables(iso, shot_params, c));
    game.specials.push(serve_specials(iso, shot_params, c));
    game.rally_tables.push(rally_tables(iso, c));
    game.timing.push(timing::load(iso, shot_params, c));
    game.rally_records.push(std::array::from_fn(|v| {
        std::array::from_fn(|k| shot_params.record(v + 1, k, params::record_of(c)).try_into().unwrap())
    }));
    game.smash_tables.push(character_tables(iso, c, "B", "smsh", "", 2));
    game.smash_spins.push(std::array::from_fn(|k| params::spin(shot_params.record(3, k, params::record_of(c)))));
}

/// The match's sound banks: the umpire's voice, the jingles and music, the gallery, the court's effects.
fn match_sounds(
    commands: &mut Commands,
    iso: &mut Iso,
    args: &Args,
    game: &mut Game,
    voices: &mut Vec<Option<std::sync::Arc<SoundBank>>>,
    gallery_used: &mut [bool; 4],
) {
    // her voice bank in slot 5 (`VoiceBanks` holds slots 1..)
    voices.resize(4, None);
    voices.push(umpire_bank(iso, args.umpire, 0).map(std::sync::Arc::new));
    // the jingles (slot 8: `jig_00` in a match) and, with `--music`, the court's BGM (`bgmg_NN`; `bgmg_14` off the
    // 11 courts)
    let stage = game.stage as usize;
    let bgm = if (1..=11).contains(&stage) {
        format!("bgmg_{stage:02}")
    } else {
        "bgmg_14".into()
    };
    commands.insert_resource(MusicBanks {
        jingles: SoundBank::load(iso, "SND/JGL/JIG_00.XB", "data/sound/JINGLE/jig_00.hd")
            .map(std::sync::Arc::new),
        bgm: args
            .music
            .then(|| SoundBank::music(iso, "Court", &bgm))
            .flatten()
            .map(|(b, mid)| (std::sync::Arc::new(b), mid)),
    });
    // the hit-spark table and the gallery bank (slot 6), drawn before the sound manager is made
    // the used banks live as long as the sound manager (the whole run), so a later setup skips the banks played
    let pick = game.rng.setup_gallery(gallery_used);
    let gallery = crate::audio::gallery_bank(iso, game.stage as usize, pick).map(std::sync::Arc::new);
    // B678: the gallery times its "This is it!" (program 9 keys 0, 1) and match-end (3, 4) takes by ticks
    if let Some(b) = &gallery {
        let take = |program, key| sound::Play { slot: 6, program, key, volume: 0x4c, speed: 1.0 };
        let t = Sound::take_ticks(iso, b, &[take(sound::THIS_IS_IT, 0), take(sound::THIS_IS_IT, 1), take(3, 0), take(4, 0)]);
        game.gallery.lengths([t[0], t[1]], [t[2], t[3]]);
    }
    commands.insert_resource(crate::audio::GalleryBank(gallery));
    // the match's court's effects (the app's start loaded the menu's court 0, which has none)
    commands.insert_resource(crate::audio::court_bank(iso, stage));
}

/// The hit, spark, trail, flight, marker and bounce effects.
#[allow(clippy::too_many_arguments)]
fn load_effects(
    commands: &mut Commands,
    iso: &mut Iso,
    root: Entity,
    args: &Args,
    meshes: &mut Assets<Mesh>,
    fx_materials: &mut Assets<effects::Fx>,
    images: &mut Assets<Image>,
    bindposes: &mut Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>,
) {
    let impacts = effects::load(
        iso,
        commands,
        root,
        meshes,
        fx_materials,
        images,
        bindposes,
    )
    .expect("hit effects")
    .for_build(build_rules::of(iso));
    commands.insert_resource(impacts);
    let sparks = effects::load_sparks(
        iso,
        commands,
        root,
        meshes,
        fx_materials,
        images,
    )
    .expect("hit sparks");
    commands.insert_resource(sparks);
    let trails = effects::load_trails(
        iso,
        commands,
        root,
        meshes,
        fx_materials,
        images,
    )
    .expect("swing trails");
    commands.insert_resource(trails);
    let flight = effects::load_flight(
        iso,
        commands,
        root,
        meshes,
        fx_materials,
        images,
    )
    .expect("ball flight");
    commands.insert_resource(flight);
    let stage = args.stage.map_or(args.court, |s| s as usize);
    let marks = effects::load_marks(
        iso,
        commands,
        root,
        meshes,
        fx_materials,
        images,
        bindposes,
    )
    .expect("landing markers")
    .for_build(build_rules::of(iso));
    commands.insert_resource(marks);
    let bounce = effects::load_bounce(
        iso,
        stage,
        commands,
        root,
        meshes,
        fx_materials,
        images,
        bindposes,
    )
    .expect("bounce effects")
    .for_build(build_rules::of(iso));
    commands.insert_resource(bounce);
}

fn spawn_ball(
    commands: &mut Commands,
    root: Entity,
    iso: &mut Iso,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    // the game's ball (`ball1.mdl`, radius 0.0325) and its shadow (`ballshadow.mdl`); their scales, and the outline,
    // are ball_shadow's
    let game_xb = iso.read("CMN/GAME.XB").expect("ball archive on disc");
    let mut part = |name: &str, view| {
        let e = commands
            .spawn((
                view,
                Transform::default(),
                Visibility::default(),
            ))
            .id();
        for (_, parts) in crate::models(&game_xb, |n| n.ends_with(name), images) {
            for (mesh, material) in parts {
                commands.entity(e).with_child((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(materials.add(material)),
                ));
            }
        }
        commands.entity(root).add_child(e);
        e
    };
    let ball = part("ball1.mdl", BallView(false));
    part("ballshadow.mdl", BallView(true));
    commands.entity(ball).insert(crate::shade::Ball);
}

fn spawn_balloons(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, art: [Handle<Image>; 4], n: usize) {
    // one balloon billboard per player (world space, turned to the camera every frame)
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    for i in 0..n {
        let m = materials.add(StandardMaterial {
            base_color_texture: Some(art[0].clone()),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            BalloonView(i, m.clone()),
            Mesh3d(quad.clone()),
            MeshMaterial3d(m),
            Transform::default(),
            Visibility::Hidden,
            crate::twin_view::Billboard::TURNED,
        ));
    }
    commands.insert_resource(BalloonArt(art));
}

/// Put every player where the original does for the next serve (`serve_placement`) and the ball in the server's hand.
fn reset_positions(g: &mut Game) {
    for i in 0..g.players.len() {
        let (stance, hand, stats) = (g.players[i].stance, g.players[i].hand, g.players[i].stats);
        let at = serve_placement(
            i as i32,
            &g.score,
            g.rally.faults,
            stance,
            g.players[i].formation,
            g.score.swapped,
        );
        let end = at.facing;
        // stamina is full again every point
        let body = loco::Body { handicap: g.players[i].body.handicap, build: g.build, ..loco::Body::new(at.pos, end, &stats) };
        // the AI keeps its row and whether its team has hit yet across points
        let ai = (g.players[i].ai, g.players[i].ai_hit);
        let mind = g.players[i].ai_mind;
        // and its character's strong-toss chance on a second serve
        let second = g.players[i].ai_second;
        let formation = g.players[i].formation;
        // a doubles AI keeps its serve history across points (its point set-up decides, `doubles_ai::point_setup`)
        let serves = g.players[i].ai_serves;
        // the placement ends an emote still playing from the point before, and cuts its line
        if g.players[i].emote > 0 {
            g.lines.push(emote::Line::Cut(i));
        }
        g.players[i] = Player {
            pos: at.pos,
            prev: at.pos,
            end,
            facing: base_yaw(end),
            prev_facing: base_yaw(end),
            stance,
            hand,
            home: at.pos,
            stats,
            body,
            ..Player::default()
        };
        (g.players[i].ai, g.players[i].ai_hit) = ai;
        g.players[i].ai_mind = mind;
        g.players[i].ai_second = second;
        g.players[i].formation = formation;
        if g.players.len() == 4 {
            g.players[i].ai_serves = serves;
        }
    }
    // with more than one human the camera keeps its end through changes of ends; only solo games turn it
    if g.humans.iter().filter(|&&h| h).count() <= 1 && !challenge_setup::keeps_end(g) {
        g.cam.turned = g.cam_owner.is_some_and(|i| g.players[i].pos[2] > 0.0);
    }
    g.cam.cut();
    g.cam_cut = true;
    g.serving = Serving::default();
    let s = &g.players[g.score.server as usize];
    let ball = [s.pos[0] + 0.3, -1.0, s.pos[2]];
    let last = g.flight;
    g.flight = Flight::new(
        Ball {
            pos: ball,
            vel: [0.0; 3],
            spin: 0.0,
        },
        [[0.0; 4]; 4],
        [[0.0; 4]; 4],
    );
    g.flight = last.relaunch(g.flight);
    g.prev_ball = ball;
}

/// Entering the change-ends phase puts everyone where the next serve has them, as the original's placement on
/// that phase's entry: the score and rally are advanced on copies, as `next_point` does when the phase ends.
fn change_ends_placement(g: &mut Game) {
    let (score, rally) = (g.score.clone(), g.rally);
    g.score.next_point(&g.rules);
    g.rally.next_point();
    reset_positions(g);
    (g.score, g.rally) = (score, rally);
}

/// Figure yaw squarely facing the other end (yaw 0 faces −z).
fn base_yaw(end: f32) -> f32 {
    if end > 0.0 { std::f32::consts::PI } else { 0.0 }
}

/// The match's generators as the match setup leaves them (main.rs draws the weather schedule from the shared one).
#[derive(Resource)]
pub struct MatchRng(pub Rngs);

pub fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad, Option<&Name>)>,
    mut pads: ResMut<Pads>,
    bind: Res<controls::Bindings>,
    mut held: ResMut<controls::PadSlots>,
    // each pad's right-stick flick last frame: a held flick emotes once
    mut flicked: Local<std::collections::HashMap<Entity, u8>>,
) {
    use controls::Action as A;
    let mut now = [SlotPad::default(); 4];
    let dirs = [(A::Up, loco::pad::UP), (A::Down, loco::pad::DOWN), (A::Left, loco::pad::LEFT), (A::Right, loco::pad::RIGHT)];
    let shots = [(A::Normal, 0), (A::Cut, 1), (A::Lob, 3)];
    // the keyboard drives its own seat (1P without `--pads`)
    let mut kb = SlotPad::default();
    for (a, d) in dirs {
        if bind.key_pressed(&keys, a) {
            kb.dpad |= d;
        }
    }
    kb.shot = shots
        .into_iter()
        .find(|(a, _)| bind.key_just_pressed(&keys, *a))
        .map(|(_, kind)| kind);
    kb.serve = bind.key_just_pressed(&keys, A::Replay);
    kb.emote = emote::KEYS.iter().position(|a| bind.key_just_pressed(&keys, *a)).map(|d| d as u8);
    if let Some(k) = held.keys() {
        now[k] = kb;
    }
    // controllers keep their slot while connected (`controls::PadSlots`); new ones fill the first free slot
    let mut list: Vec<_> = gamepads
        .iter()
        .filter(|(_, g, _)| controls::readable(g))
        .map(|(e, ..)| e)
        .collect();
    list.sort();
    // B516: the keyboard's seat takes only an on-screen pad, never an idle real one
    let touch: Vec<_> = gamepads.iter().filter(|(_, _, n)| n.is_some_and(|n| emote::is_touch(n))).map(|(e, ..)| e).collect();
    held.update_with(&list, &touch);
    for (slot, e) in held.0.iter().enumerate() {
        let Some(Ok((e, g, name))) = e.map(|e| gamepads.get(e)) else {
            continue;
        };
        let s = &mut now[slot];
        s.stick += pad_stick(g.left_stick());
        for (a, d) in dirs {
            if bind.pad_pressed(g, a) {
                s.dpad |= d;
            }
        }
        s.shot = s.shot.or(shots
            .into_iter()
            .find(|(a, _)| bind.pad_just_pressed(g, *a))
            .map(|(_, k)| k));
        s.serve |= bind.pad_just_pressed(g, A::Replay);
        let flick = emote::flick(g.right_stick());
        let new_flick = flick.filter(|d| flicked.get(&e) != Some(d));
        match flick {
            Some(d) => flicked.insert(e, d),
            None => flicked.remove(&e),
        };
        s.emote = s.emote.or(emote::bound(g, &bind)).or(new_flick).or(emote::touch(g, name));
    }
    pads.connected = held.connected();
    for (slot, n) in pads.slots.iter_mut().zip(now) {
        slot.stick = n.stick;
        slot.dpad = n.dpad;
        if n.shot.is_some() {
            slot.shot = n.shot;
        }
        slot.serve |= n.serve;
        if n.emote.is_some() {
            slot.emote = n.emote;
        }
    }
}

/// Launch a serve (class 0), stroke (class 1) or smash (class 3) of `kind` by player `who` from the ball's position toward
/// `target`, along the game's trajectory tables.
/// `branch`, `grade` and `offset` are the swing's (branch code, timing grade and offset) for the hit sounds.
fn strike(
    g: &mut Game,
    who: usize,
    class: u8,
    kind: i32,
    target: V3,
    (branch, grade, offset): (u8, u8, i32),
) {
    // one hit per team per ball, as the original: only the other team's ball can be struck (see `theirs`)
    debug_assert!(
        class == class::SERVE || g.last_hitter < 0 || g.last_hitter & 1 != who as i32 & 1,
        "player {who} struck its own team's ball"
    );
    let at = g.flight.ball.pos;
    let weak = (g.serving.toss == Some(Toss::Weak) && serve::dw1(&g.serve_data[who])) as usize;
    // a slow contact's mis-hit roll; a framed hit lobs to a wild spot
    let miss = g.mis_hit.take().filter(|_| class == class::STROKE || class == class::VOLLEY);
    let framed = miss.filter(|m| m.wild).map(|_| timing::wild(g, who));
    g.players[who].framed = framed.is_some();
    let (kind, target) = framed.map_or((kind, target), |f| (kind::LOB, f.0));
    // launched as a volley (class 2: the volley tables and bounds, the high-ball blend), as the original
    let inside_high = swing::high_volley(branch, kind, framed.is_some(), g.players[who].aim_from[1], -at[1]);
    // so is a framed hit's lob (M183a1: the EU match's two off a ground stroke)
    let class = if inside_high || framed.is_some() { class::VOLLEY } else { class };
    let power_gap = g.finish.strike(who, branch, kind, offset, g.players.len(), inside_high);
    // a counter launches from the incoming hitter's tables and shot record, as the original
    let src = match power_gap {
        Some(_) if g.last_hitter >= 0 => g.last_hitter as usize,
        _ => who,
    };
    // a rally shot's aim is pulled inside the lines before anything uses it (the timing scatter comes after): a
    // smash with a negative blend takes its low margins, a special shot keeps them unscaled
    let target = if class == class::SERVE {
        target
    } else {
        let doubles = g.rules.players > 2;
        let low = class == class::SMASH && g.smash_scatter.is_some_and(|s| s.2 < 0.0);
        let special = special_margins(g, src, class, kind, grade, offset);
        g.margins.inside(class, kind, low, doubles, g.chars[src] as usize, special, at, target)
    };
    let error = g.timing_error.take().or(framed.map(|_| swing::TimingError::default()));
    let timed = error.filter(|_| class == class::STROKE || class == class::VOLLEY).map(|e| {
        timing::launch(g, who, src, class, kind, (branch, grade), e, framed.map(|f| (f.1, f.2)), power_gap.is_some(), at, target)
    });
    let target = timed.as_ref().map_or(target, |t| t.target);
    // a smash's timing scatter, its table looked up from the aim (see `timing::smash`)
    let smash = g.smash_scatter.take().filter(|_| class == class::SMASH).map(|(sx, sz, _)| (target, serve::scatter_along(sx, sz, at, target)));
    let target = smash.map_or(target, |(t, sc)| [hst_sim::ps2::add(t[0], sc[0]), t[1], hst_sim::ps2::add(t[2], sc[2])]);
    let sent = if class == class::SERVE {
        let s = g.serving.scatter;
        [hst_sim::ps2::add(target[0], s[0]), target[1], hst_sim::ps2::add(target[2], s[2])]
    } else {
        target
    };
    let effect = shot_effect(g, who, src, class, kind, (branch, grade, offset), at, sent);
    let launched = if class == class::SERVE {
        // the special slice serve flies by its up1 table
        let (table, spin, side) = match &g.specials[who].1 {
            Some(up1) if kind == kind::SLICE && effect.0 != 0.0 => up1,
            _ => &g.serve_tables[who][weak][kind as usize],
        };
        serve::launch(
            table,
            kind == kind::UNDERHAND,
            hst_sim::ball::Params::default().radius,
            at,
            target,
            g.serving.scatter,
            (*spin, *side, g.players[who].hand < 0.0),
            effect.0,
        )
    } else {
        let l = if let Some((aim, sc)) = smash {
            lookup(&g.smash_tables[who][kind as usize], &Bounds::smash(kind), [hst_sim::ps2::sub(at[0], sc[0]), at[1], hst_sim::ps2::sub(at[2], sc[2])], aim)
        } else if class == class::SMASH {
            lookup(
                &g.smash_tables[who][kind as usize],
                &Bounds::smash(kind),
                at,
                target,
            )
        } else if let Some(t) = &timed {
            t.lookup
        } else {
            rally_lookup(g, src, class, kind, at, target)
        };
        let l = hst_sim::shot::Lookup { elevation: hst_sim::ps2::mul(l.elevation, miss.map_or(1.0, |m| m.scale)), ..l };
        rally_launch(class, at, target, &l)
    };
    let vel = launched.vel;
    g.shot = Shot {
        class,
        kind,
        curve_frames: launched.frames,
        wind: [launched.wind[0], launched.wind[1], launched.wind[2]],
        ..Shot::default()
    };
    (g.shot.bend, g.shot.curve, g.shot.bounce_turn) = effect;
    let side = hst_sim::shot::side_axis(at, sent);
    g.shot.side = [side[0], side[1], side[2]];
    g.shots += 1;
    // B69: a lock that comes due after the point's call (a fault's receiver, before the reaction message cancels it)
    // still hits, but the point stays over: the original's hit check runs only in the rally phase
    let live = g.phase != Phase::Post;
    if live {
        g.rally.on_hit(
            g.shots,
            who as i32,
            g.score.server,
            g.score.receiver,
            g.flight.contacts,
        );
    }
    let hit = sound::Hit {
        power_gap,
        branch,
        grade,
        offset,
        kind,
        hits: g.shots,
        strong_toss: g.serving.toss == Some(Toss::Strong),
        solo: g.rules.players == 1,
        // the sound generator's bit is drawn only for an unclean stroke (not a smash or drop)
        random_bit: branch != branch::SMASH && kind != kind::DROP && !swing::grade::clean(grade) && g.rng.sound.bit(),
        framed: framed.is_some(),
        dull: miss.is_some_and(|m| m.dull) && g.build.dull_flag(),
        build: g.build,
    };
    g.sounds
        .extend(sound::hit_sounds(&hit).into_iter().map(|p| (p, at)));
    let n = g.players.len() as u32;
    // the launch's fresh random (read only by the close-up camera's quiet-stroke shout)
    g.rng.shared.next();
    if let Some(program) =
        sound::stroke_shout(&hit, g.chars[who], n, || g.rng.shared.r15() % 100)
    {
        let r = g.rng.shared.r15();
        let shout = g.voices[who].shout(who, program, n, r);
        g.whooshes.push((0, who, shout));
    }
    g.smashed = branch == branch::SMASH && g.rules.players > 1;
    g.last_sweet = branch != branch::DIVE && offset.abs() < 2;
    g.instant.timing[who] = offset;
    match_stats::hit(g, who, branch, grade, offset);
    flight_sound(g, who, &hit, class, vel);
    g.whistle = if g.flight_sound.is_some() {
        (true, g.whistle.1 + 1)
    } else {
        (false, g.whistle.1)
    };
    let spin = match class {
        class::SERVE => launched.spin,
        class::SMASH => g.smash_spins[who][kind as usize],
        _ => match timed.as_ref().and_then(|t| t.record) {
            Some(r) => record_spin(g, &r, class, kind, at, target),
            None => rally_spin(g, src, class, kind, at, target),
        },
    };
    // the ball launch's two uniforms (kept on the ball; only offbeat rule 1 reads them)
    let irregular = offbeat::launch(g);
    let last = g.flight;
    // the hit leaves the ball's contact frame as its last touch left it: a plane step with no slide reads it (M183a1:
    // a volley into the net player's body)
    g.flight = Flight::struck(Ball { pos: at, vel, spin }, launched.frame, last.contact);
    g.flight = last.relaunch(g.flight);
    g.flight.irregular = irregular;
    ai_heard_hit(g, who, branch, vel);
    // ponytail: practice's (one player) side pick between candidates and its red-marker timeout aren't ported
    g.marks.red = (g.rules.players == 1 || g.shots > 1).then_some([target[0], target[2]]);
    g.marks.serve_red = g.marks.red.xor(g.build.marker_on_serve().then_some([target[0], target[2]]));
    // each receiving human with its own character's heights; not on the serve (the game sets the search up from
    // the serve return on, or in practice); a lob onto bots too (B507, ours)
    let heights = smash_marker::receivers(g, who, class == class::STROKE && kind == kind::LOB);
    g.marks.smash = (!heights.is_empty() && (g.rules.players == 1 || g.shots > 1)).then(|| {
        let mut f = g.flight;
        let mut path = vec![path_entry(&f)];
        for _ in 0..14 {
            f.step(&g.shot, &COURTS[g.court]);
            path.push(path_entry(&f));
        }
        (SmashSearch::of(&heights), path, f)
    });
    g.marks.fresh = true;
    g.hit_effect = Some(effects::Hit {
        kind,
        smash: class == class::SMASH,
        pos: at,
        vel,
    });
    let hitter_far = g.players[who].end < 0.0;
    g.flight.lines = Some(Lines {
        shots: g.shots,
        doubles: g.rules.players > 2,
        side: g.score.side,
        hitter_far,
        margin: g.line_margin,
    });
    g.prev_ball = at;
    g.last_hitter = who as i32;
    g.since_hit = 0;
    g.hit_flight = g.flight;
    g.path_base = 0;
    if live {
        g.phase = Phase::Rally;
        g.umpire.rally();
    }
    doubles_ai::heard(g, msg::HIT);
    cancel_locks(g, Some(who));
}

/// The server's turn while the serve is set up, as the original: before the toss the server stands or walks
/// along the baseline (stick mostly sideways); a shot button tosses (topspin: strong toss, lob: underhand,
/// others: weak toss) and the ball leaves the hand on the toss animation's release frame; a press while it is
/// in the air (topspin/slice, or lob for an underhand toss) locks the swing onto the contact frame the serve
/// search finds — the timing grade there decides the balloon and, for a strong toss, how far the aim is thrown
/// off. No contact in reach is a whiff; a toss that lands is simply tossed again.
fn serve_turn(g: &mut Game, i: usize, stick: Vec2, press: Option<i32>) {
    let (pos, end) = (g.players[i].pos, g.players[i].end);
    // standing still unless this tick walks
    g.players[i].prev = pos;
    let mut s = g.serving;
    let Some(toss) = s.toss else {
        if let Some(k) = press {
            s.toss = Some(match k {
                0 => Toss::Strong,
                3 => Toss::Under,
                _ => Toss::Weak,
            });
            s.t = 0;
            g.players[i].stance = pos[0].abs();
            serve_call(g, i, s.toss.unwrap());
        } else {
            // walk the baseline: a human by the pad's run direction (its dead square, camera flip), a bot by its stick
            let walk = if g.humans.get(i) == Some(&true) {
                pad_run(g, i, g.players[i].aim, g.players[i].dpad)
            } else {
                stick
            };
            let doubles = g.rules.players > 2;
            let p = &mut g.players[i];
            let (x, m) = loco::serve_walk_in(pos[0], [walk.x, walk.y], end, g.score.side, doubles, p.hand, g.build);
            p.stride += (x - pos[0]).abs() * 9.0;
            p.pos[0] = x;
            set_motion(p, m, 1.0, true, None);
        }
        s.t += 1;
        g.serving = s;
        hold_ball(g);
        g.players[i].serve_anim = Some(0.0);
        return;
    };
    s.t += 1;
    if !s.tossed {
        g.serving = s;
        if !toss_released(g, s.t) {
            hold_ball(g);
        } else {
            let (hand, apex) = serve::toss_points(&g.serve_data[i], toss, &player_matrix(&g.players[i]));
            let last = g.flight;
            g.flight = Flight::new(
                Ball {
                    pos: hand,
                    vel: serve::toss_velocity_in(hand, apex, g.build.toss_gravity()),
                    spin: 0.1,
                },
                rows4([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
                rows4([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
            );
            g.flight = last.relaunch(g.flight);
            g.shot = Shot::default();
            // a fresh path: last point's net/special count would read the toss as bounced and whiff every swing
            g.path_base = 0;
            g.prev_ball = hand;
            g.serving.tossed = true;
            toss_draws(g);
            toss_heard(g);
        }
        g.players[i].serve_anim = Some(0.35 * (s.t as f32 / g.build.toss_release()).min(1.0));
        return;
    }
    match s.swing {
        None if !s.whiffed => {
            let allowed = matches!((toss, press), (Toss::Under, Some(3)) | (Toss::Strong | Toss::Weak, Some(0 | 1)));
            if allowed {
                g.players[i].missed = false;
                g.doubles_ai.unmark(i);
                doubles_ai::claim(g, i);
                let grades = g.serve_data[i].grades(toss).to_vec();
                let path = predicted_path(g, grades.len());
                match serve::search(&g.serve_data[i], toss, &path) {
                    Some(k) => {
                        serve_ik_start(g, i, toss, k, path[k].pos);
                        let kind = if toss == Toss::Under {
                            3
                        } else {
                            press.unwrap_or(0)
                        };
                        let (grade, offset) = offbeat::sweet(g, i, grades[k], k as i32 - SWEET_FRAME);
                        s.swing = Some(ServeSwing { left: k as u32, frames: k as u32, offset, grade, kind, from: pos });
                        whoosh(g, i, 0, kind);
                    }
                    None => {
                        s.whiffed = true;
                        s.whiff_t = s.t;
                    }
                }
                // the swing starting, struck or whiffed, asks the match for the rally phase
                g.rally_due = true;
            }
        }
        Some(mut sw) => {
            sw.left = sw.left.saturating_sub(1);
            s.swing = Some(sw);
        }
        None => {}
    }
    g.serving = s;
    if serve_whiff(g, i) {
        return;
    }
    // swing animation: wind up to contact, follow through
    g.players[i].serve_anim = Some(match s.swing {
        Some(sw) => 0.35 + 0.3 * (1.0 - sw.left as f32 / sw.frames.max(1) as f32),
        None if s.whiffed => 0.9,
        None => 0.35,
    });
    if let Some(sw) = s.swing.filter(|sw| sw.left == 0) {
        let aim = if pads_aim(g, i) {
            stick
        } else {
            ai_stick(g.serving.bot_aim)
        };
        let coins = || g.rng.shared.bit();
        let d = &g.serve_data[i];
        let (target, miss) = serve::target(
            d,
            toss,
            sw.offset,
            sw.grade,
            sw.from,
            end,
            g.score.side,
            g.rules.players > 2,
            [aim.x, aim.y],
            coins,
        );
        let aimed = target;
        let hit = g.flight.ball.pos;
        // the stick toward the net turns a topspin serve flat, before the bend is tested on the kind
        let sw = ServeSwing {
            kind: hst_sim::shot::stick_kind(branch::SERVE, sw.kind, [aim.x, aim.y], end),
            ..sw
        };
        let target = serve::inside(sw.from[0], hit, target, serve_bent(g, i, toss, sw.kind, sw.grade, sw.offset));
        let error = serve::depth_error(
            d,
            toss,
            (sw.offset + SWEET_FRAME) as usize,
            sw.grade,
            -hit[1],
        );
        g.serving.scatter = serve::scatter(d, toss, miss, error, hit, target);
        doubles_ai::aimed(g, i, aimed);
        debug!(
            "player {i} serve {toss:?} kind {}: offset {} grade {} -> {target:?}",
            sw.kind, sw.offset, sw.grade
        );
        g.players[i].balloon = serve::balloon(sw.grade, sw.offset, false).map(|b| (b, 0));
        g.players[i].serve_anim = None;
        strike(g, i, class::SERVE, sw.kind, target, (branch::SERVE, sw.grade, sw.offset));
        g.finish.strong = toss == Toss::Strong;
        // the serve stays timed as the original's, a paced mod's too (`stroke_pace`)
        let pace = motion::stroke_pace(branch::SERVE, swing_pace(g, i));
        let p = &mut g.players[i];
        p.served = Some(0);
        p.recover = motion::paced(motion::serve_recovery(toss == Toss::Strong, sw.kind), pace);
        // the swing plays on at speed 1 from contact
        set_motion(p, motion::serve_swing(toss == Toss::Under, 1).0, pace, false, None);
        serve_ik_tick(g, i);
        g.serving = Serving::default();
        return;
    }
    // a toss that comes down untouched (or after a whiff) is tossed again
    if g.flight.bounces > 0 {
        g.serving = Serving {
            t: 0,
            ..Serving::default()
        };
        hold_ball(g);
    }
    if s.swing.is_some() {
        serve_ik_tick(g, i);
    }
}

/// The serve's contact IK, solved at the swing press for the path point it hits at (`ball`, `k` frames on): the
/// arm reaches for it over the countdown and an overhead serve steps the body toward it (the underhand one only
/// turns the arm). The jump the overhead solve also gives isn't applied: the port keeps players on the ground.
fn serve_ik_start(g: &mut Game, i: usize, toss: Toss, k: usize, ball: [f32; 3]) {
    let under = toss == Toss::Under;
    let Some(d) = g.data.get(i).cloned() else { return };
    let Some(clip) = d.motions.get(&(motion::serve_swing(under, 0).0 as usize)) else { return };
    let arm = serve::serve_arm(&d.skeleton, clip, d.paths.get(&(motion::id::SERVE as usize)), under);
    let p = &mut g.players[i];
    let pos = [p.pos[0], p.pos[1], p.pos[2], 1.0];
    // the second size factor is 1 in normal play, as the strokes' solve
    let (contact, scale) = ([ball[0], ball[1], ball[2], 1.0], [p.end, 1.0]);
    let solve = if under {
        serve::underhand_solve(&arm, contact, pos, scale)
    } else {
        serve::overhead_solve(&arm, contact, pos, scale).0
    };
    // the countdown is the IK's frame count as it is, from 0 (a stroke's goes through `ik_frames`)
    p.ik = Some(ArmIk { solve, frames: k as i32, n: 0, on: true, free: !under, pos0: pos, seen: pos });
}

/// The serve IK's frame, after the serve's own (the press tick too, at weight 0; the contact tick before the hit's
/// ramp-down, which `advance_stroke` runs on): as a stroke's, kept from the partner unless the server holds the claim
/// (from its swing's start to the serve's hit).
fn serve_ik_tick(g: &mut Game, i: usize) {
    let mate = doubles_ai::stroke_mate(g, i);
    let p = &mut g.players[i];
    let end = p.end;
    let Some(ik) = p.ik.as_mut() else { return };
    let mut pos = [p.pos[0], p.pos[1], p.pos[2], 1.0];
    let (w, _) = ik.tick(&mut pos, |at, d| {
        let to = loco::mover([at[0], at[1], at[2]], [d[0], d[1], d[2]], end, mate, false);
        let free = to[0] == hst_sim::ps2::add(at[0], d[0]) && to[2] == hst_sim::ps2::add(at[2], d[2]);
        ([to[0], to[1], to[2], at[3]], free)
    });
    p.arm = Some((ik.solve.quats, w));
    p.pos = [pos[0], pos[1], pos[2]];
}

/// The server's whiffed serve swing, as the original: the swing plays on and turns into its miss motion after its
/// contact pose, `SWEET_FRAME` + 1 ticks after the press, with the miss shout (never muted by an earlier whiff); the
/// press already started the rally, so the toss landing untouched is called out with no shot struck, a fault
/// (`Rally::check`), not tossed again. Whether the serve was whiffed (`serve_turn` stops there).
fn serve_whiff(g: &mut Game, i: usize) -> bool {
    let s = g.serving;
    if !s.whiffed {
        return false;
    }
    g.players[i].serve_anim = Some(0.9);
    // the tick after the swing's contact pose, as its miss motion starts
    if s.t == s.whiff_t + SWEET_FRAME as u32 + 1 {
        let r = g.rng.shared.r15();
        let shout = g.voices[i].shout(i, sound::WHIFF_SHOUT, g.players.len() as u32, r);
        g.whooshes.push((0, i, shout));
    }
    // once the fault is called the point is over: the toss lying on the court doesn't call it again
    if g.flight.bounces > 0 && matches!(g.phase, Phase::Serve | Phase::Rally) {
        g.flight.call = hst_sim::judge::Call::Out;
        g.phase = Phase::Rally;
    }
    true
}

/// A stick axis (−1..1, +1 right/up) as the pad's byte (0x00 full left/up, 0x80 centre, 0xff full right/down;
/// pass −y for a vertical axis).
pub fn stick_byte(v: f32) -> u8 {
    (128.0 + v.clamp(-1.0, 1.0) * if v < 0.0 { 128.0 } else { 127.0 }).round() as u8
}

/// A stick through the original's pad driver: each axis as its byte, the driver's deadzone
/// (`hst_sim::player::pad_deadzone`), and back. Everything after it (running, aim, the camera turn) reads this, as
/// the game reads the bytes; `pad_run` takes the run/aim dead square from there.
fn pad_stick(v: Vec2) -> Vec2 {
    let axis = |v: f32| {
        let b = hst_sim::player::pad_deadzone(stick_byte(v)) as f32 - 128.0;
        b / if b < 0.0 { 128.0 } else { 127.0 }
    };
    Vec2::new(axis(v.x), -axis(-v.y))
}

/// A computer player's stick as it reaches the pad state the game reads: each axis in steps of 1/127, rounded to the
/// nearest (measured on both builds' first serves: the served ball is exact only with the quantised aim).
fn ai_stick(v: Vec2) -> Vec2 {
    let q = |a: f32| (a.clamp(-1.0, 1.0) * 127.0).round() / 127.0;
    Vec2::new(q(v.x), q(v.y))
}

/// Whether player `i`'s serve aim comes from a stick (humans) rather than the stand-in AI's pick.
fn pads_aim(g: &Game, i: usize) -> bool {
    g.serving.bot_due.is_none() || i != g.score.server as usize
}

/// The toss's ball launch draws the ball's two shared uniforms, as every launch does (kept on the ball; only offbeat
/// rule 1 reads them).
fn toss_draws(g: &mut Game) {
    g.flight.irregular = offbeat::launch(g);
}

/// Whether the toss leaves the hand this tick, `t` ticks into it (the press tick counts as 1): once the toss
/// motion's posed frame (0 on the press tick) plus its speed (one frame a tick in every build) reaches the build's
/// release frame.
fn toss_released(g: &Game, t: u32) -> bool {
    const TOSS_SPEED: f32 = 1.0;
    let posed = t as f32 - 2.0;
    posed + TOSS_SPEED >= g.build.toss_release()
}

/// The toss is announced as a hit: the predicted path starts from it and every computer player hears the match's
/// hit message. Its team tests read the match's last hitter, which the next-point step sets to nobody (after a won
/// point, a fault and a let alike), so every toss is heard as a hit by nobody's team: no shot to note or react to,
/// only the redraw.
fn toss_heard(g: &mut Game) {
    g.hit_flight = g.flight;
    g.since_hit = 0;
    for i in 0..g.players.len() {
        if g.humans.get(i) == Some(&true) {
            continue;
        }
        doubles_ai::heard_nobody(g, i);
        ai_redraw(g, i);
    }
    doubles_ai::heard(g, msg::HIT);
}

/// A computer player's redraw on a hit by no team (`toss_heard`): its timing errors and its picks, no dive chance
/// (kept), no reaction, no guess.
fn ai_redraw(g: &mut Game, i: usize) {
    let (receiver, first) = (g.score.receiver == i as i32, !g.players[i].ai_hit);
    let third = g.players.len() == 4 && g.humans.get(i ^ 2) == Some(&true);
    let rng = &mut g.rng.ai;
    g.players[i].ai_timing = g.players[i].ai.timing(None, receiver, first, third, &mut || rng.next());
    let kept = g.players[i].ai_picks.dive;
    g.players[i].ai_picks = g.players[i].ai.picks(false, &mut ai_roll(&mut g.rng));
    g.players[i].ai_picks.dive = kept;
    (g.players[i].ai_hold, g.players[i].ai_guess) = (0, None);
}

/// A new point's placement message: one shared draw per player, right after the reseed.
/// In singles the server then voices program 6 (keys 0..1, memory slot 2) on the match's first serve, and after a
/// change of ends (`ends`) half the time.
/// Returns the players' draws, in order (the match sends it to them as they were made); the first point's picks the
/// formations from them (`doubles_ai::formations`).
fn placement_draws(g: &mut Game, ends: bool) -> Vec<u32> {
    if g.first_serve {
        g.serve_called = [false; 4];
    }
    let mut draws = Vec::new();
    for i in 0..g.players.len() {
        draws.push(g.rng.shared.next());
        if g.players.len() == 2
            && i as i32 == g.score.server
            && (g.first_serve || ends && g.rng.shared.r15() % 100 < 50)
            && let Some(play) = g.voices[i].react(i, (6, 0, 1, Some(2)), || g.rng.shared.r15())
        {
            g.whooshes.push((0, i, play));
        }
    }
    g.first_serve = false;
    draws
}

/// A strong toss on the server's team's match point (`Score::match_point`): in doubles the server's partner, in
/// singles the server, calls program 6 key 2 (one shared key draw), once a match.
fn serve_call(g: &mut Game, server: usize, toss: Toss) {
    let n = g.players.len();
    if toss != Toss::Strong || g.score.match_point(&g.rules) != Some(server & 1) {
        return;
    }
    let caller = match n {
        2 => server,
        4 => server ^ 2,
        _ => return,
    };
    if std::mem::replace(&mut g.serve_called[caller], true) {
        return;
    }
    if let Some(play) = g.voices[caller].react(caller, (6, 2, 2, None), || g.rng.shared.r15()) {
        g.whooshes.push((0, caller, play));
    }
}

/// The ball is held: still, and placed on the server's motion each tick (`held_ball`).
fn hold_ball(g: &mut Game) {
    let last = g.flight;
    g.flight = Flight::new(
        Ball {
            pos: g.flight.ball.pos,
            vel: [0.0; 3],
            spin: 0.0,
        },
        [[0.0; 4]; 4],
        [[0.0; 4]; 4],
    );
    g.flight = last.relaunch(g.flight);
}

/// Where the server holds the ball before the toss leaves the hand, as the original: in the stance (`id::SERVE_STANCE`) on
/// the stance's ball track (`*_serve_ad00_ball`), on the walk and through the toss at the left hand's
/// `Bip01LFinger21`, both at the motion's sampled time; mid-crossfade the finger is on the mixed pose (`held_pose`).
/// The player's matrix (rows, the spot in row 3): turned to face, mirrored across for a left-hander.
fn player_matrix(p: &Player) -> [[f32; 4]; 4] {
    let [fx, _, fz, _] = p.body.face.dir;
    [
        [p.hand * fz, 0.0, -(p.hand * fx), 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [fx, 0.0, fz, 0.0],
        [p.pos[0], p.pos[1], p.pos[2], 1.0],
    ]
}

fn held_ball(mut g: ResMut<Game>, q: Query<(&Figure, &Motion)>) {
    // B262: through the change of ends the next server stands at the new end bouncing the ball
    let i = match change_ends::server(&g) {
        Some(i) => i,
        None if g.phase != Phase::Serve || g.serving.tossed => return,
        None => g.score.server as usize,
    };
    let Some((_, m)) = q.iter().find(|(f, _)| f.0 == i) else {
        return;
    };
    let (p, data) = (&g.players[i], &g.data[i]);
    let player = player_matrix(p);
    let rows = [player[0], player[1], player[2]];
    let t = m.clock.sampled;
    let sk = &data.skeleton;
    let at = if m.id == motion::id::SERVE_STANCE as usize {
        data.stance_ball
            .as_ref()
            .map(|b| serve::stance_ball(b.at(t), rows, p.pos))
    } else {
        let finger = sk.names.iter().position(|n| n == "Bip01LFinger21");
        data.motions.get(&m.id).zip(finger).map(|(c, f)| {
            let locals = held_pose(data, m).unwrap_or_else(|| c.locals(sk, t));
            let [x, y, z, _] = hst_sim::vu0::transform(
                &hst_sim::pose::node_world(sk, &locals, f, &player),
                serve::HAND_BALL,
            );
            [x, y, z]
        })
    };
    if let Some(at) = at {
        g.prev_ball = g.flight.ball.pos;
        g.flight.ball.pos = at;
    }
}

/// B780: the server's pose mid-crossfade as the motion player mixes it (`bodyhit::pose`): the new clip sampled at its
/// time with the outgoing one mixed over its first 23 tracks by this tick's weight (the held fade: the frozen outgoing
/// pose with the new clip's frame 0 over it); `None` outside a crossfade.
// ponytail: a node neither clip keys holds its rest pose here, where the motion player keeps whatever last keyed it
fn held_pose(data: &CharacterData, m: &Motion) -> Option<Vec<[[f32; 4]; 4]>> {
    let (sk, new) = (&data.skeleton, data.motions.get(&m.id)?);
    let mut nodes = hst_sim::pose::Nodes::new(sk);
    nodes.bind(sk, new);
    match m.mix? {
        (w, true) => {
            let old = data.motions.get(&(m.fade.id as usize)).filter(|_| m.fade.clip)?;
            nodes.sample(old, m.fade.sampled);
            nodes.mix(new, 0.0, w, 23);
        }
        (w, false) => {
            let old = data.motions.get(&(m.fade.mixed as usize))?;
            nodes.sample(new, m.clock.sampled);
            nodes.mix(old, m.fade.sampled, w, 23);
        }
    }
    Some(nodes.local)
}

/// The run direction the original gives a human's stick (`hst_sim::player::pad_dir`): the stick as pad bytes, its
/// dead square, rescale and ×1.2 clip, or the d-pad bits (`dpad`, full length on diagonals) while the stick is
/// dead, on world axes, turned by π when player `i`'s camera looks from the +z side (`own_camera::flipped`).
fn pad_run(g: &Game, i: usize, stick: Vec2, dpad: u16) -> Vec2 {
    // 0x00 full left/up, 0x80 centre, 0xff full right/down
    let byte =
        |v: f32| (128.0 + v.clamp(-1.0, 1.0) * if v < 0.0 { 128.0 } else { 127.0 }).round() as u8;
    let phase = if matches!(g.phase, Phase::ChangeEnds(_)) {
        1
    } else {
        3
    };
    let [x, z] = loco::pad_dir(dpad, byte(stick.x), byte(-stick.y), phase);
    if own_camera::flipped(g, i) {
        let [x, z] = loco::turned([x, z]);
        Vec2::new(x, z)
    } else {
        Vec2::new(x, z)
    }
}

/// Analog aim on the court (x, z direction from `pad_run`, or a bot's random pick): sideways spans the court,
/// +z moves the target toward +z (deeper for the −z team, shorter for the other); centred is a deep middle ball.
fn aim_target(g: &mut Game, i: usize, stick: Vec2, branch: u8, kind: i32, offset: i32, body: bool, height: f32) -> V3 {
    let p = &g.players[i];
    let h = hst_sim::shot::Hitter { end: p.end, branch, kind, offset, body, from: p.aim_from, height };
    // the ball being struck was a slice (not a smash) in a rally under way: the angle narrows
    let incoming = (g.shots > 0 && g.shot.class != class::SMASH && g.shot.kind == kind::SLICE).then_some(g.last_sweet);
    // bots aim through this too, with the stick their AI picked (`ai_aim`)
    g.aim = hst_sim::shot::aim(&h, &g.aim_stats[i], [stick.x, stick.y], g.rules.players == 4, false, incoming, &mut || g.rng.shared.next());
    doubles_ai::aimed(g, i, g.aim.target);
    g.aim.target
}

/// The ball's predicted path for the contact search: this frame's ball, then one step per frame. As the
/// original's, it is stepped against the court only (never the net) and counts court contacts; once the ball
/// has touched the net the original re-seeds it from the ball but keeps the contacts its old prediction had
/// reached (`path_base`), so a net cord in a rally is past every contact search and goes unplayed.
fn predicted_path(g: &Game, frames: usize) -> Vec<PathPoint> {
    let mut f = g.flight;
    f.net = false;
    let mut path = Vec::with_capacity(frames);
    for _ in 0..frames {
        path.push(PathPoint { pos: f.ball.pos, bounces: g.path_base + f.contacts });
        f.step(&g.shot, &COURTS[g.court]);
    }
    path
}

/// The path the contact searches read (the press, dive, auto-approach and whiff): the match's path record
/// (`doubles_ai::record`, made at the launch and grown since) from this frame's entry on, at most `frames` entries,
/// shorter where the record ends and empty when it's stopped. Its predictor bounces off the flat court where the
/// live ball bounces off the court mesh, so after the first bounce it is a few ulps from the ball that arrives, and
/// the searches aim at it, not at the live ball. Heights come back down (the record keeps them up).
fn recorded_path(g: &Game, frames: usize) -> Vec<PathPoint> {
    let window = g.doubles_ai.record.window();
    window
        .iter()
        .take(frames)
        .map(|b| PathPoint { pos: [b.pos[0], -b.pos[1], b.pos[2]], bounces: b.bounces })
        .collect()
}

/// Whether `i`'s ball is the other team's and in play. As the original's search, nothing about `i`'s partner: a
/// teammate may lock onto a ball its partner is swinging or diving at (a dive falling short of it, B479); the
/// first strike cancels every other lock (`cancel_locks`), so there is never a second stroke.
fn theirs(g: &Game, i: usize) -> bool {
    g.phase == Phase::Rally && g.last_hitter >= 0 && g.last_hitter & 1 != i as i32 & 1
}

/// The original's contact search for player `i` (smash, volley, ground stroke), only while the other team's
/// ball is in play.
fn find_contact(g: &Game, i: usize) -> Option<Contact> {
    if !theirs(g, i) {
        return None;
    }
    let p = &g.players[i];
    let path = recorded_path(g, swing::whiff_horizon(&g.reaches[i]));
    let s = swing::search(&g.reaches[i], &path, p.pos, p.end, p.kind)?;
    let (grade, offset) = offbeat::sweet(g, i, g.reaches[i].grades[s.frame], s.frame as i32 - SWEET_FRAME);
    Some(Contact { frames: s.frame as u32, swing: s, grade, offset, cancelled: false })
}

/// The auto-approach a press runs first (`swing::approach`): frames to run and the direction, None when nothing
/// comes within reach in 20 frames of running or the mover blocks the run. The player's own reach and horizon, as
/// the search after it (character 0's let a shorter reach run to a spot its search then missed, B132).
fn approach(g: &Game, i: usize) -> Option<(usize, Vec2)> {
    let p = &g.players[i];
    let r = &g.reaches[i];
    let path = recorded_path(g, r.grades.len() + 20);
    // an empty record (stopped): no approach
    if path.is_empty() {
        return None;
    }
    let mate = (g.players.len() == 4).then(|| g.players[i ^ 2].pos);
    let (s, n, size) = (p.stats, g.players.len() as i32, p.body.size());
    let (mut run, mut stamina, mut tick) = (if p.body.running { p.body.run } else { 0 }, p.body.stamina, p.body.stamina_tick);
    let (end, y, build) = (p.end, p.pos[1], g.build);
    swing::approach(r, &path, p.pos, p.end, |at, d| {
        let speed = loco::run_speed_in(&s, run, stamina, size, build);
        let delta = [hst_sim::ps2::mul(d[0], speed), 0.0, hst_sim::ps2::mul(d[1], speed)];
        let to = loco::mover([at[0], y, at[1]], delta, end, mate, false);
        run += 1;
        (stamina, tick) = loco::drain_in(&s, stamina, tick, n, true, 0, build);
        let free = to[0] == hst_sim::ps2::add(at[0], delta[0]) && to[2] == hst_sim::ps2::add(at[1], delta[2]);
        free.then_some([to[0], to[2]])
    })
    .map(|(f, d)| (f, Vec2::new(d[0], d[1])))
}

/// The search's last branch: a player who ran on the frame before the press (`Player::dive_run`) and whose press
/// finds no stroke dives toward the ball.
fn find_dive(g: &Game, i: usize) -> Option<swing::Dive> {
    let p = &g.players[i];
    if !theirs(g, i) || !p.dive_run {
        return None;
    }
    // the press's window (at least 16 entries); the dive looks at entries 5 up to 16 of it
    let path = recorded_path(g, swing::whiff_horizon(&g.reaches[i]));
    let f = p.body.face.dir;
    swing::dive(
        &g.reaches[i],
        &path,
        p.pos,
        p.end,
        [f[0], f[2]],
        [p.body.vel[0], p.body.vel[2]],
    )
}

/// The contact-search branch as the shot code numbers it (`shot::branch`).
fn branch_code(b: swing::Branch) -> u8 {
    match b {
        swing::Branch::Ground => branch::GROUND,
        swing::Branch::Volley => branch::VOLLEY,
        swing::Branch::Smash => branch::SMASH,
    }
}

/// Pop-up wording for a timing result (offset < 0: the ball arrived sooner than the sweet frame, you were late).
fn timing_word(c: &Contact) -> &'static str {
    match c.offset {
        0 => "SWEET SPOT",
        o if o < 0 => "SLOW",
        _ => "QUICK",
    }
}

/// One frame of a player carried by their motion's root path (a post-point reaction's, a knock-back's), kept on court
/// and 1 m from the partner `mate` as a run is.
fn root_step(g: &mut Game, i: usize, mate: Option<V3>) {
    let (p, data) = (&mut g.players[i], &g.data[i]);
    p.prev = p.pos;
    let mut delta = [0.0; 3];
    if let Some(r) = p.root.as_mut()
        && let Some(path) = data.paths.get(&r.motion)
    {
        // the motion's time, held at its end
        let t = r.t.min(data.motions.get(&r.motion).map_or(0.0, |c| c.length));
        r.t += 1.0;
        let [fx, _, fz, _] = p.body.face.dir;
        let rows = [
            [p.hand * fz, 0.0, -(p.hand * fx), 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [fx, 0.0, fz, 0.0],
        ];
        let mut at = path.at(t);
        // a knock-back goes straight back
        if r.motion == motion::id::HIT_BY_BALL as usize {
            at[0] = 0.0;
        }
        let acc = motion::reaction_root(at, r.motion >= motion::id::TEAM as usize, g.chars[i], rows, r.base, r.acc);
        delta = [0, 1, 2].map(|k| hst_sim::ps2::sub(acc[k], r.acc[k]));
        r.acc = acc;
    } else if p.root.is_none_or(|r| r.motion < motion::id::TEAM as usize) {
        // a motion without a root path keeps its player in place (a team's still goes through the mover)
        return;
    }
    p.pos = loco::mover(p.pos, delta, p.end, mate, false);
}

/// Run in direction `dir` (game-space x, z; any length) or stand, as the original's play state
/// (`hst_sim::player::Body`): full speed in the stick's direction growing by 30 % over the character's agility
/// frames, stamina drained while running in a rally, the body turning toward the run 22.5° a frame, the run motion
/// by direction (dash past half the agility) or the ready stance, the doubles partner kept 1 m away and the court
/// bounds of the game's mover.
fn locomote(g: &mut Game, i: usize, dir: Vec2) {
    let n = g.players.len();
    let sc = loco::Scene {
        players: n as i32,
        phase: g.phase.code(),
        last_hitter: g.last_hitter,
        team: i as i32,
        forward: g.players[i].end,
        hand: g.players[i].hand,
        // the partner, already moved this frame if it updates first
        mate: (n == 4).then(|| g.players[i ^ 2].pos),
        ball: g.flight.ball.pos,
        ball_dir: g.flight.ball.vel,
        short: false,
    };
    // knocked back by the ball, or reacting to the point: the motion plays, nobody runs
    if bodyhit::standing(g, i) || g.post.as_ref().is_some_and(|p| p.reacted) {
        return root_step(g, i, sc.mate);
    }
    let Game {
        players, pelvis, ..
    } = g;
    let p = &mut players[i];
    p.prev = p.pos;
    p.body.pos = p.pos;
    // the run or stand starts from whatever motion plays (a dive's, a stroke's)
    if p.cmd.serial > 0 {
        p.body.motion = p.cmd.id as i32;
    }
    p.body.step(&p.stats, [dir.x, dir.y], &sc, &pelvis[i]);
    p.pos = p.body.pos;
    p.vel = if p.body.running {
        Vec2::new(p.body.vel[0], p.body.vel[2])
    } else {
        Vec2::ZERO
    };
    p.stride += p.vel.length() * 9.0;
    p.facing = yaw(p.body.face.dir);
    let m = p.body.motion;
    set_motion(p, m, 1.0, true, None);
}

/// Figure yaw (0 faces −z) of a game-space facing direction (musl's atan2: it is in the state hash, and std's differs
/// between native and the browser, B154).
fn yaw(d: [f32; 4]) -> f32 {
    hst_sim::musl::atan2f(-d[0], -d[2])
}

/// A stroke squares the body up to the other end (the game's stroke mode sets facing and target forward).
fn square_up(p: &mut Player) {
    let dir = [0.0, 0.0, p.end, 0.0];
    p.body.target = dir;
    p.body.face = loco::Facing {
        dir,
        way: -1,
        ..loco::Facing::default()
    };
    p.body.running = false;
    p.facing = base_yaw(p.end);
}

/// One frame of a player's stroke: a pending press keeps searching for a contact (pressing early grades
/// QUICK, late SLOW). Once locked the body squares up to the net and stands, taking its small step into the
/// shot over the last frames before contact, as the original; the racket meets the ball on the chosen frame.
fn advance_stroke(g: &mut Game, i: usize, aim: impl Fn(&mut Game) -> Vec2) -> Option<Contact> {
    let mut struck = None;
    swing_after_step::land(&mut g.players[i]);
    doubles_ai::stroke_check(g, i);
    let pace = swing_pace(g, i);
    if let Some(f) = g.players[i].follow.take() {
        set_motion(
            &mut g.players[i],
            f,
            pace,
            false,
            Some(motion::SOFT_FOLLOW_HOLD),
        );
    }
    if let Some(left) = g.players[i].pending {
        if left > 0 {
            g.players[i].pending = Some(left - 1);
        } else if let Some(c) = find_contact(g, i) {
            doubles_ai::claim(g, i);
            let p = &mut g.players[i];
            p.pending = None;
            p.contact = Some(c);
            p.hit_at = Some(c.swing.ball);
            p.aim_from = [p.pos[0], p.pos[2]];
            p.wind = c.frames.max(1);
            let (m, speed, wait) = motion::paced_stroke_start(
                branch_code(c.swing.branch),
                c.frames as i32,
                c.swing.anim as i32,
                pace,
            );
            set_motion(p, m, speed, wait.is_some(), None);
            p.wait_swing = wait;
            p.backhand = !c.swing.forehand;
            p.swing = Some(0);
            p.swung = false;
            p.vel = Vec2::ZERO;
            square_up(p);
            let kind = p.kind;
            whoosh(g, i, branch_code(c.swing.branch), kind);
            // the arm reaches for the ball: ground strokes and volleys (`id::STROKES`) and the body shots after them (higher motions: the game indexes
            // past its table; serves step 0, so no IK)
            let a = c.swing.anim as usize;
            if let (Some(t), true) = (
                g.data.get(i).and_then(|d| d.arm.clone()),
                (motion::id::FORE_TOPSPIN as usize..motion::id::SOFT_FORE as usize).contains(&a),
            ) {
                let p = &mut g.players[i];
                let b = c.swing.ball;
                let pos = [p.pos[0], p.pos[1], p.pos[2], 1.0];
                // the side scale is +1 on the −z end (`end`); the second size factor is 1 in normal play
                let solve =
                    contact_solve(&t, a - motion::id::FORE_TOPSPIN as usize, [b[0], b[1], b[2], 1.0], pos, [p.end, 1.0]);
                p.ik = Some(ArmIk::new(solve, c.frames as i32, pos));
            } else if a == motion::id::SMASH as usize {
                smash_ik::start(g, i, c.swing.ball, c.frames as i32);
            }
        } else if let Some(d) = find_dive(g, i) {
            let p = &mut g.players[i];
            debug!(
                "player {i} dives {} frames toward the ball ({})",
                d.frame,
                if d.contact {
                    "reaching it"
                } else {
                    "short of it"
                }
            );
            p.pending = None;
            p.dive = Some(d);
            p.aim_from = [p.pos[0], p.pos[2]];
            let thud = sound::dive_thud(g.weather);
            g.whooshes.extend([
                (0, i, thud),
                (sound::dive_echo(g.players.len() as u32), i, thud),
            ]);
            let r = g.rng.shared.r15();
            let shout = g.voices[i].shout(i, sound::DIVE_SHOUT, g.players.len() as u32, r);
            g.whooshes.push((0, i, shout));
            let p = &mut g.players[i];
            let dir = [d.dir[0], 0.0, d.dir[1], 0.0];
            p.body.target = dir;
            p.body.face = loco::Facing {
                dir,
                way: -1,
                ..loco::Facing::default()
            };
            p.body.running = false;
            p.facing = yaw(dir);
            p.vel = Vec2::ZERO;
            set_motion(p, motion::id::RECEIVE, 1.0, false, None);
            dive_ik::start(g, i, &d);
        } else {
            g.players[i].pending = None;
            let quiet = g.players[i].whiff_quiet;
            whiff(g, i, true, quiet);
        }
        if g.players[i].pending.is_none() {
            g.players[i].approach = None;
        }
    }
    dive_frame(g, i, &aim);
    // the contact IK's frame: the body steps into the shot through the mover, the arm turns by its weight
    let mate = doubles_ai::stroke_mate(g, i);
    let p = &mut g.players[i];
    p.arm = None;
    if let Some(ik) = p.ik.as_mut() {
        let mut pos = [p.pos[0], p.pos[1], p.pos[2], 1.0];
        let end = p.end;
        let (w, unit) = ik.tick(&mut pos, |at, d| {
            let to = loco::mover([at[0], at[1], at[2]], [d[0], d[1], d[2]], end, mate, false);
            let free =
                to[0] == hst_sim::ps2::add(at[0], d[0]) && to[2] == hst_sim::ps2::add(at[2], d[2]);
            ([to[0], to[1], to[2], at[3]], free)
        });
        p.arm = Some((ik.solve.quats, w));
        if !ik.on {
            p.ik = None;
        }
        // the swing reaches its contact pose at speed 1 (from the next motion step)
        if unit {
            p.after_step.speed_one();
        }
        p.prev = p.pos;
        p.pos = [pos[0], pos[1], pos[2]];
    }
    dive_ik::tick(&mut g.players[i]);
    if let Some(c) = g.players[i].contact {
        let p = &mut g.players[i];
        if p.ik.is_none() {
            p.prev = p.pos;
        }
        // a ball that already hit a player is dead: the swing misses it
        if c.frames == 0 && (c.cancelled || g.body_hit.is_some()) {
            miss_contact(g, i, &c);
        } else if c.frames == 0 {
            let (stick, end) = (aim(g), g.players[i].end);
            let branch = branch_code(c.swing.branch);
            let kind =
                hst_sim::shot::stick_kind(branch, g.players[i].kind, [stick.x, stick.y], end);
            // the contact height above the court (game space is y-down)
            let target = aim_target(g, i, stick, branch, kind, c.offset, c.swing.body, -c.swing.ball[1]);
            // a smash has its own class and kinds: △ (the lob button) smashes kind 1, the others kind 0
            let (class, kind) = if branch == branch::SMASH {
                (class::SMASH, (kind == kind::LOB) as i32)
            } else {
                (if branch == branch::VOLLEY { class::VOLLEY } else { class::STROKE }, kind)
            };
            g.timing_error = (branch < branch::DIVE).then(|| timing::error(g, i, &c, branch, g.players[i].kind == kind::LOB));
            g.smash_scatter = (branch == branch::SMASH).then(|| timing::smash(g, i, &c, kind == 0));
            g.mis_hit = branch::rally(branch).then(|| timing::mis_hit(g, i, (branch, c.grade, kind), c.swing.forehand));
            strike(
                g,
                i,
                class,
                kind,
                target,
                (branch_code(c.swing.branch), c.grade, c.offset),
            );
            debug!(
                "player {i} {:?} {} anim {:#x}: {} (offset {}, grade {})",
                c.swing.branch,
                if c.swing.forehand {
                    "forehand"
                } else {
                    "backhand"
                },
                c.swing.anim,
                timing_word(&c),
                c.offset,
                c.grade
            );
            let rally = g.phase == Phase::Rally && g.players.len() > 1;
            let (v, build) = (g.flight.ball.vel, g.build);
            let p = &mut g.players[i];
            let branch = branch_code(c.swing.branch);
            if rally {
                p.body.stamina =
                    loco::stroke_stamina(&p.stats, p.body.stamina, branch, c.swing.forehand, 0);
            }
            // a slow ball off a ground stroke: the soft follow-through from next frame (`forehand` is already
            // mirrored for left-handers)
            p.follow = motion::soft_follow_in(
                branch,
                c.swing.anim as i32,
                v,
                if c.swing.forehand { 1 } else { 2 },
                1.0,
                build,
            );
            p.contact = None;
            p.swung = true;
            p.after = Some(0);
            p.recover = motion::paced(motion::recovery(branch, kind), motion::stroke_pace(branch, pace));
            p.balloon = serve::balloon(c.grade, c.offset, false).map(|b| (b, 0));
            struck = Some(c);
        } else {
            p.contact = Some(Contact {
                frames: c.frames - 1,
                ..c
            });
            // the swing waiting behind the body's turn starts 8 frames before contact (from the next motion step)
            if c.frames as i32 - 1 == motion::swing_lead(pace)
                && let Some(anim) = p.wait_swing.take()
            {
                p.after_step.swing(anim, pace);
            }
        }
    }
    // animation clock: contact at 45% of the swing, follow-through over the remaining frames
    let p = &mut g.players[i];
    if let Some(f) = p.swing {
        p.swing = Some(f + 1);
    }
    struck
}

/// One frame of a dive: the slide and the receive motion's root path through the mover (its motion held on its
/// 4th frame through the slide); a dive that reaches the ball volleys it on its frame.
fn dive_frame(g: &mut Game, i: usize, aim: &impl Fn(&mut Game) -> Vec2) {
    let Some(mut d) = g.players[i].dive else {
        return;
    };
    let mate = (g.players.len() == 4).then(|| g.players[i ^ 2].pos);
    let Game { players, data, .. } = g;
    let (p, root) = (
        &mut players[i],
        data.get(i).and_then(|d| d.paths.get(&(motion::id::RECEIVE as usize))),
    );
    let n = d.tick;
    p.cmd.speed = if (4..d.frame.saturating_sub(1)).contains(&n) {
        0.0
    } else {
        1.0
    };
    p.prev = p.pos;
    let (pos, end) = (p.pos, p.end);
    let at = d.step(
        [pos[0], pos[2]],
        |t| root.map_or(0.0, |r| r.at(t)[2]),
        |m| {
            let q = loco::mover(pos, [m[0], 0.0, m[1]], end, mate, false);
            [q[0], q[2]]
        },
    );
    p.dive = at.map(|_| d);
    let Some(q) = at else {
        // a computer player's step found it down still and held its stick: it stands this tick
        return locomote(g, i, Vec2::ZERO);
    };
    (p.pos[0], p.pos[2]) = (q[0], q[1]);
    if d.contact && n == d.frame && g.body_hit.is_none() {
        let stick = aim(g);
        let kind = hst_sim::shot::stick_kind(branch::DIVE, g.players[i].kind, [stick.x, stick.y], end);
        let (grade, offset) = swing::dive_lock(d.frame);
        let (grade, offset) = offbeat::sweet(g, i, grade, offset);
        let target = aim_target(g, i, stick, branch::DIVE, kind, offset, false, 0.0);
        g.timing_error = Some(timing::dive_error(g, i, &d, g.players[i].kind == kind::LOB));
        g.mis_hit = Some(timing::mis_hit(g, i, (branch::DIVE, grade, kind), true));
        strike(
            g,
            i,
            class::VOLLEY,
            kind,
            target,
            (branch::DIVE, grade, offset),
        );
        if g.phase == Phase::Rally && g.players.len() > 1 {
            let p = &mut g.players[i];
            p.body.stamina = loco::stroke_stamina(&p.stats, p.body.stamina, 3, true, 0);
        }
    }
}

/// One frame of the follow-through after contact: past its recovery a stick or press (`input`) breaks it off, else
/// it plays to the end of its motion; either way the swing is over and the player stands, runs or swings again.
fn follow_through(p: &mut Player, input: bool) {
    let Some(a) = p.after.map(|a| a + 1) else {
        return;
    };
    p.after = Some(a);
    p.prev = p.pos;
    if motion::follow_over(a, p.recover, p.played, input) {
        debug!(
            "follow-through of motion {:#x} over {a} frames after contact ({})",
            p.cmd.id,
            if p.played { "played out" } else { "broken off" }
        );
        (p.after, p.swing, p.hit_at) = (None, None, None);
    }
}

/// One frame of the server's follow-through: past its recovery the stick (`stick`; presses are ignored) or the
/// swing's end hands off to standing or running from the next frame. Whether the server is still held this frame.
fn serve_follow(p: &mut Player, stick: bool) -> bool {
    let Some(a) = p.served.map(|a| a + 1) else {
        return false;
    };
    p.prev = p.pos;
    p.served = (!motion::serve_over(a, p.recover, p.played, stick)).then_some(a);
    if p.served.is_none() {
        debug!(
            "serve follow-through over {a} frames after contact ({})",
            if p.played { "played out" } else { "broken off" }
        );
    }
    true
}

/// Whether each player's motion has played to its end, as of this tick (the game's end-of-motion test).
fn played_out(mut g: ResMut<Game>, q: Query<(&Figure, &Motion, &character::Rig)>) {
    for (f, m, rig) in &q {
        if let Some(p) = g.players.get_mut(f.0) {
            p.played = m.serial == p.cmd.serial
                && rig
                    .data
                    .motions
                    .get(&m.id)
                    .is_some_and(|c| m.clock.done(c.length));
        }
    }
}

/// A shot button press: the auto-approach (`approach`) may first run the player toward the ball's line for a few
/// frames, then the contact is searched once; nothing found dives or swings at nothing, as the original. With no
/// ball for this player to hit the player swings at nothing at once.
/// A whiffing player takes a new press only past its re-press lock (quietly) or its recovery; nobody's press counts
/// from the point's reactions until the next serve. A press after the dead ball but before the reactions still
/// searches the last hitter's ball, so it whiffs with its miss motion.
fn press(g: &mut Game, i: usize, kind: i32) {
    if input_off(g) || bodyhit::standing(g, i) {
        return;
    }
    let p = &mut g.players[i];
    let Some(quiet) = p.whiff.map_or(Some(false), |w| w.press()) else {
        return;
    };
    if p.contact.is_none() && p.swing.is_none() && p.pending.is_none() && p.dive.is_none() {
        let quiet = quiet || p.missed;
        p.missed = false;
        p.whiff = None;
        g.doubles_ai.unmark(i);
        p.kind = kind;
        p.whiff_quiet = quiet;
        let theirs = g.last_hitter >= 0 && g.last_hitter & 1 != i as i32 & 1;
        if theirs && g.phase == Phase::Rally {
            let (frames, dir) = approach(g, i).map_or((0, None), |(n, d)| (n as u32, Some(d)));
            g.players[i].pending = Some(frames);
            g.players[i].approach = dir.filter(|_| frames > 0);
        } else {
            whiff(g, i, theirs, quiet);
        }
    }
}

/// Whether this is a press's search frame (its approach run over, or none): the original's stroke state starts and
/// nobody runs, so the search sees the spot the approach planned for (B132: an extra run step overshot it). Holds
/// the player for the frame.
fn searching(p: &mut Player) -> bool {
    let on = p.pending == Some(0);
    if on {
        p.prev = p.pos;
    }
    on
}

/// Whether presses are off: from the point's reactions until the next serve.
fn input_off(g: &Game) -> bool {
    matches!(g.phase, Phase::ChangeEnds(_)) || g.post.as_ref().is_some_and(|p| p.reacted)
}

/// Swing at nothing. With no ball for the player (`!miss`) it is the pressed shot type's ground stroke; else a
/// smash when the ball is close and rises over the smash window's middle, or the ground stroke on the side the
/// ball passes (the side of the ball's line the player stands on). At full speed, squared up to the net.
fn whiff(g: &mut Game, i: usize, miss: bool, quiet: bool) {
    // the hitter's own search horizon, at least 16 frames (only a mod's grade table is shorter)
    let path = if miss {
        recorded_path(g, swing::whiff_horizon(&g.reaches[i]))
    } else {
        Vec::new()
    };
    let middle = g.reaches[i].smash_middle;
    let pace = swing_pace(g, i);
    let (b, p) = (g.flight.ball, &mut g.players[i]);
    let base = match p.kind {
        kind::SLICE => swing::anim::SLICE as i32,
        kind::LOB => swing::anim::LOB as i32,
        _ => swing::anim::TOPSPIN as i32,
    };
    let d = [p.pos[0] - b.pos[0], p.pos[2] - b.pos[2]];
    let right = d[1] * b.vel[0] - d[0] * b.vel[2] > 0.0;
    let other = if right { p.hand >= 0.0 } else { p.hand < 0.0 };
    let anim = if !miss {
        base
    } else if swing::smash_whiff(&path, b.pos, p.pos, middle) {
        swing::anim::SMASH as i32
    } else {
        base + other as i32
    };
    let pace = motion::anim_pace(anim, pace);
    p.whiff = Some(motion::Whiff { tick: motion::paced_whiff(pace), ..motion::Whiff::new(anim, miss, quiet) });
    set_motion(p, anim, pace, false, None);
    p.vel = Vec2::ZERO;
    // the stroke state ends the run: freed, the run counter starts again from 0, no dash carried over (B59); the
    // body squares up too, or a point lost mid-miss walks its reaction along the old run direction
    square_up(p);
}

/// Every locked swing but `but`'s is cancelled: the ball touched the net (or a hit) after it locked. A dive that
/// would reach the ball slides on without striking it (its motion has no miss motion).
fn cancel_locks(g: &mut Game, but: Option<usize>) {
    for (_, p) in g.players.iter_mut().enumerate().filter(|(j, _)| Some(*j) != but) {
        if let Some(c) = p.contact.as_mut() {
            c.cancelled = true;
        }
        if let Some(d) = p.dive.as_mut() {
            d.contact = false;
        }
    }
}

/// Player `i`'s swing pace: a mod's §6 `swing_speed` (M11), else 1.
fn swing_pace(g: &Game, i: usize) -> f32 {
    g.swing_pace.get(i).copied().unwrap_or(1.0)
}

/// A cancelled swing's contact frame: no strike, the swing turns into its miss motion with a shout, as a whiff
/// at its pose frame (the re-press lock and recovery run on from there).
fn miss_contact(g: &mut Game, i: usize, c: &Contact) {
    let anim = c.swing.anim as i32;
    let pace = motion::anim_pace(anim, swing_pace(g, i));
    let p = &mut g.players[i];
    (p.contact, p.swing, p.ik) = (None, None, None);
    if let Some(m) = motion::whiff(anim) {
        set_motion(p, m, pace, false, None);
        g.doubles_ai.missed(i);
    }
    p.missed = true;
    p.whiff = Some(motion::Whiff { tick: motion::WHIFF_POSE, ..motion::Whiff::new(anim, true, false) });
    let r = g.rng.shared.r15();
    let shout = g.voices[i].shout(i, sound::WHIFF_SHOUT, g.players.len() as u32, r);
    g.whooshes.push((0, i, shout));
}

/// One frame of a whiff, before this frame's press: at the contact pose the swing turns into its miss motion
/// with a shout, and once recovered a stick (`stick`) or the motion's end frees the player.
fn whiff_frame(g: &mut Game, i: usize, stick: bool) {
    let pace = swing_pace(g, i);
    let p = &mut g.players[i];
    let Some(mut w) = p.whiff else { return };
    p.prev = p.pos;
    if let Some(m) = w.step() {
        set_motion(p, m, motion::anim_pace(w.anim, pace), false, None);
        p.missed = true;
        g.doubles_ai.missed(i);
        if !w.quiet {
            let r = g.rng.shared.r15();
            let shout = g.voices[i].shout(i, sound::WHIFF_SHOUT, g.players.len() as u32, r);
            g.whooshes.push((0, i, shout));
        }
    }
    let p = &mut g.players[i];
    p.whiff = (!w.over(stick, p.played)).then_some(w);
}

/// Every player's turn this frame: humans from their seat's pad this tick (`tick_input`), the rest from the stand-in AI.
fn control(mut g: ResMut<Game>, pads: Res<Pads>, tick: Res<tick_input::TickPads>) {
    let g = &mut *g;
    doubles_ai::path_frame(g);
    g.humans = (0..g.players.len())
        .map(|i| pads.slot_of(i, g.players.len()).is_some())
        .collect();
    for i in 0..g.players.len() {
        let p = &mut g.players[i];
        p.dive_run = swing::dive_run(p.dive_run, p.body.running, p.pending.is_some());
        match pads.slot_of(i, g.players.len()) {
            Some(s) => {
                ai_setup::reset_human(g, i);
                let pad = &tick.slot(s);
                // an emote in the post-point time doesn't swallow the press that hurries it (B278)
                post_press(g, matches!(pad.shot, Some(0 | 1)));
                if emote::tick(g, i, pad.emote) {
                    continue;
                }
                let shot = pad.shot;
                doubles_ai::human(g, i);
                human(g, i, pad, shot);
            }
            None => bot(g, i),
        }
    }
    bodyhit::broadcast(g);
    ai_serve_entered(g);
    g.cam_owner = (0..g.players.len()).find(|&i| pads.slot_of(i, g.players.len()).is_some());
    let server = g.score.server as usize;
    if g.phase == Phase::Serve && g.message.is_empty() {
        g.message = match pads.slot_of(server, g.players.len()) {
            Some(s) => format!(
                "Player {} serve: walk the baseline, toss with J/A (strong), K/B (weak) or L/Y (underhand), hit at the top with J/A or K/B (L/Y underhand)",
                s + 1
            ),
            None => "Serving".into(),
        };
    }
}

fn human(g: &mut Game, i: usize, pad: &SlotPad, shot: Option<i32>) {
    g.players[i].aim = pad.stick;
    g.players[i].dpad = pad.dpad;
    if (g.phase == Phase::Serve || serve_swinging(g)) && g.score.server == i as i32 {
        // B655: only the shot buttons toss and hit; □ (`SlotPad::serve`) never serves
        let press = shot;
        // the serve aims with the run direction, as the original (its dead square, ×1.2 clip, camera flip)
        let stick = pad_run(g, i, pad.stick, pad.dpad);
        serve_turn(g, i, stick, press);
        return;
    }
    let moved = pad.stick != Vec2::ZERO || pad.dpad != 0;
    let stick = pad_run(g, i, pad.stick, pad.dpad) != Vec2::ZERO;
    if serve_follow(&mut g.players[i], stick) {
        return;
    }
    let dive = &mut g.players[i].dive;
    *dive = dive.filter(|d| !d.over());
    follow_through(&mut g.players[i], shot.is_some() || moved);
    whiff_frame(g, i, moved);
    if let Some(kind) = shot {
        press(g, i, kind);
    }
    // screen-relative: stick right follows the camera's right, stick up its ground-forward; nothing moves the
    // player (or sets its motion) through the swing
    let search = searching(&mut g.players[i]);
    let p = &g.players[i];
    if !search && p.contact.is_none() && p.whiff.is_none() && p.swing.is_none() && p.dive.is_none() {
        let dir = p.approach.unwrap_or_else(|| pad_run(g, i, pad.stick, pad.dpad));
        locomote(g, i, dir);
    }
    // the stick at the moment of contact aims the shot: the run direction, as the original
    let aim = pad_run(g, i, pad.stick, pad.dpad);
    advance_stroke(g, i, move |_| aim);
}

/// A computer player draws its timing errors (`hst_sim::ai`), given the opponents' shots when one just hit.
/// A doubles AI beside a human partner takes a third of the smash base.
fn ai_draw(g: &mut Game, i: usize, shots: Option<hst_sim::ai::Shots>) {
    let (receiver, first) = (g.score.receiver == i as i32, !g.players[i].ai_hit);
    let third = g.players.len() == 4 && g.humans.get(i ^ 2) == Some(&true);
    let rng = &mut g.rng.ai;
    g.players[i].ai_timing = g.players[i].ai.timing(shots.as_ref(), receiver, first, third, &mut || rng.next());
    g.players[i].surprised |= g.players[i].ai_timing.reacted;
    let dive = shots.is_none() && g.players[i].ai_dove.take().unwrap_or(true);
    let kept = g.players[i].ai_picks.dive;
    g.players[i].ai_picks = g.players[i].ai.picks(dive, &mut ai_roll(&mut g.rng));
    // an undrawn dive chance keeps the last one
    g.players[i].ai_picks.dive = g.players[i].ai_picks.dive.or(kept);
    if shots.is_none() {
        // no opponent's hit to react to: no reaction, no guess
        (g.players[i].ai_hold, g.players[i].ai_guess) = (0, None);
    }
}

/// The AI's hit message: every computer player remembers an opponent's shot (or notes its own team's hit) and
/// redraws its timing errors. `branch` is the hitter's swing branch code.
fn ai_heard_hit(g: &mut Game, who: usize, branch: u8, vel: V3) {
    let lob = branch != branch::SERVE && g.players[who].kind == kind::LOB;
    let stroke = Stroke { who, branch, lob, vel, at: g.players[who].pos };
    g.last_stroke = Some(stroke);
    ai_heard_stroke(g, stroke);
}

/// Every computer player hears `stroke` (a hit message): an opponent's shot is remembered, its own team's noted;
/// then its redraw.
fn ai_heard_stroke(g: &mut Game, Stroke { who, branch, lob, vel, at }: Stroke) {
    // the AI's shot kinds are the hitter's branch: 0 serve, 1 ground stroke, 2 volley, 3 dive, 4 smash
    let kind = branch as i32;
    for i in 0..g.players.len() {
        if g.humans.get(i) == Some(&true) {
            continue;
        }
        let again = doubles_ai::heard_hit(g, i, who, at);
        ai_heard_shot(g, i, i & 1 == who & 1, again);
        let p = &mut g.players[i];
        let shots = if i & 1 != who & 1 {
            let last = hst_sim::ai::Seen { kind, vel };
            if kind == branch::SERVE as i32 {
                p.ai_serves = [Some(vel), p.ai_serves[0]];
            }
            p.ai_seen = [Some(last), p.ai_seen[0]];
            Some(hst_sim::ai::Shots { last, before: p.ai_seen[1], serve_before: p.ai_serves[1] })
        } else {
            p.ai_hit = true;
            p.ai_dove = Some(who == i && branch == branch::DIVE);
            None
        };
        ai_draw(g, i, shots);
        if shots.is_some() {
            ai_draw_guess(g, i, kind, lob);
        }
    }
}

/// A computer player's reaction and guess (ヤマ張り) after an opponent's hit, drawn after its timing errors and
/// shot-choice draws: it stands for the reaction frames (a guess runs for its move frames instead).
fn ai_draw_guess(g: &mut Game, i: usize, kind: i32, lob: bool) {
    let special_serve = g.special_serve;
    // a build without the lob reaction adds (and draws) nothing for a lob
    let lob = lob && g.build.lob_reaction();
    let beside_human = g.players.len() == 4 && g.humans.get(i ^ 2) == Some(&true);
    let rng = &mut g.rng.ai;
    let mut roll = || rng.next();
    let p = &mut g.players[i];
    let last = hst_sim::ai::Seen { kind, vel: [0.0; 3] };
    p.ai_hold = p.ai.reaction(&p.ai_timing, &last, hst_sim::ai::Reacting { lob, special_serve, beside_human, near_net: p.pos[2].abs() <= SERVICE_LINE }, &mut roll);
    let guess = p.ai.guess(&p.ai_timing, kind == branch::SERVE as i32, !beside_human, &mut roll);
    p.ai_guess = guess.map(|q| (q, [p.pos[0], p.pos[2]]));
    if guess.is_some() {
        p.ai_hold = p.ai.guess[1];
    }
}

/// A computer player's run toward `goal` as the game passes it on: the AI's step toward it (none within ⅔ of a
/// step), as stick bytes and back.
fn bot_run(g: &Game, i: usize, goal: V3) -> Vec2 {
    let p = &g.players[i];
    let phase = g.phase.code();
    let body = loco::Body { pos: p.pos, ..p.body };
    let (d, _) = body.toward(&p.stats, [goal[0], goal[2]], g.players.len() as i32, phase, false);
    let [x, z] = loco::stick_dir(loco::bot_stick(d), phase);
    Vec2::new(x, z)
}

/// P131: whether computer server `i`'s serve stroke is over, as its AI update sees it (before this tick's step):
/// served, with its frames since contact at the serve's recovery (or its follow-through already let go). The stick
/// and the motion's end don't count; they only end the follow-through (`serve_follow`).
fn serve_stroke_over(g: &Game, i: usize) -> bool {
    let p = &g.players[i];
    g.shots > 0 && p.served.is_none_or(|a| a >= p.recover)
}

/// Computer server `i`'s frame from its serve's contact until its rally routine runs (its serve state's last step,
/// the hand-over): no stick and no press. Its follow-through plays on; once let go (or ended by the point's
/// reaction) it stands.
fn ai_served(g: &mut Game, i: usize) {
    if serve_follow(&mut g.players[i], false) {
        return;
    }
    follow_through(&mut g.players[i], false);
    whiff_frame(g, i, false);
    let p = &g.players[i];
    if p.contact.is_none() && p.pending.is_none() && p.swing.is_none() && p.whiff.is_none() && p.dive.is_none() {
        locomote(g, i, Vec2::ZERO);
    }
}

/// The rally step's stick `dir` ends a computer server's follow-through once its wait is over; none (the step
/// zeroed within ⅔ of a step) keeps it playing out. Whether the server is still held this frame.
/// ponytail: the goal is the stand-in's; the original's sub-state 0 picks a contact chase (keep on, sub-state 1) or a
/// spot helper (keep off) or nothing, which can put the first stick a frame later (B27d)
fn ai_serve_step(g: &mut Game, i: usize, dir: Vec2) -> bool {
    g.players[i].served.is_some() && serve_follow(&mut g.players[i], dir != Vec2::ZERO)
}

/// Computer player `i`'s frame: its AI object's update, then its serve, or its receive or rally routine
/// (`doubles_ai::step`, which decides who of a doubles team plays the ball); between ends only its state's entry
/// (`ai_between_ends`).
fn bot(g: &mut Game, i: usize) {
    if let Some(c) = &g.players[i].contact {
        g.players[i].ai_branch = Some(c.swing.branch);
    }
    let was = g.players[i].ai_mind.map(|m| m.phase);
    let mind = ai_update(g, i);
    doubles_ai::track(g, i, mind.phase);
    // the new-point message's tick runs nothing else, nor does the serve state's entry (the serve routine first
    // runs the tick after)
    if mind.phase == hst_sim::ai::Phase::Start || mind.phase == hst_sim::ai::Phase::Serve && was == Some(hst_sim::ai::Phase::Start) {
        return;
    }
    if matches!(g.phase, Phase::ChangeEnds(_)) {
        return ai_between_ends(g, i, &mind);
    }
    if mind.phase == hst_sim::ai::Phase::Serve && g.shots == 0 {
        return bot_serve(g, i);
    }
    // served: its serve state's last step until the hand-over (between ends it walks off as the others do)
    if mind.phase == hst_sim::ai::Phase::Serve && !matches!(g.phase, Phase::ChangeEnds(_)) {
        return ai_served(g, i);
    }
    if was == Some(hst_sim::ai::Phase::Serve) && mind.phase == hst_sim::ai::Phase::Rally && doubles_ai::hand_over(g, i, &mind) {
        return ai_served(g, i);
    }
    // reacting to the point: the reaction plays out and the AI's routines don't step (nor draw) until the next point
    if g.post.as_ref().is_some_and(|p| p.reacted) {
        return locomote(g, i, Vec2::ZERO);
    }
    // the rally step's stick decides the break-off of a serve's follow-through (`ai_serve_step`)
    if doubles_ai::step(g, i, &mind) {
        return;
    }
    // ponytail: the stand-in AI always wants to move on, so it breaks off at the recovery
    follow_through(&mut g.players[i], true);
    whiff_frame(g, i, true);
    // the press's approach run (set on an earlier frame; the bot's own walk waits while it's pending)
    if let Some(dir) = g.players[i].approach.filter(|_| !searching(&mut g.players[i])) {
        locomote(g, i, dir);
    }
    let busy = g.players[i].contact.is_some()
        || g.players[i].pending.is_some()
        || g.players[i].swing.is_some()
        || g.players[i].whiff.is_some()
        || g.players[i].dive.is_some();
    if !busy {
        let goal = ai_wait(g, i).or_else(|| ai_wait_singles(g, i)).unwrap_or(g.players[i].home);
        let dir = bot_run(g, i, goal);
        let dir = if mind.active { dir } else { Vec2::ZERO };
        if ai_serve_step(g, i, dir) {
            return;
        }
        locomote(g, i, dir);
    }
    advance_stroke(g, i, |g| ai_contact_stick(g, i));
}

/// B767: a computer player between ends: its AI state's entry and nothing more (the receive's and the rally's,
/// `doubles_ai::enter_between_ends`; the serve's is the AI update's), standing where the change of ends put it. No
/// routine steps until the next point, so nothing walks, re-rolls or picks a serve spot (slot 5's recording: the
/// AI generator makes the point reset's and the entries' draws on the phase's first frames and none after).
fn ai_between_ends(g: &mut Game, i: usize, mind: &hst_sim::ai::Mind) {
    doubles_ai::enter_between_ends(g, i, mind);
    locomote(g, i, Vec2::ZERO);
}

/// A doubles bot's goal while the ball isn't its own (`hst_sim::position`): its formation spot, walked to once
/// the centre roll passes and until it's inside the centre radius (its own position otherwise). It takes its place
/// at the start of a point and looks again when its team hits and every 30 frames after. None in singles (the
/// serve spot stays the goal).
/// ponytail: the original looks from the partner's shot record (where it means to hit) and also when the partner
/// shapes for a volley at the net (`Formation::hold`); this uses the hitter's position and skips the hold.
fn ai_wait(g: &mut Game, i: usize) -> Option<V3> {
    use hst_sim::position::{Cue, Formation, Return, Team};
    if g.players.len() != 4 {
        return None;
    }
    let mate = i ^ 2;
    let human_mate = g.humans.get(mate) == Some(&true);
    let (p, m) = (g.players[i], g.players[mate]);
    // beside a human the row's formation and doubles centre numbers, beside a bot staggered and the singles ones
    let (rate, radius) = if human_mate {
        (p.ai.doubles_center_rate, p.ai.doubles_center_radius)
    } else {
        (p.ai.singles_center_rate, p.ai.singles_center_radius)
    };
    let formation = p.formation;
    let t = Team { side: p.end, formation, lean: Team::lean(formation, !human_mate, p.ai.style, m.ai.style) };
    let at = |q: &Player| [q.pos[0], q.pos[2]];
    let rng = &mut g.rng.ai;
    let mut roll = || rng.next();
    let pl = &mut g.players[i];
    if pl.ai_form.lane == 0 {
        let starter = g.score.server == i as i32 || g.score.receiver == i as i32;
        pl.ai_form = Formation::start(&t, starter, g.score.side == hst_sim::score::AD_COURT);
        pl.ai_back = Return::new(rate, &mut roll);
        pl.ai_shot = g.shots;
    }
    let ours = g.last_hitter >= 0 && g.last_hitter & 1 == i as i32 & 1;
    let build = g.build;
    let hit = std::mem::replace(&mut pl.ai_shot, g.shots) != g.shots;
    pl.ai_tick = if hit { 0 } else { pl.ai_tick + 1 };
    if ours && (hit || pl.ai_tick as i32 > build.frames(29)) {
        pl.ai_tick = 0;
        let cue = if g.last_hitter == i as i32 { Cue::Me(at(&m)) } else { Cue::Other(at(&g.players[g.last_hitter as usize])) };
        let ball_z = g.flight.ball.pos[2];
        let pl = &mut g.players[i];
        if pl.ai_form.repick(&t, cue, at(&p), ball_z, ours) {
            pl.ai_back = Return::new(rate, &mut roll);
        }
    }
    let pl = &mut g.players[i];
    let spot = pl.ai_form.spot;
    let go = pl.ai_back.step_in(rate, radius, spot, at(&p), build, &mut roll);
    Some(if go { [spot[0], 0.0, spot[1]] } else { p.pos })
}

/// A singles bot's goal while the ball isn't its own (`hst_sim::position::Single`): its centre (10 back for a net
/// player, 11 otherwise), walked to once the centre roll passes and until it's inside the centre radius, or its dash
/// spot in at the net. After each of its shots a net player picks the centre from the shot's zone and may dash; a
/// volley or smash (a baseliner: a smash) dashes, so does a net player seeing a smash and one its serve aim sent in
/// (`ai_serve_dash`). The dash is off once the ball passes it on its own side. None in doubles and before the serve
/// is hit. ponytail: the ALL style's coin is drawn once a point (the game re-draws it every few
/// shots) and shot choice 10's deeper dash spot waits for P11's shot choice.
fn ai_wait_singles(g: &mut Game, i: usize) -> Option<V3> {
    use hst_sim::position::{Court, Single};
    if g.players.len() != 2 || g.phase != Phase::Rally || serve_swinging(g) {
        return None;
    }
    let (p, o) = (g.players[i], g.players[1 - i]);
    let at = |q: &Player| [q.pos[0], q.pos[2]];
    // the app's AI is always level 3
    let reach = hst_sim::ai::Choice::new(0, 0, false).reach;
    let c = Court { side: p.end, reach, rate: p.ai.singles_center_rate, radius: p.ai.singles_center_radius };
    let (target, ball) = (g.marks.red.unwrap_or(at(&o)), [g.flight.ball.pos[0], g.flight.ball.pos[2]]);
    let rng = &mut g.rng.ai;
    let mut roll = || rng.next();
    let pl = &mut g.players[i];
    let mut s = match pl.ai_single {
        Some(s) => s,
        None => {
            // from no shots seen: the first look takes in the serve (or its own return)
            pl.ai_shot = 0;
            let net = p.ai.style == style::NET || p.ai.style == style::ALL && hst_sim::rng::r15(roll()) % 100 < 50;
            Single::start(&c, net, &mut roll)
        }
    };
    if std::mem::replace(&mut pl.ai_shot, g.shots) != g.shots {
        let net_row = p.ai.style != style::BASE;
        if g.last_hitter != i as i32 {
            if net_row && p.ai_seen[0].is_some_and(|x| x.kind == branch::DIVE as i32) {
                s.go_in(&c);
            }
        } else if g.shots == 1 {
            if let Some(d) = p.ai_serve_dash {
                s.dash.get_or_insert(d);
            }
        } else {
            let dash = match p.ai_branch {
                Some(swing::Branch::Smash) => true,
                Some(swing::Branch::Volley) => s.net,
                _ => false,
            };
            s.after_hit(&c, dash, false, target, at(&o), at(&p), &mut roll);
        }
    }
    s.passed(at(&p), ball);
    let go = s.step_in(&c, at(&p), g.build, &mut roll);
    g.players[i].ai_single = Some(s);
    Some(go.map_or(p.pos, |d| [d[0], 0.0, d[1]]))
}

/// B768: a computer server picks its serve spot and wait in the tick its serve state is entered, after every player's
/// turn (each AI object's entry draws first): slot 5's recording draws the entries' 19 and these 2 on the set-up's
/// second tick, the European one all 89 of point 2's new-point draws by then. It walks from the tick after.
fn ai_serve_entered(g: &mut Game) {
    let i = g.score.server as usize;
    let entered = g.players.get(i).and_then(|p| p.ai_mind).is_some_and(|m| m.phase == hst_sim::ai::Phase::Serve);
    if entered && g.phase == Phase::Serve && g.shots == 0 && g.humans.get(i) == Some(&false) {
        ai_serve_entry(g, i);
    }
}

/// A computer server's serve spot and wait (two AI draws), once a serve.
fn ai_serve_entry(g: &mut Game, i: usize) {
    if g.serving.bot_due.is_some() {
        return;
    }
    let (end, ad, doubles) = (g.players[i].end, g.score.side == hst_sim::score::AD_COURT, g.players.len() == 4);
    let build = g.build;
    let mut roll = ai_roll(&mut g.rng);
    let level0 = g.players[i].ai_picks.serve_level == 0;
    let spot = hst_sim::ai::serve_spot(level0, doubles, end, ad, &mut roll);
    let wait = hst_sim::ai::serve_wait_in(&mut roll, build);
    drop(roll);
    g.players[i].ai_serve = (spot, wait);
    g.players[i].ai_serve_swing = None;
    g.serving.bot_due = Some(serve::AiPress::default());
}

/// The AI's serve state: on entering it a timing draw (ending with the net count), then it walks the baseline to
/// its spot, waits there 60 to 119 frames and tosses; the swing is timed by its serve error (a badly timed strong
/// toss then goes wide or long, as in the original).
/// The serve level picks the spot, the toss and the aim; the swing kind and its stick are drawn as it presses
/// (`hst_sim::aim`), the press counts down to the AI's own contact pick (rising for a quick serve; `serve::AiPress`).
/// ponytail: the original aims the frame before the contact; the server stands still, so this aims at the press.
fn bot_serve(g: &mut Game, i: usize) {
    ai_serve_entry(g, i);
    // the aim, the frame before the contact (`serve_turn` hits as `left` runs out)
    if g.players[i].ai_serve_swing.is_some() && g.serving.swing.is_some_and(|sw| sw.left <= 2) {
        ai_serve_aim(g, i);
    }
    let s = g.serving;
    let mut stick = Vec2::ZERO;
    let press = if s.toss.is_none() {
        let (spot, wait) = g.players[i].ai_serve;
        let d = spot - g.players[i].pos[0];
        if d.abs() >= g.build.serve_walk() {
            stick.x = d.signum();
            None
        } else if wait > 0 {
            g.players[i].ai_serve.1 -= 1;
            None
        } else {
            Some(ai_toss_kind(g, i))
        }
    } else if let (true, None, false, Some(toss)) = (s.tossed, s.swing, s.whiffed, s.toss) {
        let (err, quick) = (g.players[i].ai_timing.serve, g.players[i].ai_picks.quick_serve);
        let mut due = s.bot_due.unwrap_or_default();
        // the path's frame 180 needs the one after it for its speed
        let pick = || serve::ai_search(&g.serve_data[i], toss, quick, &predicted_path(g, serve::AI_LOOK.end() + 2));
        let pressed = due.step(err, pick);
        g.serving.bot_due = Some(due);
        pressed.then(|| ai_serve_kind(g, i, toss))
    } else {
        None
    };
    serve_turn(g, i, stick, press);
}

/// A computer player's aim at its contact (`hst_sim::aim`): the doubles chooser from the four players' spots, the
/// singles rally chooser from its own and its opponent's, as the stick a human would hold (world x, z).
/// The volley and high-ball levels are the AI's picks; the aim and its button are kept on the player (`ai_press`).
/// ponytail: the exhibition level is always 3 (P11a), the mark is the opponent's spot, the reach heights are the contact's own (never low), the singles return of serve
/// and the short-ball flag aren't kept; the kind-1 contact (its own search) isn't told apart from a ground stroke.
fn ai_aim(g: &mut Game, i: usize) -> Vec2 {
    use hst_sim::aim::{Look, Pair, contact};
    let p = g.players[i];
    let at = |j: usize| [g.players[j].pos[0], g.players[j].pos[2]];
    let kind = match (p.dive.is_some(), p.contact.map(|c| c.swing.branch)) {
        (true, _) => contact::DIVE,
        (_, Some(swing::Branch::Volley)) => contact::VOLLEY,
        (_, Some(swing::Branch::Smash)) => contact::SMASH,
        _ => contact::TIERED,
    };
    let rng = &mut g.rng;
    let stick = if g.players.len() == 4 {
        let l = Pair {
            me: at(i),
            mate: at(i ^ 2),
            opp: [at(i ^ 1), at(i ^ 3)],
            side: p.end,
            singles: false,
            kind,
            volley_level: p.ai_picks.volley_level,
            level: 3,
            formation: p.formation,
            smash_third: false,
        };
        p.ai.pair_aim(&l, &mut ai_roll(rng))
    } else {
        let o = at(i ^ 1);
        let (volley_level, high_level) = (p.ai_picks.volley_level, p.ai_picks.high_level);
        let l = Look { me: at(i), opp: o, side: p.end, singles: true, kind, mark: o, level: 3, volley_level, high_level, ..Default::default() };
        p.ai.rally_aim(&l, &mut false, &mut ai_roll(rng))
    };
    g.players[i].ai_press = Some((Vec2::new(stick.stick[0], stick.stick[2]), hst_sim::aim::button(stick.plan)));
    Vec2::new(stick.stick[0], stick.stick[2])
}

/// A pad button (`aim::button`: ✕, ○, △) as the app's shot kind.
fn button_kind(b: u8) -> i32 {
    match b {
        hst_sim::aim::button::CIRCLE => kind::SLICE,
        hst_sim::aim::button::TRIANGLE => kind::LOB,
        _ => kind::TOPSPIN,
    }
}

/// The stick a computer player holds at its contact: the one aimed at its press, as its routine held it out the frame
/// before (`doubles_ai::holds_out_stick`: the receive's push lands there; a fresh aim if it has none),
/// bent by the singles kind lock off a flat or drop shot the button didn't ask for. The aim reads it as the pad
/// state the AI wrote, in steps of 1/127 (`ai_stick`), as the serve's: both bot matches' returns land as recorded
/// only with it.
fn ai_contact_stick(g: &mut Game, i: usize) -> Vec2 {
    let Some((stick, b)) = g.players[i].ai_press.take() else { return ai_stick(ai_aim(g, i)) };
    if g.players.len() != 2 {
        return ai_stick(stick);
    }
    let (ai, end) = (g.players[i].ai, g.players[i].end);
    let s = ai.lock_stick(b, [stick.x, 0.0, stick.y, 0.0], end, &mut ai_roll(&mut g.rng));
    ai_stick(Vec2::new(s[0], s[2]))
}

/// A serving computer player's toss (`AiParams::serve_toss`) as the press kind `serve_turn` reads.
fn ai_toss_kind(g: &mut Game, i: usize) -> i32 {
    let p = g.players[i];
    let plan = hst_sim::ai::AiParams::serve_toss(
        g.rally.faults > 0,
        p.ai_second,
        p.ai_picks.serve_level,
        &mut ai_roll(&mut g.rng),
    );
    button_kind(hst_sim::aim::button(plan))
}

/// A serving computer player's swing (`AiParams::serve_swing`), kept for its aim.
fn ai_serve_kind(g: &mut Game, i: usize, toss: Toss) -> i32 {
    let toss = match toss {
        Toss::Strong => hst_sim::aim::plan::TOSS_STRONG,
        Toss::Weak => hst_sim::aim::plan::TOSS_WEAK,
        Toss::Under => hst_sim::aim::plan::TOSS_UNDER,
    };
    let swing = g.players[i].ai.serve_swing(toss, &mut ai_roll(&mut g.rng));
    g.players[i].ai_serve_swing = Some(swing);
    button_kind(hst_sim::aim::button(swing))
}

/// A serving computer player's aim (`serve_aim`, kept as the serve's stick) for its kept swing, and in singles the
/// net dash.
fn ai_serve_aim(g: &mut Game, i: usize) {
    let Some(swing) = g.players[i].ai_serve_swing.take() else { return };
    let p = g.players[i];
    let mut roll = ai_roll(&mut g.rng);
    let ad = g.score.side == hst_sim::score::AD_COURT;
    let (s, dash) = if g.players.len() == 2 {
        // the app's AI is always level 3
        let reach = hst_sim::ai::Choice::new(0, 0, false).reach;
        let (s, dash, spot) =
            p.ai.serve_aim_singles(p.ai_picks.serve_level, swing, ad, p.hand < 0.0, p.end, reach, &mut roll);
        (s, dash.then(|| spot.unwrap_or([0.0, -reach * p.end])))
    } else {
        (p.ai.serve_aim(p.ai_picks.serve_level, swing, ad, p.hand < 0.0, p.end, &mut roll), None)
    };
    drop(roll);
    g.players[i].ai_serve_dash = dash;
    g.serving.bot_aim = Vec2::new(s[0], s[2]);
}

/// A character's strong-toss chance (%) on a second serve, from the game program's per-character table.
fn ai_second_toss(iso: &mut Iso, n: usize) -> i32 {
    let (cnf, bin) = (
        iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"),
        iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"),
    );
    hst_data::exe::Game::new(&cnf, &bin).expect("supported disc").second_toss()[n]
}

/// The AI's draws on its generator.
fn ai_roll(rng: &mut Rngs) -> impl FnMut() -> u32 + '_ {
    move || rng.ai.next()
}

/// The AI object's per-frame update (`hst_sim::ai::Mind`), ahead of the routine `bot` runs for it: the point
/// reset on its first frame (with a timing draw), the state its role gives it, the hand-over to the rally once its
/// serve is played (its return's is the receive routine's word, in `doubles_ai::step`), and the point-over messages (a coin flip whether it keeps moving; an ALL-style
/// player's net rate moved by how its pick fared).
/// The receive and rally routines are `doubles_ai::step`'s, the serve `bot_serve`'s; each match makes its minds afresh.
fn ai_update(g: &mut Game, i: usize) -> hst_sim::ai::Mind {
    use hst_sim::ai::Phase as Ai;
    let partner_bot = ai_setup::net_pick(g, i);
    let (style, heard) = (g.players[i].ai.style, g.players[i].ai_heard);
    let mut m = g.players[i].ai_mind.unwrap_or_default();
    if heard == 0 {
        m.reset(g.players[i].ai_mind.is_none(), partner_bot, &mut ai_roll(&mut g.rng));
        doubles_ai::point_setup(g, i, g.players[i].ai_mind.is_none(), partner_bot);
        g.players[i].ai_heard = 1;
        ai_draw(g, i, None);
        m.count(&mut ai_roll(&mut g.rng));
        // the new-point message: every AI resets and draws in this tick, its state's entry comes the next
        g.players[i].ai_mind = Some(m);
        return m;
    }
    match m.phase {
        Ai::Start => {
            // the serve state's entry draws the timing errors and the count again
            if m.start(g.score.server == i as i32, g.score.receiver == i as i32) == Ai::Serve {
                ai_draw(g, i, None);
                m.count(&mut ai_roll(&mut g.rng));
            }
        }
        Ai::Serve => {
            // P131: over once its stroke is (`serve_stroke_over`), in the serve or rally phase only; the rally's
            // entry is made in this tick (`bot`, `doubles_ai::hand_over`), its routine runs from the next
            if matches!(g.phase, Phase::Serve | Phase::Rally) && serve_stroke_over(g, i) {
                m.phase = Ai::Rally;
            }
        }
        // the receive goes over on the routine's own word, in its step, singles and doubles (P11k6, P132)
        Ai::Receive | Ai::Rally => {}
    }
    if g.phase == Phase::Post && heard == 1 {
        m.point_over(&mut ai_roll(&mut g.rng));
        g.players[i].ai_heard = 2;
    }
    if heard == 2 && g.post.as_ref().is_some_and(|p| p.reacted && p.event.is_some()) {
        let won = i as i32 & 1 == g.post_winner;
        m.point_result(style, won, &mut ai_roll(&mut g.rng));
        g.players[i].ai_heard = 3;
    }
    g.players[i].ai_mind = Some(m);
    m
}

/// The AI hears a shot: re-entering the rally (`again`, `doubles_ai::heard_hit`) it looks again at its net pick (a
/// new ball path), and it counts its own team's hits toward the next one.
fn ai_heard_shot(g: &mut Game, i: usize, own: bool, again: bool) {
    let Some(mut m) = g.players[i].ai_mind else { return };
    if again {
        m.rally(&mut ai_roll(&mut g.rng));
    }
    if own {
        m.own_hit();
    }
    g.players[i].ai_mind = Some(m);
}

/// The rally phase the serve's swing asked for (`Game::rally_due`), as the match turns to it at the start of its next
/// frame, before anything moves: play's ball step that follows is the game's next frame's.
fn enter_rally(g: &mut Game) {
    if g.phase == Phase::Serve {
        g.phase = Phase::Rally;
        g.umpire.rally();
    }
}

/// Whether the serve's swing has started and the ball isn't struck yet: the match is in rally from the tick after the
/// press, but the server still plays its serve (`serve_turn`) and nothing the serve set-up kept off starts yet.
fn serve_swinging(g: &Game) -> bool {
    g.phase == Phase::Rally && g.shots == 0 && (g.serving.swing.is_some() || g.serving.whiffed)
}

/// What drawing blends from: facing and camera as the last tick left them.
fn remember(mut g: ResMut<Game>) {
    g.prev_view = g.cam.view;
    for p in &mut g.players {
        p.prev_facing = p.facing;
    }
}

fn simulate(mut g: ResMut<Game>, hits: Option<Res<bodyhit::Hits>>, posed: Option<Res<bodyhit::Posed>>, bones: Option<Res<bodyhit::Bones>>, figures: Query<&Figure, With<Motion>>) {
    if g.phase == Phase::Serve {
        (g.body_hit, g.body_heard_due) = (None, false);
    }
    let g2 = &mut *g;
    if std::mem::take(&mut g2.rally_due) {
        enter_rally(g2);
    }
    g2.instant.ticks += 1;
    // she steps first, the scoreboard's calls come after (the game's order); a phase message the match sends
    // below (verdict, serve, change of ends) is the next tick's phase entry in the game, which reaches her
    // before that tick's step: the same sequence for her, only the voice is out a tick sooner (`VOICE_LAG`)
    let playing = g2.umpire_voice != 0;
    g2.umpire.step(playing, g2.flight.ball.pos);
    // the gallery and the emitters step after the walkers, in `npcs::step` (the game's order)
    let players: Vec<V3> = g2.players.iter().map(|p| p.pos).collect();
    g2.cam.step(&Scene {
        players: &players,
        ball: g2.flight.ball.pos,
    });
    if std::mem::take(&mut g2.cam_cut) {
        g2.prev_view = g2.cam.view; // a cut doesn't blend
    }
    match g.phase {
        // only the toss flies while the serve is set up
        Phase::Serve if !g.serving.tossed => return,
        Phase::Serve => {}
        Phase::ChangeEnds(0) => return next_point(&mut g, false),
        Phase::ChangeEnds(n) => return g.phase = Phase::ChangeEnds(n - 1),
        Phase::Post => {
            let g = &mut *g;
            let mut post = g.post.take().expect("post-point state");
            let (reacted, paused, showing) = (post.reacted, post.paused(), post.showing());
            let calling_match = post.calling_match;
            // her call line has ended (it started the tick the point was decided)
            let idle = post.tick > 0 && g.umpire_voice <= post.calling_match as u64;
            let press = std::mem::take(&mut g.post_press);
            let step = post.step_with(&mut g.score, &mut g.rally, &g.board, idle, press);
            if instant_replay::own_coming(g) {
                // B1051: held back for the game's own replay, whose post-point reacts instead
                post.reacted = reacted;
            }
            if let Some(event) = post.event {
                if paused && !post.paused() {
                    g.umpire.call_score(&g.score, Some(event), g.post_winner);
                }
                if post.showing() && !showing {
                    g.umpire.announce(&g.score, event, g.post_winner);
                }
                if post.reacted && !reacted {
                    react(g, event);
                }
            }
            if post.calling_match && !calling_match {
                // ponytail: the game also stops the players here (they freeze until the match-over phase)
                g.umpire.call_match();
            }
            match step {
                None => g.post = Some(post),
                Some(Next::Serve) => return next_point(g, true),
                Some(Next::ChangeEnds) => {
                    doubles_ai::heard(g, msg::CHANGE_ENDS);
                    redraw_effects_seed(g);
                    reseed_sound(g);
                    g.gallery.hush();
                    g.whistle.0 = false;
                    g.umpire.start(true, g.flight.ball.pos);
                    // the change-ends tune, cued as the phase is entered
                    g.jingle = Some(0);
                    change_ends_placement(g);
                    return g.phase = Phase::ChangeEnds(hst_sim::flow::change_ends(g.build));
                }
                Some(Next::MatchOver) => {
                    // ponytail: the match-over phase isn't played: the next match starts once her match call is over
                    g.umpire.match_over();
                    match_stats::match_over(g);
                    g.score = Score::new();
                    g.first_serve = true;
                    g.last_stroke = None;
                    g.players.iter_mut().for_each(|p| p.stance = 3.0);

                    return next_point(g, true);
                }
            }
        }
        Phase::Rally => {}
    }
    let g = &mut *g;
    check_rally(g);
    g.prev_ball = g.flight.ball.pos;
    let (shot, surface) = (g.shot, &COURTS[g.court]);
    g.flight.in_play = g.shots > 0;
    g.flight.rally = g.phase == Phase::Rally;
    let (before, touched) = (g.flight.bounces, g.flight.special_contacts);
    g.flight.step_world(&shot, surface, &g.world.0, &g.world.1);
    if g.flight.special_contacts != touched {
        cancel_locks(g, None);
    }
    if touched == 0 && g.flight.special_contacts > 0 {
        g.path_base = g.hit_flight.predicted_contacts(&shot, surface, g.since_hit);
    }
    if g.flight.special_contacts != touched {
        doubles_ai::net_touch(g);
    }
    // bounce sounds stop once the point is decided (the deciding bounce still plays)
    let (n, (at, material)) = (g.flight.bounces, g.flight.landing);
    let bounce = (n != before && n > 0 && g.phase == Phase::Rally).then_some((n, &material));
    if n != before && n == 1 && material.court {
        g.finish.bounce(at, g.flight.ball.vel);
        if g.phase == Phase::Rally {
            instant_replay::bounce(g, at, g.flight.ball.vel);
        }
    }
    let smash = g.smashed.then(|| g.build.kmh(g.flight.ball.vel));
    g.sounds
        .extend(g.bounces.frame(bounce, smash).into_iter().map(|p| (p, at)));
    g.whistle.0 &= n == 0;
    bodyhit::detect(g, hits.as_deref(), posed.as_deref(), bones.as_deref(), &figures);
    g.since_hit += 1;
    if g.phase != Phase::Rally || g.shots == 0 && !g.serving.whiffed {
        return;
    }
    let Some(body) = deciding(g) else { return };
    let verdict = g.rally.judge(body);
    match_stats::point(g, verdict.call, verdict.winner);
    g.finish.point_over(&g.rally, verdict.call, g.players.len() > 2);
    let why = CALLS[verdict.call as usize];
    let Some(team) = verdict.winner else {
        g.umpire
            .point_over(None, 0, g.score.swapped, verdict.call);
        g.message = if verdict.call == 2 {
            "Fault - second serve".into()
        } else {
            format!("{why} - serve again")
        };
        info!("no point: {why} after {} frames", g.since_hit);
        g.post = Some(PostPoint::called(None, verdict.call, &g.board).in_build(g.build));
        g.phase = Phase::Post;
        return;
    };
    g.post_winner = team as i32;
    let before = g.score.clone();
    let event = g.score.point(&g.rules, team);
    match_stats::scored(g, &before, event, team);
    g.umpire
        .point_over(event, team as i32, g.score.swapped, verdict.call);
    instant_replay::point(g, team, event, verdict.call);
    g.score.note_tiebreak_start();
    g.gallery_game = matches!(event, Some(Event::Game | Event::Set));
    // ponytail: played at the verdict; the game's director cues it a little later in the post-point sequence
    g.jingle = match event {
        Some(Event::Set) if g.score.match_over => Some(
            if g.humans
                .iter()
                .enumerate()
                .any(|(i, &h)| h && i & 1 == team)
                // the side the ceremony shows won: a bot-only match too (P26c)
                || !g.humans.iter().enumerate().any(|(i, &h)| h && i & 1 != team)
            {
                3
            } else {
                4
            },
        ),
        Some(Event::Set) => Some(2),
        Some(Event::Game) => Some(1),
        _ => None,
    };
    let applause = if g.gallery_game {
        sound::favoured(&g.humans)[team].then_some(false)
    } else {
        let won = g.last_hitter & 1 == team as i32;
        g.finish.applause(&g.rally, won, g.body_hit.is_some(), g.flight.contacts, g.players.len() > 2)
    };
    if let Some(r) = sound::reaction(verdict.call, g.gallery_game, applause, &mut g.errors) {
        // taken in `npcs::step`, after the cheerers are picked
        g.applause = Some(r);
    }
    let who = format!("team {}", team + 1);
    g.message = match event {
        Some(Event::Set) if g.score.match_over => format!("{why} - match to {who}"),
        Some(Event::Set) => format!("{why} - set to {who}"),
        Some(Event::Game) => format!("{why} - game to {who}"),
        _ => format!("{why} - point to {who}"),
    };
    info!(
        "point: {who} ({why}) after {} frames, {event:?} {:?}",
        g.since_hit, g.score
    );
    let mut post = PostPoint::called(
        Some(event.expect("match in progress")),
        verdict.call,
        &g.board,
    )
    .in_build(g.build);
    post.before = Some(before);
    g.post = Some(post);
    g.phase = Phase::Post;
}

/// The game's rally check reads the ball a tick after it moved (B723), once that tick's strokes are struck and before
/// it moves again: a stroke the tick after a ball's bounce out keeps the rally going (M183a1, recorded tick 27401).
fn check_rally(g: &mut Game) {
    if g.deciding.is_some() || g.phase != Phase::Rally || g.shots == 0 && !g.serving.whiffed {
        return;
    }
    let f = &g.flight;
    let view = BallState { call: f.call, contacts: f.contacts, stopped: f.at_rest, pos: f.ball.pos };
    if g.rally.check(&view, g.shots, g.last_hitter, g.score.server, g.body_hit, true) {
        g.deciding = Some((1, g.body_hit));
    }
}

/// B723: the point-over phase starts the tick after the rally check's verdict, scored then; the check stays shut in
/// between. Returns the body hit to judge with on the tick the point is scored.
fn deciding(g: &mut Game) -> Option<Option<i32>> {
    let (n, body) = g.deciding?;
    if n == 0 {
        g.deciding = None;
        return Some(body);
    }
    g.deciding = Some((n - 1, body));
    None
}

/// How deep behind the net a player reacts to a point: 4 m behind the baseline. The reaction pulls a player standing
/// deeper (the run back after a lob can take them to the mover's 17.885 m) forward to it, keeping their x (M183a1,
/// from slot 5's recording).
const REACTION_DEPTH: f32 = 15.885;

fn reaction_depth(pos: &mut [f32; 3]) {
    if pos[2].abs() > REACTION_DEPTH {
        pos[2] = REACTION_DEPTH.copysign(pos[2]);
    }
}

/// Every player's reaction to the point (`hst_sim::motion::reaction`): winners `gu`, losers `di` (`_set` when the
/// point ends a game), sometimes a team reaction instead, each player's own pick, in singles too (B1061).
/// The team pick draws from the shared generator.
fn react(g: &mut Game, event: Event) {
    doubles_ai::heard(g, msg::REACTION);
    // the players' handler: the reaction cancels every lock (B128)
    cancel_locks(g, None);
    let n = g.players.len() as i32;
    let winner = g.post_winner;
    let mut taken = Vec::new();
    for i in 0..g.players.len() {
        let won = i as i32 & 1 == winner;
        let base = motion::reaction(
            g.body_hit == Some(i as i32),
            n,
            won,
            matches!(event, Event::Game | Event::Set),
            false,
        );
        // B1051: on a point the game's own replay shows, every player plays the plain motion, with no team pick or draw
        let id = if !instant_replay::own_point(g) {
            let draw = |m: u32| g.rng.shared.r15() % m;
            let id = motion::team_reaction(base, g.chars[i], &taken, draw);
            if id >= motion::id::TEAM {
                taken.push(id - motion::id::TEAM);
            }
            id
        } else {
            base
        };
        // B619: the reaction cuts the player's emote line still sounding
        g.lines.push(emote::Line::Cut(i));
        let p = &mut g.players[i];
        p.vel = Vec2::ZERO;
        reaction_depth(&mut p.pos);
        (p.whiff, p.pending, p.approach) = (None, None, None);
        // the reaction ends an emote (B278)
        p.emote = 0;
        // the reaction ends a serve's follow-through
        p.served = None;
        // the ball's target keeps the hit-by-the-ball motion it has played since the hit, in place
        // ponytail: one the reaction finds unfinished isn't snapped to its end (in a match it has long ended by then)
        if bodyhit::standing(g, i) {
            g.players[i].root = None;
            continue;
        }
        let p = &mut g.players[i];
        set_motion(p, id, 1.0, false, None);
        let spot = [p.pos[0], p.pos[1], p.pos[2], 1.0];
        p.root = Some(Root {
            motion: id as usize,
            base: spot,
            acc: spot,
            t: 0.0,
        });
    }
}

/// A bot took over a seat mid-point (online, `recover`): the point is played again, as after a let (a seat that
/// was a human's has no AI that knows the point under way, so it would stand still until the next one).
fn replay_point(g: &mut Game) {
    if matches!(g.phase, Phase::Serve | Phase::Rally) {
        (g.score.let_, g.rally.let_) = (true, true);
        next_point(g, true);
    }
}

/// Leave the point: next server, receiver and side, and set up the serve. `fresh`: not after a change of ends.
fn next_point(g: &mut Game, fresh: bool) {
    g.umpire.serve(fresh, false, g.flight.ball.pos);
    g.music_hold = false;
    g.gallery.hush();
    // B943: a ball struck after the call (a fault's return) may still be in the air: its whistle ends here
    g.whistle.0 = false;
    for e in &mut g.emitters {
        e.reset(None);
    }
    g.score.next_point(&g.rules);
    g.rally.next_point();
    g.rally.new_point();
    g.deciding = None;
    instant_replay::new_point(g);
    g.shots = 0;
    g.last_hitter = -1;
    g.marks = Marks::default();
    g.phase = Phase::Serve;
    doubles_ai::heard(g, msg::SERVE);
    g.message.clear();
    reset_positions(g);
    g.finish.new_point(&g.score, &g.rules);
    crate::point_clouds(&mut g.rng, g.score.games_played as usize);
    placement_draws(g, !fresh);
    // a point's end leaves for the next point (or match): the sound manager reseeds as on a change of ends
    if fresh {
        reseed_sound(g);
    }
}

/// The effects hear the change of ends message (before the sound manager) and take a fresh `rand()` seed, which the
/// next serve's effects LCG restart uses.
fn redraw_effects_seed(g: &mut Game) {
    g.effects_seed = Some(g.rng.rand.next());
}

/// The sound manager's reseed messages (match start, change of ends, a new point after a point): the hit sparks
/// roll their whole table from the generator as it was (those draws are lost), then it takes a fresh `rand()` seed.
fn reseed_sound(g: &mut Game) {
    g.respark = Some(g.rng.sound.clone());
    g.rng.change_ends();
}

/// Orbit rig parameters that put the eye at `eye` looking along `forward` (game space).
fn orbit_from(eye: [f32; 3], forward: [f32; 3]) -> (Vec3, f32, f32) {
    // game space → Bevy: (x, -y, -z)
    let back = -Vec3::new(forward[0], -forward[1], -forward[2]).normalize();
    (
        Vec3::new(eye[0], -eye[1], -eye[2]),
        (-back.y).asin(),
        back.x.atan2(back.z),
    )
}

/// The original's match camera (`hst_sim::camera`; online, this machine's own: `own_camera`).
fn camera(
    g: Res<Game>,
    own: Option<Res<own_camera::OwnCam>>,
    time: Res<Time<Fixed>>,
    window: Query<&Window>,
    mut q: Query<(&mut Orbit, &mut Projection, &mut Transform)>,
) {
    let Ok((mut o, mut proj, mut tf)) = q.single_mut() else {
        return;
    };
    // between the last two ticks' views
    let (v0, v) = own_camera::shown(&g, own.as_deref());
    let a = time.overstep_fraction();
    let mix = |x: V3, y: V3| Vec3::from(x).lerp(Vec3::from(y), a).to_array();
    let (eye, pitch, yaw) = orbit_from(mix(v0.eye, v.eye), mix(v0.rot[2], v.rot[2]));
    let fov = v0.fov + (v.fov - v0.fov) * a;
    o.radius = 40.0;
    o.pitch = pitch;
    o.yaw = yaw;
    o.focus = eye - Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0) * Vec3::Z * o.radius;
    // this frame's view: the base's `orbit` already ran (before every mode's Update, B288)
    *tf = o.transform();
    if let Projection::Perspective(p) = &mut *proj {
        // never show less than the game's 4:3 picture: windows narrower than 4:3 widen vertically
        let aspect = window
            .single()
            .map_or(4.0 / 3.0, crate::play::widescreen::scene_aspect);
        p.fov = 2.0 * (fov.tan() * SHOWN_ASPECT.max(1.0 / aspect)).atan();
        // the cut-aways come within a metre of the players; Bevy's reverse-Z float depth keeps the layered character
        // models apart at 40 m all the same (a 5 m near plane cut the near ground and players out of the cut-aways)
        p.near = 0.1;
    }
}

/// One frame of the smash search: grow the predicted path by 15 entries (until it has bounced twice; not on the
/// launch frame, N4a) and search it; the yellow marker goes once the live ball bounces.
fn smash_frame(g: &mut Game) {
    g.marks.start = false;
    let fresh = std::mem::take(&mut g.marks.fresh);
    if g.flight.bounces > 0 {
        g.marks.smash = None;
    }
    let (shot, court) = (g.shot, &COURTS[g.court]);
    let Some((search, path, f)) = &mut g.marks.smash else {
        return;
    };
    if !fresh && path.last().is_some_and(|e| e.bounces < 2) {
        for _ in 0..15.min(PATH_MAX - path.len()) {
            f.step(&shot, court);
            path.push(path_entry(f));
        }
    }
    g.marks.start = search.search(path);
}

fn draw(
    g: Res<Game>,
    time: Res<Time<Fixed>>,
    mut figures: Query<(&Figure, &mut Transform)>,
    mut ball: Query<(&BallView, &mut Transform), Without<Figure>>,
) {
    let a = time.overstep_fraction();
    for (f, mut t) in &mut figures {
        let p = g.players[f.0];
        t.translation = Vec3::from(p.prev).lerp(Vec3::from(p.pos), a);
        // the models face their local +z; `facing` is the stand-in yaw (0 = facing −z); left-handers mirrored
        let turn = |y: f32| Quat::from_rotation_y(y - std::f32::consts::PI);
        t.rotation = turn(p.prev_facing).slerp(turn(p.facing), a);
        t.scale = Vec3::new(p.hand, 1.0, 1.0) * g.offbeat.scale();
    }
    for (v, mut t) in &mut ball {
        // the shadow: ball_shadow
        if !v.0 {
            t.translation = Vec3::from(g.prev_ball).lerp(Vec3::from(g.flight.ball.pos), a);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn start_effects(
    mut g: ResMut<Game>,
    mut fx: ResMut<effects::Impacts>,
    mut sparks: ResMut<effects::HitSparks>,
    mut flight: ResMut<effects::BallFlight>,
    mut bounce: ResMut<effects::BallBounce>,
    mut marks: ResMut<effects::LandingMarks>,
    mut transforms: Query<&mut Transform>,
    mut commands: Commands,
) {
    smash_frame(&mut g);
    let up = landing_shown(&g);
    marks.red_at = g.marks.red.or(g.marks.serve_red).filter(|_| up);
    marks.smash_at = g.marks.smash.as_ref().and_then(|(s, _, _)| s.at()).filter(|_| up);
    marks.tick(g.marks.start);
    let hit = g.hit_effect.take();
    if let Some(h) = hit {
        fx.start(h, &mut transforms);
    }
    if let Some(mut mt) = g.respark.take() {
        sparks.restart(&mut mt);
    }
    sparks.frame(hit, &mut g.rng.sound, &mut commands);
    // a ghost ball (offbeat) takes its trail and glow with it
    let dead = !matches!(g.phase, Phase::Serve | Phase::Rally) || offbeat::ghosted(&g);
    flight.frame(
        hit,
        dead,
        g.flight.ball.pos,
        g.flight.last,
        g.prev_ball,
        &mut commands,
    );
    let f = &g.flight;
    let smash = g.smashed && g.build.kmh(f.ball.vel) >= 85.0;
    bounce.frame(
        f.bounces,
        f.landing.0,
        f.ball.vel,
        f.normal,
        f.landing.1.court,
        smash,
        marks_age(&g),
        bounce_recorded(&g),
        &mut transforms,
    );
}

/// Whether the landing markers may show: the original's marker manager drops both on the players' reaction to the
/// point (the reaction message), so they're gone through the rest of the point-over and the change of ends (B193); `g.marks`
/// itself is kept until the next point (the AI reads it).
fn landing_shown(g: &Game) -> bool {
    !NO_MARKS.load(std::sync::atomic::Ordering::Relaxed) && !matches!(g.phase, Phase::ChangeEnds(_)) && !g.post.as_ref().is_some_and(|p| p.reacted)
}

/// Whether a bounce now leaves a contact record, as the original's ball step: only once its game phase is past the
/// serve (from the tick after the serve's swing press), so a toss that drops untouched makes no bounce effects.
fn bounce_recorded(g: &Game) -> bool {
    match g.phase {
        Phase::Serve => g.serving.swing.is_some() || g.serving.whiffed,
        _ => true,
    }
}

/// Whether the ball marks age this tick: from the serve's swing (the play phase's enter) until the players react
/// to the point (the reaction message); after a fault, until the next serve's set-up. Nothing else clears them: a mark goes
/// when its 1800 ticks run out or a 21st pushes it off.
fn marks_age(g: &Game) -> bool {
    match g.phase {
        Phase::Serve => g.serving.swing.is_some(),
        Phase::Rally => true,
        Phase::Post => g.post.as_ref().is_some_and(|p| !p.reacted),
        Phase::ChangeEnds(_) => false,
    }
}

/// Which of the game's motions each player plays (by its motion number): the serve's stance, baseline walk,
/// toss and swing; a locked stroke's swing (timed so its contact pose, frame 8, meets the ball); otherwise the
/// stand/run motion the game picks (`locomote`).
fn motions(mut g: ResMut<Game>, mut q: Query<(&Figure, &mut Motion)>) {
    for (f, mut m) in &mut q {
        let i = f.0;
        let Some(id) = motion_command(&g, i, &mut m) else { continue };
        // a mod's emote holds the player for its own clip (the take this set draws), not the donor's
        if g.players[i].emote > 0
            && let Some(t) = g.data[i].emote_ticks(id, m.sets)
        {
            g.players[i].emote = t - 1;
        }
    }
}

/// Player `i`'s motion command for this tick into its motion `m`, as the motion step will play it. Returns the
/// motion the player's own command (re)started, if it did.
pub(in crate::play) fn motion_command(g: &Game, i: usize, m: &mut Motion) -> Option<usize> {
    {
        let p = &g.players[i];
        m.arm = p.arm;
        m.racket = p.racket;
        // a whiffed serve's miss motion plays on through the fault's call, until the players react (B270: a
        // double fault's reaction takes the server too)
        let serving = (g.phase == Phase::Serve || serve_swinging(g) || g.serving.whiffed && !g.post.as_ref().is_some_and(|p| p.reacted))
            && g.score.server == i as i32
            || change_ends::server(g) == Some(i);
        // an emote before the toss (B231) plays its own motion, then the stance comes back
        if serving && p.emote == 0 {
            let s = g.serving;
            let under = s.toss == Some(Toss::Under);
            let stance = if (motion::id::SERVE_STANCE as usize..=motion::id::SERVE_RIGHT as usize).contains(&p.cmd.id) { p.cmd.id } else { motion::id::SERVE_STANCE as usize };
            // the change of ends' first tick: the server jumps to the new end, so the stance cuts in instead of
            // crossfading from the last point's pose (a dive drawn lying at the new end), as the idle players do
            if g.phase == Phase::ChangeEnds(hst_sim::flow::change_ends(g.build)) && s.toss.is_none() {
                let serial = m.serial;
                m.set(stance, 1.0, false, None, serial);
            }
            match (s.toss, s.swing) {
                // the baseline walk's motion (`serve_turn`), standing before it
                (None, _) => m.play(stance, 1.0, true),
                (Some(_), Some(sw)) => {
                    let (id, speed) = motion::serve_swing(under, sw.frames as i32);
                    // the speed is set once, at the swing's start
                    let speed = if m.id == id as usize {
                        m.clock.speed
                    } else {
                        speed
                    };
                    m.play(id as usize, speed, false);
                }
                // a whiffed swing plays at speed 1 through its contact pose, then its miss motion (`serve_whiff`)
                (Some(_), None) if s.whiffed => {
                    let swing = motion::serve_swing(under, 0).0 as usize;
                    let miss = motion::whiff(swing as i32).unwrap_or(motion::id::WHIFF_SMASH) as usize;
                    let id = if m.id == miss || m.id == swing && m.clock.time > SWEET_FRAME as f32 { miss } else { swing };
                    // the miss motion run out (a double fault's call outlasts it), the stance until the reaction (B270)
                    let out = g.data[i].motions.get(&miss).is_some_and(|c| m.id == miss && m.clock.time >= c.length);
                    if m.id == 0 || out {
                        m.play(0, 1.0, true)
                    } else {
                        m.play(id, 1.0, false)
                    }
                }
                (Some(_), None) => m.play(motion::serve_toss(under) as usize, 1.0, false),
            }
            return None;
        }
        // B535: everyone but the next server stands idle through the change of ends
        if change_ends::idle(g, i) {
            change_ends::hold_idle(g, m);
            return None;
        }
        // the serve swing plays on (at speed 1) through the server's follow-through
        if p.served.is_some() {
            m.serial = p.cmd.serial;
            m.clock.speed = 1.0;
            m.face_clock.speed = 1.0;
            return None;
        }
        let c = p.cmd;
        let set = c.serial != m.serial;
        if set {
            m.set(c.id, c.speed, c.looping, c.hold, c.serial);
            // a doubles team reaction: the point's losers show its `_2` face, five on from the winners'
            if c.id >= motion::id::TEAM as usize && i as i32 & 1 != g.post_winner {
                m.face += 5;
            }
        }
        m.clock.speed = c.speed;
        // a dive whose slide a blocked move cut short: the receive motion restarts at time 5 and plays on
        if g.players[i].dive.is_some_and(|d| d.restarted()) {
            (m.clock.time, m.clock.speed) = (5.0, 1.0);
        }
        set.then_some(c.id)
    }
}

/// Balloons live their fade-in, hold and fade-out, in simulation frames.
fn age_balloons(mut g: ResMut<Game>) {
    for p in &mut g.players {
        if let Some((b, age)) = p.balloon {
            p.balloon = serve::balloon_alpha(age + 1).map(|_| (b, age + 1));
        }
    }
}

/// Each player's balloon: its texture, fade and visibility (`surprise` places it over the neck as its pop-ups).
fn balloons(
    g: Res<Game>,
    art: Res<BalloonArt>,
    time: Res<Time<Fixed>>,
    mut q: Query<(&BalloonView, &mut Visibility)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let a = time.overstep_fraction();
    for (view, mut vis) in &mut q {
        let p = &g.players[view.0];
        let Some((b, age)) = p.balloon else {
            *vis = Visibility::Hidden;
            continue;
        };
        let Some(alpha) = serve::balloon_alpha(age) else {
            continue;
        };
        // fades blend from the last tick's alpha (none before the first)
        let before = age
            .checked_sub(1)
            .and_then(serve::balloon_alpha)
            .unwrap_or(0.0);
        let alpha = before + (alpha - before) * a;
        if let Some(mut m) = materials.get_mut(&view.1) {
            m.base_color_texture = Some(art.0[balloon_index(b)].clone());
            m.base_color = Color::srgba(1.0, 1.0, 1.0, alpha);
            m.depth_bias = markers::LAST;
        }
        *vis = Visibility::Visible;
    }
}

/// A swing starts: its whoosh, if the original plays one (`sound::swing_sound`), now or a few ticks on.
fn whoosh(g: &mut Game, i: usize, branch: u8, kind: i32) {
    if let Some(wait) = sound::swing_sound(branch, kind, g.rally.faults) {
        g.whooshes.push((wait, i, sound::SWING));
    }
}

/// The BGM's level as the game's director sets it each frame: full (55) until a game, set or change-ends jingle,
/// then down to silence over 60 frames, held there while the jingle plays and until the next point, then back up
/// over 60 frames.
#[derive(Default)]
struct Bgm {
    started: bool,
    volume: f32,
    fading: bool,
    jingle: u64,
}

impl Bgm {
    const FULL: f32 = 55.0;

    /// A re-run tick (`heard`) starts its jingle only if the first run didn't, and leaves the level alone.
    fn step(&mut self, g: &mut Game, sound: &Sound, music: &MusicBanks, played: &mut heard::Played, tick: u32) {
        if !self.started {
            self.started = true;
            if let Some((bank, mid)) = music.bgm.as_ref().filter(|(b, _)| !sound.music_of(b)) {
                sound.music(bank, mid, Self::FULL as u32);
            }
        }
        if let (Some(key), Some(b)) = (g.jingle.take(), &music.jingles) {
            if played.first(tick, ("jingle", key)) {
                sound.stop(self.jingle);
                self.jingle = sound.play_centre(
                    b,
                    sound::Play {
                        slot: 8,
                        program: 0,
                        key,
                        volume: 0x80,
                        speed: 1.0,
                    },
                );
                if key >= 3 {
                    match_stats::END_JINGLE.store(self.jingle, std::sync::atomic::Ordering::Relaxed);
                }
            }
            // ponytail: the match-end jingles (3, 4) leave the BGM as it is, as the game's match end does
            if key < 3 {
                // the change-ends tune fades the BGM without a hold of its own: after a game the game jingle's
                // hold lasts to the next serve; in a tiebreak the BGM comes back once the tune ends
                self.fading = true;
                g.music_hold |= key > 0;
            }
        }
        if !played.fresh {
            return;
        }
        if self.jingle != 0 && !sound.playing(self.jingle) {
            self.jingle = 0;
        }
        let step = Self::FULL / 60.0;
        self.volume = if !self.fading {
            Self::FULL
        } else if self.jingle == 0 && !g.music_hold {
            self.fading = self.volume + step < Self::FULL;
            (self.volume + step).clamp(0.0, Self::FULL)
        } else {
            (self.volume - step).max(0.0)
        };
        sound.music_volume(self.volume as u32);
    }
}

/// The flight sound hit `h` starts (`sound::Flight::start`), and whether it was a special serve for the AI: a strong
/// toss hit within a frame of the sweet one with a topspin by characters 11/12 or a slice by 10 (the bending ones).
fn flight_sound(g: &mut Game, who: usize, h: &sound::Hit, class: u8, vel: V3) {
    let special = hst_sim::shot::special(class, h.kind, h.strong_toss, h.grade, h.offset);
    let c = g.chars[who];
    g.flight_sound = sound::Flight::start(h, c, special, g.build.kmh(vel));
    g.special_serve = g.build.special_serve() && class == class::SERVE && h.strong_toss && h.offset.abs() < 2 && matches!((h.kind, c), (kind::TOPSPIN, 11 | 12) | (kind::SLICE, 10));
}

/// Plays the sounds due on the court's bank, each once however often its tick runs (`heard`).
/// The flight whistle follows the ball: started at the hit, re-placed and re-pitched each tick, stopped at the bounce.
#[allow(clippy::too_many_arguments)]
fn play_sounds(
    mut g: ResMut<Game>,
    sound: Option<Res<Sound>>,
    bank: Option<Res<CourtBank>>,
    voices: Option<Res<VoiceBanks>>,
    gallery: Option<Res<GalleryBank>>,
    music: Option<Res<MusicBanks>>,
    system: Option<Res<intro::SystemBank>>,
    mut bgm: Local<Bgm>,
    mut heard: ResMut<heard::Heard>,
    mut played: ResMut<heard::Played>,
    pace: Option<Res<replay_pace::Pace>>,
) {
    let g = &mut *g;
    let hushed = pace.is_some_and(|p| replay_pace::hush(g, &p));
    let (tick, played) = (heard.tick, &mut *played);
    if let (Some(sound), Some(music)) = (&sound, &music) {
        bgm.step(g, sound, music, played, tick);
    }
    for w in &mut g.whooshes {
        w.0 = w.0.saturating_sub(1);
        if w.0 == 0 {
            debug!("player {} sound {:?}", w.1, w.2);
            g.sounds.push((w.2, g.players[w.1].pos));
        }
    }
    g.whooshes.retain(|w| w.0 > 0);
    let due = std::mem::take(&mut g.sounds);
    let cheers = std::mem::take(&mut g.cheers);
    if let (Some(sound), Some(Some(b))) = (&sound, gallery.map(|b| b.0.clone())) {
        for (p, angle) in cheers {
            if played.first(tick, ("cheer", p, angle)) {
                sound.play_toward(&b, p, angle);
            }
        }
    }
    // the flight sound steps each tick after the one it started on; its last step ends the whistle
    let ball = g.flight.ball.pos;
    if heard.whistle.0 != g.whistle.1 {
        heard.whistle = (g.whistle.1, tick);
    }
    let mut step = None;
    if let (true, true, Some(f)) = (g.whistle.0, heard.whistle.1 != tick, &mut g.flight_sound) {
        let (angle, dist) = sound::place(ball);
        let volume = sound::falloff(f.play(ball[1]).volume, dist);
        let (p, q) = f.frame(ball[1], g.build.kmh(g.flight.ball.vel), volume);
        g.whistle.0 &= q != Some(0);
        step = Some((p, q, angle));
    }
    let (Some(sound), Some(Some(bank))) = (sound, bank.map(|b| b.0.clone())) else {
        return;
    };
    // slot 0 the court, 1.. the players' voices (the umpire's voice, slot 5, is played below);
    // slot 9 the system bank (the framed hit's clank)
    for (p, at) in due {
        let b = if p.slot == 0 {
            Some(&bank)
        } else if p.slot == 9 {
            system.as_ref().and_then(|s| s.0.as_ref())
        } else {
            voices
                .as_ref()
                .and_then(|v| v.0.get(p.slot as usize - 1)?.as_ref())
        };
        if let Some(b) = b
            && played.first(tick, ("sound", p, at))
        {
            sound.play_at(b, p, at);
        }
    }
    // the whistle sounding is the sim's, as of the last tick heard
    if played.fresh {
        let want = (g.whistle.0 && g.flight_sound.is_some() && !hushed).then_some(heard.whistle.1);
        let id = played.whistle.1;
        if played.whistle.0 != want {
            sound.stop(id);
            played.whistle = (want, 0);
            if let (Some(_), Some(f)) = (want, g.flight_sound) {
                played.whistle.1 = sound.play_at(&bank, f.play(ball[1]), ball);
            }
        } else if let Some((p, q, angle)) = step {
            sound.update(id, p, ball);
            if let Some(q) = q {
                sound.turn(id, q, angle);
            }
        }
    }
    // her voice (slot 5, non-positional): a new word stops the last
    if let (Some((program, key)), Some(b)) = (
        g.umpire.voice.take(),
        voices.as_ref().and_then(|v| v.0.get(4).cloned().flatten()),
    ) {
        let p = sound::Play {
            slot: 5,
            program,
            key: key as u8,
            volume: 0x80,
            speed: 1.0,
        };
        // a skipping replay's word is timed as if heard, so she steps as she did live (B1178)
        if played.first(tick, ("umpire", p)) && !hushed {
            sound.stop(played.umpire);
            played.umpire = sound.play_centre(&b, p);
        }
        g.umpire_voice = (hushed || played.umpire != 0) as u64;
        heard.voice_left = fifty_hz::voice_ticks(sound.centre_frames(&b, p), g.build) + hst_sim::umpire::VOICE_LAG;
        #[cfg(test)]
        if fifty_hz::EARLY_LINE.swap(false, std::sync::atomic::Ordering::Relaxed) {
            heard.voice_left -= 1;
        }
    }
    // timed in ticks, not by the audio thread, so the post-point timeline is the same on every machine (netplay)
    if g.umpire_voice != 0 {
        heard.voice_left = heard.voice_left.saturating_sub(1);
        // the ticks left: the match-over wait hears the stop a tick before her
        g.umpire_voice = heard.voice_left as u64;
    }
}

/// A human's face-button press while the point is over: it ends the phase once the new score has settled.
fn post_press(g: &mut Game, pressed: bool) {
    g.post_press |= pressed && g.phase == Phase::Post;
}

/// The serve values `serve_data` leaves at placeholders: the strong toss's mistiming error by the character's
/// skill level (the game program's table) and the serve angle (TParam Serv CON).
fn serve_character(iso: &mut Iso, n: usize, aim: hst_sim::shot::AimStats, d: &mut ServeData) {
    let (cnf, bin) = (
        iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"),
        iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"),
    );
    d.miss = Some(serve::miss_of(hst_data::exe::Game::new(&cnf, &bin).expect("supported disc").serve_miss(), n));
    d.max_angle = aim.con[2] as f32;
}


/// Tells the back-hair chain when the match's result phase is on: from the umpire's match call on (the players freeze
/// there until the match is over). Off outside a match.
// ponytail: the match-over phase itself isn't played (the next match starts once her match call is over)
fn hair_after_match(g: Option<Res<Game>>, after: Option<ResMut<hst_base::hair_chain::AfterMatch>>) {
    let Some(mut after) = after else { return };
    let on = g.is_some_and(|g| g.post.as_ref().is_some_and(|p| p.calling_match));
    if after.0 != on {
        after.0 = on;
    }
}
