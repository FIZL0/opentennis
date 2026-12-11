//! The instant replay's decision at each decided point (`hst_sim::instant::decide`), fed from the port's state.
//!
//! The run (`run`, the serve phase's entry, the serve message): each serve set-up keeps the whole match state
//! (`snapshot::save`; the original's copies of its match globals, rally block and RNG seed) and the tick's pads from
//! then on. At the next serve set-up with a replay pending it puts that state back and plays the logged pads again:
//! the point, its post-point phase and the serve set-up replay as they went, the scoreboard awards the point onto the
//! score as it was before it (so it isn't scored twice) and every generator draws what it drew, so the match goes on
//! exactly as without the replay, only later. Its pacing is `replay_pace`, its cameras `replay_camera`.
//!
//! When it starts (the match handler's skip/button check, after each tick): the decision's own replay as the
//! scoreboard's pause runs out (the post-point waits there for it); □ during the post-point asks for one of the last
//! point once the board has paused and the point allows it (and △ again while a replay's post-point runs; during its serve or rally △ starts it over, B992); either
//! puts the serve back at the end of that tick and plays the pads up to it, then hands the pads back. During a
//! replay ✕ fast-forwards to 20 ticks before the next shot, ○ to the replay's end. A rally that runs 1800 ticks
//! (1500 at 50 Hz) cancels its replay (the pad recorder's limit).

use super::{Game, Phase, snapshot, tick_input};
use bevy::prelude::*;
use hst_sim::instant::{self, Decision, Point};
use hst_sim::shot::kind;
use hst_sim::score::Event;
use crate::replay_choice::{self, Replays};
use std::collections::VecDeque;
use std::sync::Arc;

/// B983: the replay marker and the □/○ hints on screen.
pub(super) mod hints;
/// B989: `rand()` runs on through a replay.
mod carry;
/// B1028: the live match comes out of a replay as the replay found it.
mod resume;
/// B1052: the sound cut a few ticks into a replay.
mod cut;
#[cfg(test)]
mod cut_tests;
#[cfg(test)]
mod resume_tests;
/// B1035: when the game's own replay starts.
#[cfg(test)]
mod delay_tests;
/// B1036: the post-point's voice lines in a replay.
#[cfg(test)]
mod tail_tests;
/// B1034: the reaction voices around the game's own replay.
#[cfg(test)]
mod voice_tests;
/// B1051: the reactions around the game's own replay.
#[cfg(test)]
mod own_reactions_tests;
/// B1059: the finish banner around the game's own replay.
#[cfg(test)]
mod own_banner_tests;
/// B1064: the won jingle around the game's own replay.
#[cfg(test)]
mod jingle_tests;
/// B1143: no emote voice line from the skipped serve wait as a replay starts.
#[cfg(test)]
mod emote_voice_tests;

const CROSS: u16 = hst_sim::replay::Pad::CROSS;
const CIRCLE: u16 = hst_sim::replay::Pad::CIRCLE;
const TRIANGLE: u16 = hst_sim::replay::Pad::TRIANGLE;
const SQUARE: u16 = hst_sim::replay::Pad::SQUARE;
/// B1035: ticks from the board's pause end to the game's own replay. The original (PCSX2 slot 5, a replay forced at
/// each point) runs two more ticks of the post-point, then holds its last picture about five vsyncs before the replay's
/// first one: 37–38 vsyncs from the point's end where ours started at 30. The post-point plays on through the hold.
/// Not after the match-ending point (`buttons`).
const OWN_DELAY: i32 = 7;
/// A rally this long (match-handler ticks at 60 Hz; `Build::frames` at 50 Hz) cancels its replay.
const LONG_RALLY: i32 = 1800;

/// The decision's own state across a point.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Instant {
    /// Match-handler ticks since the serve was set up.
    pub ticks: i32,
    /// Per player: the last swing's timing offset (frames off perfect, signed), as the shot recorder keeps it.
    pub timing: [i32; 4],
    /// The ball mark of the point's last first bounce on the court: the landing spot and its tail, the spot pushed
    /// along the ball's ground speed × 0.8 (x, z). The line-call test reads these two.
    pub mark: [[f32; 2]; 2],
    /// The last point's decision (the recorder's flags carry into the next point's set-up).
    pub decision: Decision,
    /// The serve was set up this tick (`run` takes it).
    pub set_up: bool,
    /// A replay is playing: its point makes no decision.
    pub replaying: bool,
    /// Replays shown this match, and those a button asked for (P0b4d5).
    pub replays: i32,
    pub asked: i32,
    /// F107: replays of this point a button asked for (Replays per Point caps them).
    #[serde(default)]
    pub point_asked: i32,
    /// The rally ran too long for a replay.
    pub cancelled: bool,
    /// A replay starts at the end of this tick.
    pub pending: bool,
    /// `ticks` as the scoreboard's pause ran out, outside a replay; 0 before.
    pub shown: i32,
    /// `ticks` at each shot of the point (the shot recorder's records, for ✕'s skip).
    pub shot_ticks: Vec<i32>,
    /// B997: what started the pending or playing replay (where it starts showing).
    #[serde(default)]
    pub start: Start,
    /// B1051: F107's settings let the game's own replay start (as of the last tick's button check).
    #[serde(default)]
    pub auto: bool,
    /// B1058: □ took over the game's own replay as the board's pause ran out: the point stays its own replay's (the
    /// □ replay's reactions skip the team pick and voice on the instant replay's keys) till the next serve set-up.
    #[serde(default)]
    pub own_point: bool,
    /// B1064: the won jingle (`Game::jingle`'s key) the point's verdict cued with the game's own replay coming, held
    /// for the replay's end (`release_jingle`).
    #[serde(default)]
    pub held_jingle: Option<u8>,
}

/// B997: what starts a replay, which picks the tick it starts showing from (`replay_pace`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) enum Start {
    /// The game's own replay of a decided point: just before its highlighted shot.
    #[default]
    Highlight,
    /// □ asked for it: the serve, once the toss is up.
    Toss,
    /// △ asked for it again, or started it over: just before the serve.
    Serve,
}

/// The run's state outside `Game`: the match as the last serve set-up left it and the pads since. In the snapshot
/// (a rollback puts it back with the match).
#[derive(Resource, Default, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Recorder {
    #[serde(skip)]
    serve: Option<Arc<snapshot::Snapshot>>,
    pads: Vec<[hst_sim::replay::Pad; 4]>,
    /// Pads an outside replay source still had queued when ours took over (given back after ours).
    outside: Option<VecDeque<[hst_sim::replay::Pad; 4]>>,
    /// B989: the debris' `rand()` copy as the playing replay's pass began (`carry`).
    #[serde(default)]
    debris_from: Option<hst_sim::rng::Rand>,
    /// B1028: the live match as the playing replay began (`resume`).
    #[serde(skip)]
    live: Option<Arc<snapshot::Snapshot>>,
    /// B1051: the live post-point held its reactions back for the game's own replay as the replay began: the point's
    /// outcome it had (`resume`).
    #[serde(skip)]
    held: Option<String>,
    /// The match as the serve set-up that started the last replay left it (the test compares the replay's end).
    #[cfg(test)]
    back: Option<Game>,
    /// The match as the replay's last pad left it (the test compares it with `back`).
    #[cfg(test)]
    caught_up: Option<Game>,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Recorder>().add_systems(FixedUpdate, run.after(super::play_sounds));
    app.add_systems(FixedUpdate, hold_jingle.after(super::simulate).before(super::play_sounds));
}

/// End of each match tick: log the pads; the buttons; at a serve set-up keep the state, or with a replay pending put
/// the point's serve back and queue its pads.
pub(super) fn run(w: &mut World) {
    if !w.contains_resource::<Game>() {
        return;
    }
    w.init_resource::<Recorder>();
    // B982: read before the pads go back: on the replay's last tick the match read its last logged pad, which holds
    // the □ that asked for the replay; taken as a press, the replay would ask for itself again, forever
    let pressed = presses(w);
    if w.resource::<Recorder>().outside.is_some() && w.get_resource::<tick_input::Replay>().is_none_or(|r| r.0.is_empty()) {
        end_queue(w);
    }
    let ask = asks_left(w);
    // B992: online the presses during a replay are this machine's alone, so △ doesn't start it over there
    let pressed = if w.contains_resource::<super::netplay::Netplay>() && w.resource::<Game>().instant.replaying { pressed & !TRIANGLE } else { pressed };
    every_point(&mut w.resource_mut::<Game>());
    let skip = buttons(&mut w.resource_mut::<Game>(), pressed, ask);
    hold_banner(&mut w.resource_mut::<Game>());
    if skip > 0
        && let Some(mut t) = w.get_resource_mut::<Time<Fixed>>()
    {
        // the skipped ticks run ahead of the picture, as many a frame as the catch-up budget allows (B1101,
        // `replay_pace::CatchUp`)
        let step = t.timestep();
        t.accumulate_overstep(step * skip as u32);
    }
    let g = w.resource::<Game>();
    let (set_up, pending) = (g.instant.set_up, g.instant.pending);
    let now = w.get_resource::<tick_input::TickPads>().map_or([tick_input::IDLE; 4], |t| t.now());
    w.resource_mut::<Game>().instant.set_up = false;
    let first = w.resource::<Recorder>().serve.is_none();
    if !set_up && !first {
        w.resource_mut::<Recorder>().pads.push(now);
    }
    if pending && !first {
        start(w);
        cut::schedule(w);
    } else if set_up || first {
        // the match's first tick has no set-up through `next_point`: its serve is kept from there
        w.resource_mut::<Game>().instant.replaying = false;
        end_queue(w);
        // emptied first, so the serve's state doesn't hold the serve before it; a live match no replay put back
        // (B1028) is an older point's and never comes back
        let mut r = w.resource_mut::<Recorder>();
        (r.serve, r.pads, r.live, r.held) = (None, vec![], None, None);
        let s = snapshot::save(w);
        w.resource_mut::<Recorder>().serve = Some(Arc::new(s));
    }
    cut::run(w);
}

/// This tick's presses (✕ ○ △ □ bits) from the people at the pads: during a replay from the devices' latches (the
/// match reads the replay's pads), else from the tick's pads.
fn presses(w: &mut World) -> u16 {
    if w.resource::<Recorder>().outside.is_none() {
        return w.get_resource::<tick_input::TickPads>().map_or(0, |t| t.pressed());
    }
    let Some(mut pads) = w.get_resource_mut::<super::Pads>() else { return 0 };
    let mut b = 0;
    for s in &mut pads.slots {
        b |= match s.shot.take() {
            Some(kind::TOPSPIN) => CROSS,
            Some(kind::SLICE) => CIRCLE,
            Some(kind::LOB) => TRIANGLE,
            _ => 0,
        };
        b |= if std::mem::take(&mut s.serve) { SQUARE } else { 0 };
    }
    b
}

/// F107: the match's replay rules: a test's own (the resource), else its flags' (`replay_choice::current`).
fn rules(w: &World) -> replay_choice::Choice {
    w.get_resource::<replay_choice::Choice>().copied().unwrap_or_else(replay_choice::current)
}

/// F107: how many times □ may replay one point in this match: Replays per Point (`None`: unlimited), once online
/// whatever the setting (every machine plays the same pads, so each asks the same).
fn per_point(rules: replay_choice::Choice, online: bool) -> Option<i32> {
    if online { Some(1) } else { (rules.per_point > 0).then_some(rules.per_point as i32) }
}

/// F107: what the buttons may start this tick: (the game's own replay, a replay □/△ asks for), by the match's
/// rules (`rules`), online or not and the point's asked replays so far.
fn asks(r: replay_choice::Choice, online: bool, point_asked: i32) -> (bool, bool) {
    let cap = per_point(r, online);
    (r.replays == Replays::On, r.replays != Replays::Off && cap.is_none_or(|c| point_asked < c))
}

fn asks_left(w: &World) -> (bool, bool) {
    asks(rules(w), w.contains_resource::<super::netplay::Netplay>(), w.get_resource::<Game>().map_or(0, |g| g.instant.point_asked))
}

/// F107: □ would ask for a replay now (the post-point, once the board has paused, the point allowing one and Replays
/// per Point not used up), with the test's `rules` if any: the match's key hints show it.
pub(super) fn askable(g: &Game, rules: Option<&replay_choice::Choice>, online: bool) -> bool {
    let r = rules.copied().unwrap_or_else(replay_choice::current);
    g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown != 0 && !g.instant.pending && asks(r, online, g.instant.point_asked).1
}

/// B1034: the game's own replay of this point: `Some(false)` decided and coming (the rules let it start), `Some(true)`
/// playing (B1058: or a □ replay that took over from it), `None` neither (no replay, or one □/△ asked for). The
/// original's flag for it changes the reaction voices.
pub(super) fn own_replay(g: &Game, rules: Option<&replay_choice::Choice>, online: bool) -> Option<bool> {
    let i = &g.instant;
    let r = rules.copied().unwrap_or_else(replay_choice::current);
    if i.replaying {
        // B1058: a □ replay that took over the game's own keeps its keys
        (i.start == Start::Highlight || i.own_point).then_some(true)
    } else {
        (i.decision.replay && asks(r, online, i.point_asked).0).then_some(false)
    }
}

/// B1051: the game's own replay of this point is coming: decided, F107's settings let it start, and not playing yet.
/// The original's live post-point waits for it doing nothing of its own: no reactions (`react_first`, `simulate`),
/// no finish banner (`hold_banner`).
pub(super) fn own_coming(g: &Game) -> bool {
    let i = &g.instant;
    !i.replaying && i.decision.replay && i.auto
}

/// B1051: the point is the game's own replay's: it is coming, or playing. Its reactions (in the replay) skip the
/// doubles team pick.
pub(super) fn own_point(g: &Game) -> bool {
    own_coming(g) || g.instant.replaying && (g.instant.start == Start::Highlight || g.instant.own_point)
}

/// B1051: with the game's own replay coming, a point won outright gets its finish banner in the replay only, not
/// in the live post-point (raised there on the point's tick, so it never shows).
fn hold_banner(g: &mut Game) {
    if own_coming(g) {
        g.finish.hold_banner();
    }
}

/// B1064: after the sim, before the BGM's director takes the cue (`play_sounds`): the game/set/match-won jingle a
/// verdict cued with the game's own replay coming waits for the replay's end, and with it the BGM's fade; the same
/// point's verdict in the replay cues none. The change-ends tune and a point with no own replay keep their timing (a
/// □ replay, asked once the live jingle had played, hears it again in the replay as before). Presentation only: the
/// sim never reads the cue.
fn hold_jingle(mut g: ResMut<Game>) {
    let g = &mut *g;
    // a replay that won't come after all (its settings changed before it started) gives its jingle back while the
    // post-point lasts
    if g.instant.held_jingle.is_some() && g.phase == Phase::Post && !g.instant.replaying && !g.instant.pending && !own_coming(g) {
        release_jingle(g);
    }
    if g.jingle.is_none_or(|k| k == 0) {
        return;
    }
    if g.instant.replaying {
        if g.instant.held_jingle.is_some() {
            g.jingle = None;
        }
    } else if own_coming(g) {
        g.instant.held_jingle = g.jingle.take();
    }
}

/// B1064: the replay's pads are spent: the jingle held for it is cued now (the director plays it on the next tick).
fn release_jingle(g: &mut Game) {
    if let Some(k) = g.instant.held_jingle.take() {
        g.jingle = Some(k);
    }
}

/// B992: △ would start the playing replay over now ("Change Camera"): its serve or rally, offline. The original
/// has no cap on it, so Replays per Point doesn't hold it back (it is the same replay, watched again).
pub(super) fn restartable(g: &Game, online: bool) -> bool {
    let i = &g.instant;
    !online && i.replaying && matches!(g.phase, Phase::Serve | Phase::Rally) && i.decision.allowed && i.shown != 0
}

/// B1014: `HST_REPLAY_EVERY=1`, a capture aid: the game's own replay after every point that allows one (as the
/// original is driven in PCSX2 to see each replay camera). Off, nothing changes.
fn every_point(g: &mut Game) {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("HST_REPLAY_EVERY").is_some());
    let i = &mut g.instant;
    if *ON && !i.replaying && g.phase == Phase::Post && i.decision.allowed && i.shown == 0 {
        i.decision.replay = true;
    }
}

/// The match handler's skip/button check after the tick: the rally's cancel, the point's shot ticks, the board's
/// pause end (the decision's replay starts there), □/△ asking for a replay in the post-point, ✕/○ skipping
/// through one. `(auto, ask)`: F107's settings let the game's own replay start, and □/△ ask for one. Returns the
/// ticks to fast-forward.
fn buttons(g: &mut Game, pressed: u16, (auto, ask): (bool, bool)) -> i32 {
    let (phase, post) = (g.phase.clone(), g.post.as_ref().map(|p| p.pausing_out()));
    let long = g.build.frames(LONG_RALLY);
    // B1035: the match-ending point's post-point ends with the umpire's match call (the port has no match-over
    // phase), which can come before the delay is up: its replay starts as the pause runs out
    let delay = if g.score.match_over { 0 } else { OWN_DELAY };
    let i = &mut g.instant;
    i.auto = auto;
    if phase == Phase::Rally && !i.cancelled && i.ticks >= long {
        (i.cancelled, i.decision.allowed, i.decision.recorded) = (true, false, false);
    }
    if !i.replaying && g.shots as usize > i.shot_ticks.len() {
        i.shot_ticks.push(i.ticks);
    }
    if phase == Phase::Post && post == Some(true) && !i.replaying {
        i.shown = i.ticks;
    }
    // B1035: the game's own replay starts `OWN_DELAY` ticks after the board's pause ran out, as the original's does
    if phase == Phase::Post && !i.replaying && !i.pending && i.shown != 0 && i.ticks >= i.shown + delay && i.decision.replay && auto {
        (i.pending, i.start) = (true, Start::Highlight);
    }
    let can = i.decision.allowed && i.shown != 0;
    // B1058: with the game's own replay coming, □ is taken only on the tick the board's pause runs out
    let coming = !i.replaying && i.decision.replay && auto;
    let pressed = if coming && post != Some(true) { pressed & !SQUARE } else { pressed };
    match phase {
        Phase::Post if can && ask && (pressed & SQUARE != 0 || i.replaying && pressed & TRIANGLE != 0) => {
            i.own_point |= coming;
            (i.pending, i.decision.replay) = (true, false);
            i.start = if pressed & SQUARE != 0 { Start::Toss } else { Start::Serve };
        }
        // B992: △ during a replay's serve or rally asks for it again (counted as asked, not against Replays per
        // Point): it starts over from the serve as the match's next replay, on that replay's cameras
        Phase::Serve | Phase::Rally if can && i.replaying && pressed & TRIANGLE != 0 => {
            (i.pending, i.decision.replay, i.start) = (true, false, Start::Serve);
        }
        Phase::Serve | Phase::Rally if can && i.replaying => {
            let skip = if pressed & CROSS != 0 {
                // ponytail: the shot recorder's clamps (after the last shot, its end) as the replay's end
                i.shot_ticks.iter().map(|t| t - 20).find(|&t| t > i.ticks).unwrap_or(i.shown - 20) - i.ticks
            } else if pressed & CIRCLE != 0 {
                i.shown - i.ticks + 3
            } else {
                0
            };
            return skip.max(0);
        }
        _ => {}
    }
    0
}

/// The serve phase's entry with a replay pending: back to the point's serve, counted, its pads queued.
fn start(w: &mut World) {
    resume::keep(w);
    let live = carry::live(w);
    let g = w.resource::<Game>();
    let pre = g.instant.clone();
    // B992: △ started the playing replay over (its serve or rally): not one more of the point's asks
    let restart = pre.replaying && matches!(g.phase, Phase::Serve | Phase::Rally);
    #[cfg(test)]
    let back = g.clone();
    let mut r = w.resource_mut::<Recorder>();
    // B992: asked while its own pads still play
    let again = r.outside.is_some();
    #[cfg(test)]
    if !restart {
        r.back = Some(back);
    }
    let s = r.serve.take().expect("kept at the serve");
    let mut queue: VecDeque<_> = std::mem::take(&mut r.pads).into();
    // the serve's state has this recorder, the replay cameras and the pacing's shots as they were then: these stay
    // (the pacing files the point being replayed first, else the serve's copy paces it with the point before)
    let keep = (r.clone(), w.get_resource::<super::replay_camera::ReplayCamera>().cloned(), w.get_resource::<super::replay_pace::Pace>().cloned());
    // B996: the cut-away director too (its lists' counters and side run on: the replay's own cut-away is the next)
    let director = w.get_resource::<super::cutaway::Director>().cloned();
    let carts = super::carts::keep(w);
    let heard = heard_tick(w);
    snapshot::restore(w, &s);
    super::carts::put_back(w, carts);
    run_on_heard(w, heard);
    w.insert_resource(keep.0);
    carry::run_on(w, live);
    if let Some(c) = keep.1 {
        w.insert_resource(c);
    }
    if let Some(mut p) = keep.2 {
        p.file();
        w.insert_resource(p);
    }
    if let Some(d) = director {
        w.insert_resource(d);
    }
    w.resource_mut::<Recorder>().serve = Some(s);
    // the serve's entry with a replay pending keeps the point's flags and counts; the tick count and the mark restart
    let i = &mut w.resource_mut::<Game>().instant;
    *i = Instant {
        ticks: i.ticks,
        timing: i.timing,
        mark: i.mark,
        replaying: true,
        pending: false,
        replays: pre.replays + 1,
        asked: pre.asked + i32::from(!pre.decision.replay),
        point_asked: pre.point_asked + i32::from(!pre.decision.replay && !restart),
        decision: Decision { replay: false, ..pre.decision },
        ..pre
    };
    let replays = i.replays;
    // an outside source (a recording, later the network) goes on after the replay
    let outside = w.remove_resource::<tick_input::Replay>().map(|o| o.0);
    if again {
        // B992: the pads it logged so far, then those it hasn't played yet; the outside source it holds stays
        queue.extend(outside.unwrap_or_default());
    } else {
        w.resource_mut::<Recorder>().outside = Some(outside.unwrap_or_default());
    }
    bevy::log::info!("instant replay {replays}: {} ticks", queue.len());
    w.insert_resource(tick_input::Replay(queue));
}

/// B994: the sounds' tick count as the match has it before the replay's rewind.
fn heard_tick(w: &World) -> Option<u32> {
    w.get_resource::<super::heard::Heard>().map(|h| h.tick)
}

/// B994: after the serve's state is back, the sounds' tick count runs on from before the rewind instead of going
/// back with it. Wound back, the replayed ticks looked like a rollback's re-run of ticks already heard: every sound
/// the point made in its last couple of seconds (the umpire's calls, the point's jingle, the cheers) stayed silent,
/// and with the score called before □ the replay's score call too; the whistle and the music's level, set only on
/// ticks heard for the first time, froze through the whole replay. The umpire's word timer stays the serve's (her
/// voice paces the post-point).
fn run_on_heard(w: &mut World, tick: Option<u32>) {
    if let (Some(t), Some(mut h)) = (tick, w.get_resource_mut::<super::heard::Heard>()) {
        h.tick = t;
    }
}

/// A replay is playing its own pads (an outside source's wait).
pub(super) fn playing(w: &World) -> bool {
    w.get_resource::<Recorder>().is_some_and(|r| r.outside.is_some())
}

/// The replay's own pads are spent: an outside source's queue comes back, else the devices.
fn end_queue(w: &mut World) {
    let Some(outside) = w.resource_mut::<Recorder>().outside.take() else { return };
    carry::settle(w);
    #[cfg(test)]
    {
        let g = w.resource::<Game>().clone();
        w.resource_mut::<Recorder>().caught_up = Some(g);
    }
    resume::put_back(w);
    release_jingle(&mut w.resource_mut::<Game>());
    w.remove_resource::<tick_input::Replay>();
    if !outside.is_empty() {
        w.insert_resource(tick_input::Replay(outside));
    }
}

/// The serve's set-up (the serve message without a replay pending): the match's replay state is cleared (allowed,
/// cancelled, the tick count), so are `recorded` and the ball mark.
pub(super) fn new_point(g: &mut Game) {
    let i = &mut g.instant;
    (i.ticks, i.mark) = (0, [[0.0; 2]; 2]);
    i.decision.allowed = false;
    i.decision.recorded = false;
    i.decision.replay = false;
    (i.cancelled, i.pending, i.shown, i.point_asked, i.own_point) = (false, false, 0, 0, false);
    // B1064: a held jingle whose replay never came doesn't outlive its point (cued now, its BGM hold would last
    // through the next one)
    i.held_jingle = None;
    i.shot_ticks.clear();
    i.set_up = true;
}

/// A first bounce on the court during the rally leaves the ball mark the decision reads.
pub(super) fn bounce(g: &mut Game, at: [f32; 3], vel: [f32; 3]) {
    // ponytail: the game's unit(v_xz)·|v_xz|·0.8 in host floats, not ps2 ops (presentation only)
    g.instant.mark = [[at[0], at[2]], [at[0] + vel[0] * 0.8, at[2] + vel[2] * 0.8]];
}

/// The point message, after the scoreboard awarded the point to `team` with `event`, on the judge's `call`.
pub(super) fn point(g: &mut Game, team: usize, event: Option<Event>, call: u8) {
    let hitter = usize::try_from(g.last_hitter).ok();
    let p = Point {
        players: g.rules.players,
        awarded: event.is_some(),
        replaying: g.instant.replaying,
        allowed: g.instant.decision.allowed,
        cancelled: g.instant.cancelled,
        recorded: g.instant.decision.recorded,
        // ponytail: no shot recorder yet (P0b4d2); it holds every shot of the rally
        record_shots: g.shots,
        winner: hitter.filter(|&h| h & 1 == team),
        hitter,
        receiver: g.score.receiver as usize,
        rally: g.rally.call as u8,
        shots: g.shots,
        faults: g.rally.faults,
        ball_vel: g.hit_flight.ball.vel,
        ball_kind: g.shot.class,
        ball_sub: g.shot.kind,
        ball_state: g.flight.call as u8,
        ball_bounces: g.flight.contacts,
        out_side: g.body_hit.is_some(),
        bounces: g.instant.mark,
        verdict: call,
        demo: false,
        match_won: g.score.match_over,
        // ponytail: the original's option byte (1 in every save state); the app has no option for it yet
        option: instant::option::ON,
        controller: if hitter.is_some_and(|h| g.humans.get(h).copied().unwrap_or(false)) { 0 } else { instant::FIRST_CPU },
        timing: hitter.map_or(0, |h| g.instant.timing[h]),
        event: match event {
            Some(Event::Game) => 1,
            Some(Event::Set) => 2,
            _ => 0,
        },
        ticks: g.instant.ticks,
    };
    let d = instant::decide_in(&p, g.build);
    if d.replay {
        bevy::log::info!("instant replay: {} shots, class {} kind {}, event {}, {:.0} km/h", p.shots, p.ball_kind, p.ball_sub, p.event, instant::speed_kmh_in(p.ball_vel, g.build));
    }
    g.instant.decision = d;
}

// a resync (`snapshot::encode`) keeps this machine's serve snapshot (the replay's start)
/// The state the last serve set-up kept (B154b's resync sends it along).
pub(super) fn serve(w: &World) -> Option<Arc<snapshot::Snapshot>> {
    w.get_resource::<Recorder>().and_then(|r| r.serve.clone())
}

pub(super) fn set_serve(w: &mut World, s: Option<Arc<snapshot::Snapshot>>) {
    if let Some(mut r) = w.get_resource_mut::<Recorder>() {
        r.serve = s;
    }
}

impl snapshot::Wire for Recorder {
    fn local(&mut self, l: &Self) {
        self.serve = l.serve.clone();
        self.live = l.live.clone();
        self.held = l.held.clone();
    }
}

/// A bot-only singles match through the app, headless: the original replays a bot match's point only when it wins
/// the match (and the recorder holds its shots). Needs the ISO at the repository root (skipped without).
#[cfg(test)]
pub(super) mod tests {
    use super::super::*;
    use super::{Decision, Recorder};
    use crate::{Args, GameSpace};

    pub(in crate::play) const ISO: &str = hst_data::fixture::ISO_PATH;

    pub(in crate::play) fn app(human: bool) -> App {
        app_rules(human, true, 1, 1)
    }

    /// A bot match of `sets` sets to win and `games` games a set, singles or doubles.
    fn app_rules(human: bool, singles: bool, sets: i32, games: i32) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles, chars: vec![6, 1, 2, 5], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets, games, pads: None });
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.init_resource::<Recorder>();
        app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, super::run).chain());
        app.update();
        // ponytail: the bot plays 1P; flagging it human only opens the decision's human branches
        app.world_mut().resource_mut::<Game>().humans[0] = human;
        app
    }

    /// Every decided point's (shots, match won, decision) of a bot match, 1P flagged human when `human`.
    fn points(human: bool) -> Vec<(i32, bool, Decision)> {
        let mut app = app(human);
        let (mut out, mut was_post) = (vec![], false);
        for _ in 0..60 * 60 * 30 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            let post = g.phase == Phase::Post;
            if post && !was_post && g.post.as_ref().is_some_and(|p| p.event.is_some()) {
                out.push((g.shots, g.score.match_over, g.instant.decision));
                if g.score.match_over {
                    break;
                }
            }
            was_post = post;
        }
        out
    }

    /// B188: bot matches at every sets × games the menu offers play to the match's end (`HST_LENGTHS=2x1,3x1` picks
    /// others). ~10 min, so run by hand: `tools/check.sh -p hst every_match_length -- --ignored`; hst-sim's
    /// `every_match_length_ends` checks the score rules over the same lengths every run.
    #[test]
    #[ignore]
    fn every_match_length_plays_out() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let lengths: Vec<(i32, i32)> = std::env::var("HST_LENGTHS").ok().map_or_else(
            || [1, 2, 3].into_iter().flat_map(|s| [2, 4, 6].map(|g| (s, g))).collect(),
            |v| v.split(',').filter_map(|x| x.split_once('x')).map(|(s, g)| (s.parse().unwrap(), g.parse().unwrap())).collect(),
        );
        for singles in [true, false] {
            for &(sets, games) in &lengths {
                let mut app = app_rules(false, singles, sets, games);
                let mut done = false;
                for _ in 0..60 * 60 * 120 {
                    app.world_mut().run_schedule(FixedUpdate);
                    if app.world().resource::<Game>().score.match_over {
                        done = true;
                        break;
                    }
                }
                let s = &app.world().resource::<Game>().score;
                eprintln!("singles {singles} sets {sets} games {games}: {:?} sets, games by set {:?}", s.sets, s.set_games);
                assert!(done, "sets {sets} games {games} didn't finish");
            }
        }
    }

    #[test]
    fn a_bot_match_replays_its_match_point_only() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        for human in [false, true] {
            let pts = points(human);
            for (i, (shots, won, d)) in pts.iter().enumerate() {
                eprintln!("human {human} point {i}: {shots} shots, match won {won}, {d:?}");
            }
            let (_, won, last) = *pts.last().expect("no point decided");
            assert!(won && last.replay, "the match-ending point didn't replay");
            if !human {
                assert_eq!(pts.iter().filter(|p| p.2.replay).count(), 1, "a bot point other than match point replayed");
            }
        }
    }

    /// Runs the app until the first replay's pads run out: (the match before the replay, the match after it).
    fn caught_up(app: &mut App) -> (Game, Game) {
        for _ in 0..60 * 60 * 30 {
            app.world_mut().run_schedule(FixedUpdate);
            let r = app.world().resource::<Recorder>();
            if let (Some(back), Some(now)) = (&r.back, &r.caught_up) {
                return (back.clone(), now.clone());
            }
        }
        panic!("no replay ran");
    }

    /// The same match, apart from the replay's own counts and flags, and `rand()` (with the lens flare it draws), which
    /// runs on through the replay (B989; `carry`'s test checks how far), and the finish banner the live post-point
    /// held back for the game's own replay (B1051).
    pub(in crate::play) fn same(mut back: Game, now: &Game) {
        if super::own_coming(&back) {
            back.finish = now.finish.clone();
        }
        back.instant = now.instant.clone();
        (back.rng.rand, back.rng.flare.bright) = (now.rng.rand, now.rng.flare.bright);
        assert_eq!(format!("{back:?}"), format!("{now:?}"), "the replay left the match elsewhere");
    }

    /// The match-ending point replays as the scoreboard's pause runs out: back at its serve, played again from its
    /// pads, it reaches the tick it left with the whole match state as it was (score awarded once, every generator
    /// where it was), counted once and not as asked.
    #[test]
    fn the_replay_ends_where_the_point_left_the_match() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = app(false);
        let (back, now) = caught_up(&mut app);
        assert!(back.score.match_over && back.post.as_ref().is_some_and(|p| p.pausing_out()), "not at the match point's pause end");
        assert!(now.instant.replaying && now.instant.replays == 1 && now.instant.asked == 0);
        same(back, &now);
    }

    /// B982: every replay of a match whose 1P counts as human (so games won, aces and fast rallies replay too, not
    /// only match point), singles and doubles, through the match's sim systems (the sounds the point-over waits on,
    /// body hits, the court's figures): each one ends with the score, and the whole match, as its point left them.
    #[test]
    fn a_won_game_stays_won_through_its_replay() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        for singles in [true, false] {
            let mut app = app_rules(true, singles, 1, 4);
            let mut iso = hst_data::fixture::iso().unwrap();
            app.insert_resource(crate::audio::Sound::test(&mut iso));
            app.add_plugins(heard::plugin);
            app.add_systems(FixedUpdate, (flare_tick.after(remember).before(control), react_first.before(control), reaction_roots.after(control).before(simulate)));
            app.add_systems(FixedUpdate, (play_sounds.after(held_ball).before(super::run), bodyhit::pose.after(character::tick).before(played_out)));
            app.add_systems(FixedUpdate, doubles_ai::scratch::after_pose.after(bodyhit::pose).before(super::run));
            app.init_resource::<ReactionRoots>().init_resource::<bodyhit::Posed>().init_resource::<bodyhit::Bones>();
            npcs::sim_plugin(&mut app);
            bodyhit::sim_plugin(&mut app);
            let (mut games, mut replays, mut asked, mut presses, mut played, mut match_point, mut held) = (0, 0, None, 0, 0, false, 0);
            for _ in 0..60 * 60 * 120 {
                app.world_mut().run_schedule(FixedUpdate);
                // □ once the board has paused after a won game asks for its replay (if its point allows one: a rally
                // past the recorder's limit doesn't)
                let g = app.world().resource::<Game>();
                let game_won = g.post.as_ref().is_some_and(|p| matches!(p.event, Some(hst_sim::score::Event::Game | hst_sim::score::Event::Set)));
                if game_won && g.instant.shown != 0 && g.instant.decision.allowed && !g.instant.replaying && !g.score.match_over && asked != Some(g.score.games) {
                    asked = Some(g.score.games);
                    presses += 1;
                    app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
                }
                // outside a replay (which plays from the point's serve, before its game was won) a won game stays won
                let g = app.world().resource::<Game>();
                if !g.instant.replaying {
                    assert!(g.score.games_played >= played, "a won game went back after its replay");
                    played = g.score.games_played;
                }
                let mut r = app.world_mut().resource_mut::<Recorder>();
                if let (Some(_), Some(_)) = (&r.back, &r.caught_up) {
                    let (back, now) = (r.back.take().unwrap(), r.caught_up.take().unwrap());
                    let won = back.post.as_ref().is_some_and(|p| matches!(p.event, Some(hst_sim::score::Event::Game | hst_sim::score::Event::Set)));
                    assert_eq!((back.score.points, back.score.games, back.score.sets), (now.score.points, now.score.games, now.score.sets), "the replay changed the score");
                    games += i32::from(won && !back.score.match_over);
                    replays += 1;
                    let last = back.score.match_over;
                    match_point |= last && now.instant.asked == presses;
                    // each □ asks for one replay: the replay's own pads (the press among them) ask for none
                    assert_eq!(now.instant.asked, presses, "a replay asked for itself again");
                    // B1051: a live post-point that held its reactions back for the replay is left for the replay's,
                    // which reacts in its place
                    if super::resume::held(&back) {
                        held += 1;
                        continue;
                    }
                    same(back, &now);
                    if last {
                        break;
                    }
                }
            }
            eprintln!("singles {singles}: {replays} replays, {held} after the live post-point held its reactions back");
            assert!(games > 0, "no game-winning point replayed (singles {singles}, {replays} replays)");
            assert!(app.world().resource::<Game>().score.match_over, "the match didn't reach its end (singles {singles})");
            assert!(match_point, "the match point didn't replay by itself (singles {singles})");
        }
    }

    /// F107: a bot match under `rules`, □ pressed every few ticks of each post-point when `mash`, for `ticks` or till
    /// the match is over with no replay to come (without `mash`, or with replays Off): the most replays □ got of one
    /// point, the points that got that many, and the replays shown in all.
    fn under(rules: crate::replay_choice::Choice, mash: bool, ticks: usize) -> (i32, i32, i32) {
        let mut app = app(false);
        app.insert_resource(rules);
        let (mut most, mut capped, mut this) = (0, 0, 0);
        for t in 0..ticks {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            let i = &g.instant;
            if i.point_asked < this {
                // the next point's serve set-up: the last one's asked replays are in
                capped += i32::from(this == most);
            }
            (this, most) = (i.point_asked, most.max(i.point_asked));
            let idle = i.shown != 0 && !i.pending && !i.replaying;
            if g.score.match_over && idle && (!mash || rules.replays == crate::replay_choice::Replays::Off) {
                break;
            }
            if mash && g.phase == Phase::Post && i.shown != 0 && t % 5 == 0 {
                app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
            }
        }
        (most, capped, app.world().resource::<Game>().instant.replays)
    }

    /// F107: Replays per Point: □ replays a point as many times as it allows and no more (the match then goes on);
    /// Unlimited keeps replaying the first point.
    #[test]
    fn square_replays_a_point_at_most_per_point_times() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        use crate::replay_choice::Choice;
        for n in [1, 2] {
            let (most, capped, _) = under(Choice { per_point: n, ..Default::default() }, true, 60 * 60 * 6);
            assert_eq!(most, n as i32, "Replays per Point {n}");
            assert!(capped >= 2, "Replays per Point {n}: only {capped} points replayed {n} times (the match didn't go on)");
        }
        let (most, capped, _) = under(Choice { per_point: 0, ..Default::default() }, true, 60 * 60 * 2);
        assert!(most >= 4 && capped == 0, "Unlimited: {most} replays of the first point, {capped} points moved on");
        assert!(super::per_point(Choice { per_point: 3, ..Default::default() }, true) == Some(1), "online: once a point");
    }

    /// F107: Instant Replays Off shows none, not even the match point's own nor □'s; Asked Only skips the match
    /// point's own but □'s play.
    #[test]
    fn replays_off_and_asked_only() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        use crate::replay_choice::{Choice, Replays};
        let off = Choice { replays: Replays::Off, ..Default::default() };
        let asked = Choice { replays: Replays::Asked, ..Default::default() };
        assert_eq!(under(off, true, 60 * 60 * 30), (0, 0, 0), "Off showed a replay");
        let (_, _, shown) = under(asked, false, 60 * 60 * 30);
        assert_eq!(shown, 0, "Asked Only showed the game's own replay");
        let (most, _, shown) = under(asked, true, 60 * 60 * 3);
        assert!(most == 1 && shown > 0, "Asked Only: □ got no replay");
    }

    /// □ after the first point's pause asks for its replay; it plays and the match carries on from the same tick.
    #[test]
    fn square_asks_for_the_last_point() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = app(false);
        for _ in 0..60 * 60 * 5 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if g.instant.shown != 0 {
                assert!(g.instant.decision.allowed, "the first point didn't allow a replay");
                // a press the devices latched (read by `local` the next tick)
                app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
                break;
            }
        }
        let (back, now) = caught_up(&mut app);
        assert!(!back.score.match_over && back.phase == Phase::Post);
        assert!(now.instant.replays == 1 && now.instant.asked == 1);
        same(back, &now);
    }

    /// B992: △ during the asked replay's rally starts it over from the serve (counted as asked, the next replay); it
    /// still ends with the match where the point left it.
    #[test]
    fn triangle_starts_the_replay_over_and_ends_in_the_same_place() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = app(false);
        let (mut asked, mut again) = (false, false);
        for _ in 0..60 * 60 * 5 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if !asked && g.instant.shown != 0 {
                app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
                asked = true;
            } else if g.instant.replaying && g.phase == Phase::Rally && g.shots >= 1 {
                app.world_mut().resource_mut::<Pads>().slots[0].shot = Some(kind::LOB);
                again = true;
                break;
            }
        }
        assert!(again, "the asked replay didn't reach its rally");
        let left = |app: &App| app.world().resource::<tick_input::Replay>().0.len() + app.world().resource::<Recorder>().pads.len();
        let before = left(&app);
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!((app.world().resource::<Game>().instant.replays, left(&app)), (2, before), "the restart lost pads");
        let (back, now) = caught_up(&mut app);
        assert!(!back.score.match_over && back.phase == Phase::Post);
        assert_eq!((now.instant.replays, now.instant.asked, now.instant.point_asked), (2, 2, 1), "not counted as asked again, once for the point");
        same(back, &now);
    }

    /// B994: the score's points, games and sets, and each set's games.
    type Tally = ([i32; 2], [i32; 2], [i32; 2], [[i32; 5]; 2]);

    fn tally(s: &hst_sim::score::Score) -> Tally {
        (s.points, s.games, s.sets, s.set_games)
    }

    /// B994: every change of the tally after a match tick: (ticks into the point, replaying, the tally then).
    #[derive(Resource, Default)]
    struct Changes(Vec<(i32, bool, Tally)>, Option<Tally>);

    fn watch(g: Res<Game>, mut c: ResMut<Changes>) {
        let now = tally(&g.score);
        if c.1.as_ref().is_some_and(|l| *l != now) {
            c.0.push((g.instant.ticks, g.instant.replaying, now));
        }
        c.1 = Some(now);
    }

    /// B994: a bot match's first point to the next point's serve set-up. With `ask`, □ asks for its replay once the
    /// board has paused; with `skip`, ○ during the replay's rally skips to its end, through the app's frame loop and
    /// the replay's pacing (its unseen run-up and the skip run many ticks a frame). The score there and the tally's
    /// changes on the way, and the tally it started from.
    fn first_point(ask: bool, skip: bool) -> (hst_sim::score::Score, Vec<(i32, bool, Tally)>, Tally) {
        let mut app = app(false);
        app.init_resource::<Changes>().add_systems(FixedUpdate, watch.after(simulate).before(super::run));
        if skip {
            app.add_plugins(super::super::replay_pace::plugin);
            app.insert_resource(Time::<Fixed>::from_hz(60.0));
            app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1.0 / 60.0)));
        }
        let start = tally(&app.world().resource::<Game>().score);
        let (mut asked, mut skipped) = (false, false);
        for _ in 0..60 * 60 * 10 {
            if skip {
                app.update();
            } else {
                app.world_mut().run_schedule(FixedUpdate);
            }
            let g = app.world().resource::<Game>();
            let next_serve = g.phase == Phase::Serve && !g.instant.replaying && !super::playing(app.world()) && tally(&g.score) != start;
            if next_serve {
                assert!(skipped || !skip, "○ never pressed during the replay's rally");
                let score = g.score.clone();
                return (score, std::mem::take(&mut app.world_mut().resource_mut::<Changes>().0), start);
            }
            if ask && !asked && g.instant.shown != 0 && !g.instant.replaying {
                assert!(g.instant.decision.allowed, "the first point didn't allow a replay");
                app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
                asked = true;
            } else if skip && !skipped && g.instant.replaying && g.phase == Phase::Rally {
                app.world_mut().resource_mut::<Pads>().slots[0].shot = Some(kind::SLICE);
                skipped = true;
            }
        }
        panic!("the match never reached its second point (asked {asked}, skipped {skipped})");
    }

    /// B994: a point □ replays counts once. The replay puts the score back to before the point, the replayed point
    /// awards it again at the same tick of the point as the first time, and at the next serve the score is the one
    /// the same match has there without the replay; also when ○ skips the replay to its end.
    #[test]
    fn a_replayed_point_is_scored_once() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let (plain, changes, start) = first_point(false, false);
        let [(at, false, after)] = changes.as_slice() else { panic!("one award without a replay: {changes:?}") };
        assert_eq!(after.0[0] + after.0[1], 1, "the first point scored one point: {after:?}");
        for skip in [false, true] {
            let (score, changes, _) = first_point(true, skip);
            // the serve's state goes back in at the end of the tick that asked, so the next tick sees it
            let back = changes.get(1).map(|c| (c.1, &c.2));
            let ok = changes.len() == 3 && changes[0] == (*at, false, *after) && back == Some((true, &start)) && changes[2] == (*at, true, *after);
            assert!(ok, "want: award at tick {at}, back to {start:?} in the replay, the same award again (skip {skip}); got {changes:?}");
            assert_eq!(format!("{score:?}"), format!("{plain:?}"), "the score after the replay isn't the one without it (skip {skip})");
        }
    }

    /// B994: each umpire word (program, key) after a match tick, with whether the sounds hear that tick for the
    /// first time (a tick heard before plays none of its sounds: `heard::Played`), and whether a replay plays it.
    #[derive(Resource, Default)]
    struct Words(Vec<(bool, bool, (u8, i32))>);

    fn words(g: Res<Game>, played: Res<heard::Played>, mut w: ResMut<Words>) {
        if let Some(v) = g.umpire.voice {
            w.0.push((g.instant.replaying, played.fresh, v));
        }
    }

    /// B994: □ asked once the umpire has called the score (`late`), or as soon as the board has paused, before her
    /// call: the replay's words (her line call and the score, again or for the first time) all fall on ticks heard
    /// for the first time, so they play, as do the point's other sounds.
    #[test]
    fn a_replayed_point_is_heard() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        for late in [true, false] {
            heard_once(late);
        }
    }

    fn heard_once(late: bool) {
        let mut app = app(false);
        app.add_plugins(heard::plugin);
        app.init_resource::<Words>().add_systems(FixedUpdate, words.after(simulate).before(super::run));
        let mut asked = false;
        for _ in 0..60 * 60 * 10 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if g.instant.replays == 1 && !g.instant.replaying {
                break;
            }
            let called = app.world().resource::<Words>().0.iter().any(|w| !w.0 && w.2.0 == hst_sim::umpire::program::SCORE);
            if !asked && called == late && g.instant.shown != 0 && g.phase == Phase::Post {
                app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
                asked = true;
            }
        }
        assert!(asked, "□ never asked (late {late})");
        let w = &app.world().resource::<Words>().0;
        let replayed: Vec<_> = w.iter().filter(|w| w.0).collect();
        assert!(replayed.iter().any(|w| w.2.0 == hst_sim::umpire::program::SCORE), "the replay's post-point never called the score (late {late}): {w:?}");
        assert!(replayed.iter().all(|w| w.1), "a replayed word fell on a tick already heard, so it stays silent (late {late}): {w:?}");
    }
}
