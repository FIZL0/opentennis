//! B1051: the players' reactions around the game's own instant replay, against the original's (PCSX2 slot 4, a
//! doubles match, the replay forced as the point ends: research/journal/2026-12-09-b1051-own-replay-reactions).
//!
//! With its own replay coming, the original's live post-point runs no reaction and draws nothing from the shared
//! generator up to the replay; the replay's post-point reacts once, with every player's plain motion and no team
//! pick draw; its cut-away has the camera from the reactions' 2nd frame through the 5th (the voice's view test);
//! the match goes on from the replay's post-point, so nobody reacts again. Needs the ISO.

use super::super::*;
use crate::{Args, GameSpace};
use std::time::Duration;

/// One reaction start: during a replay or not, the game's own replay as it stood, the shared draws the start made,
/// each player's motion.
#[derive(Clone, Debug)]
struct Start {
    replaying: bool,
    own: Option<bool>,
    draws: usize,
    motions: Vec<i32>,
}

#[derive(Resource, Default)]
struct Log {
    /// The shared generator's index before the reactions' check.
    before: usize,
    reacted: bool,
    starts: Vec<Start>,
    /// Frames since the reactions started (the voice's count: 1 on the start's tick), 0 without.
    frames: u32,
    /// Per reaction start: (frame, the cut-away on screen, the camera's view, the view the last frame drew) for frames
    /// 1–5.
    views: Vec<Vec<(u32, bool, hst_sim::camera::View, hst_sim::camera::View)>>,
    /// The live post-point with the game's own replay coming: the shared index at its first tick, and at its last.
    live: Option<(usize, usize)>,
    /// Shared draws in each live post-point before its own replay started.
    live_draws: Vec<usize>,
    was_replaying: bool,
}

fn index(g: &Game) -> usize {
    g.rng.shared.0.1
}

fn draws(from: usize, to: usize) -> usize {
    (to + 624 - from) % 624
}

fn before(g: Res<Game>, mut log: ResMut<Log>) {
    log.before = index(&g);
    log.reacted = g.post.as_ref().is_some_and(|p| p.reacted);
}

/// After the reactions' first check (`react_first`), or a tick's `simulate` for a start it made.
fn after(g: Res<Game>, held: Res<ReactionRoots>, mut log: ResMut<Log>) {
    let reacted = g.post.as_ref().is_some_and(|p| p.reacted);
    if reacted && !log.reacted {
        let start = Start {
            replaying: g.instant.replaying,
            own: super::own_replay(&g, None, false),
            draws: draws(log.before, index(&g)),
            // `react_first` holds the reaction's roots through its tick's `control`
            motions: g.players.iter().enumerate().map(|(i, p)| held.0.get(i).copied().flatten().or(p.root).map_or(-1, |r| r.motion as i32)).collect(),
        };
        log.starts.push(start);
        log.views.push(vec![]);
    }
    log.reacted = reacted;
}

/// After the cut-away and the replay camera: the camera each reaction frame shows.
fn camera(g: Res<Game>, d: Res<cutaway::Director>, mut log: ResMut<Log>) {
    log.frames = if g.post.as_ref().is_some_and(|p| p.reacted) { log.frames + 1 } else { 0 };
    let f = log.frames;
    if (1..=5).contains(&f)
        && let Some(v) = log.views.last_mut()
    {
        v.push((f, d.on_screen(), g.cam.view, g.prev_view));
    }
}

/// Before the replay's start (end of tick): the live post-point's draws while its own replay is coming.
fn live(g: Res<Game>, mut log: ResMut<Log>) {
    let coming = super::own_replay(&g, None, false) == Some(false);
    if g.phase == Phase::Post && !g.instant.replaying && coming {
        let i = index(&g);
        log.live = Some(log.live.map_or((i, i), |(first, _)| (first, i)));
    }
}

fn started(g: Res<Game>, mut log: ResMut<Log>) {
    if g.instant.replaying && !log.was_replaying
        && let Some((first, last)) = log.live.take()
    {
        log.live_draws.push(draws(first, last));
    }
    if g.phase == Phase::Serve && !g.instant.replaying {
        log.live = None;
    }
    log.was_replaying = g.instant.replaying;
}

/// A doubles bot match on the frame loop, with the reactions' first check, the cut-away, the replay cameras and pacing
/// and the reaction voices.
fn app() -> App {
    app_for(false)
}

/// `app`, a singles match (two bots) when `singles`.
fn app_for(singles: bool) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles, chars: if singles { vec![6, 1] } else { vec![6, 1, 2, 5] }, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.insert_resource(crate::replay_choice::Choice { replays: crate::replay_choice::Replays::On, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.init_resource::<Log>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<super::Recorder>();
    app.add_plugins((cutaway::plugin, replay_camera::plugin, replay_pace::plugin, reaction_voices::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, super::run).chain());
    app.init_resource::<ReactionRoots>();
    app.add_systems(FixedUpdate, (react_first.after(remember).before(control), reaction_roots.after(control).before(simulate)));
    app.add_systems(FixedUpdate, (before.after(remember).before(react_first), after.after(react_first).before(control)));
    app.add_systems(FixedUpdate, after.after(simulate).before(motions));
    app.add_systems(FixedUpdate, camera.after(replay_camera::step).before(super::run));
    app.add_systems(FixedUpdate, (live.after(held_ball).after(camera).before(super::run), started.after(super::run)));
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

/// The match's first `points` points, the game's own replay forced at each that allows one when `replay`.
fn run(replay: bool, points: usize) -> Log {
    run_for(false, replay, points)
}

/// `run`, a singles match when `singles`.
fn run_for(singles: bool, replay: bool, points: usize) -> Log {
    let mut app = app_for(singles);
    let (mut seen, mut was_post) = (0, false);
    for _ in 0..60 * 60 * 8 {
        app.update();
        let mut g = app.world_mut().resource_mut::<Game>();
        if replay && !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
        }
        let post = g.phase == Phase::Post && !g.instant.replaying;
        if was_post && !post && g.phase == Phase::Serve && !g.instant.replaying {
            seen += 1;
            if seen == points {
                break;
            }
        }
        was_post = post || was_post && g.phase != Phase::Serve;
    }
    app.world_mut().remove_resource::<Log>().unwrap()
}

#[test]
fn own_replay_reactions_run_once_in_the_replay() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let plain = run(false, 4);
    eprintln!("without replays: {:?}", plain.starts);
    assert!(plain.starts.iter().all(|s| !s.replaying && s.own.is_none() && s.draws == 4), "a plain doubles reaction start made other than its 4 team draws: {:?}", plain.starts);
    let forced = run(true, 4);
    eprintln!("forced: {:?}\n  live draws {:?}", forced.starts, forced.live_draws);
    assert!(!forced.live_draws.is_empty(), "no own replay started");
    assert!(forced.live_draws.iter().all(|&d| d == 0), "the live post-point drew with its own replay coming: {:?}", forced.live_draws);
    let live: Vec<_> = forced.starts.iter().filter(|s| !s.replaying).collect();
    assert!(live.is_empty(), "the live post-point reacted with its own replay coming: {live:?}");
    assert_eq!(forced.starts.len(), forced.live_draws.len(), "not one reaction per replayed point: {:?}", forced.starts);
    for (s, views) in forced.starts.iter().zip(&forced.views) {
        assert_eq!(s.own, Some(true), "{s:?}");
        assert_eq!(s.draws, 0, "the replay's reaction start drew: {s:?}");
        assert!(s.motions.iter().all(|&m| m < hst_sim::motion::id::TEAM), "a team reaction in the own replay: {s:?}");
        // the cut-away has the camera from the reactions' 2nd frame through the voice's 5th, whose view test sees the
        // cut-away's 4th-frame view (the last drawn)
        let held: Vec<_> = views.iter().filter(|v| v.0 >= 2).collect();
        assert_eq!(held.len(), 4, "{views:?}");
        assert!(held.iter().all(|v| v.1), "the cut-away isn't on screen by the reactions' 2nd frame: {views:?}");
        assert_eq!(held[3].3, held[2].2, "the voice's frame doesn't see the cut-away's last drawn view: {views:?}");
    }
}

/// B1058: the first point's game-own replay forced as in `run`, with □ pressed to land `at` ticks after the board's
/// pause ran out (a dry run finds that tick: the match plays the same each time). The log up to the next live serve,
/// and what started each replay.
fn square_run(at: i32) -> (Log, Vec<super::Start>) {
    let pause_end = |press: Option<i32>| {
        let mut app = app();
        let (mut end, mut kinds, mut was, mut pressed) = (None, vec![], false, false);
        for _ in 0..60 * 60 * 8 {
            app.update();
            let mut g = app.world_mut().resource_mut::<Game>();
            if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
                g.instant.decision.replay = true;
            }
            let own = !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.replay;
            if own && end.is_none() && g.instant.shown != 0 {
                end = Some(g.instant.shown);
            }
            // a press set now is read on the next tick
            if let Some(t) = press
                && own
                && !pressed
                && g.instant.ticks + 1 == t
            {
                pressed = true;
                app.world_mut().resource_mut::<Pads>().slots[0].serve = true;
            }
            let g = app.world().resource::<Game>();
            if g.instant.replaying && !was {
                kinds.push(g.instant.start);
            }
            was = g.instant.replaying;
            if !kinds.is_empty() && !g.instant.replaying {
                break;
            }
        }
        (end, kinds, app.world_mut().remove_resource::<Log>().unwrap())
    };
    let end = pause_end(None).0.expect("no own replay coming");
    let (_, kinds, log) = pause_end(Some(end + at));
    (log, kinds)
}

/// B1058: the original takes □ while its own replay is coming only on the tick the board's pause runs out (PCSX2 slot
/// 4, SPEC R6): the replay it starts plays from the serve, but its post-point keeps the own replay's skips (no team
/// pick, the instant replay's voice keys). A press a tick later leaves the game's own replay as it was.
#[test]
fn square_takes_over_the_own_replay_only_as_the_pause_ends() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let (log, kinds) = square_run(0);
    eprintln!("□ at the pause end: {kinds:?} {:?}", log.starts);
    assert_eq!(kinds, [super::Start::Toss], "□ on the pause-end tick didn't start its replay");
    assert!(log.starts.iter().all(|s| s.replaying), "the live post-point reacted: {:?}", log.starts);
    assert_eq!(log.starts.len(), 1, "not one reaction, in the replay: {:?}", log.starts);
    let s = &log.starts[0];
    assert_eq!(s.own, Some(true), "the □ replay's reactions aren't on the instant replay's keys: {s:?}");
    assert_eq!(s.draws, 0, "the □ replay's reaction start drew the team pick: {s:?}");
    assert!(s.motions.iter().all(|&m| m < hst_sim::motion::id::TEAM), "a team reaction in the □ replay: {s:?}");
    for at in [1, 4, 7] {
        let (_, kinds) = square_run(at);
        assert_eq!(kinds, [super::Start::Highlight], "□ {at} ticks after the pause end changed the game's own replay");
    }
}

/// B1060: one point's post-point timing in ticks from its first tick (the original's post-point tick 1): the tick the
/// reactions start on (`reacted`, the voice's frame 1) and the first serve tick after it (none past a change of ends),
/// and whether it was a replay's point.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Timing {
    /// Which point: the live post-points before it (a replay's post-point shares its live one's).
    point: usize,
    replaying: bool,
    react: Option<u32>,
    serve: Option<u32>,
}

#[derive(Resource, Default)]
struct Clock {
    tick: u32,
    /// The current post-point's first tick.
    start: Option<u32>,
    was_post: bool,
    was_reacted: bool,
    points: Vec<Timing>,
    /// Live post-points so far.
    live: usize,
}

/// End of each tick: the post-point's first tick starts a point's clock; its reaction start and the next serve read it.
fn clock(g: Res<Game>, mut c: ResMut<Clock>) {
    c.tick += 1;
    let t = c.tick;
    let post = g.phase == Phase::Post;
    if post && !c.was_post {
        c.start = Some(t);
        c.was_reacted = false;
        if !g.instant.replaying {
            c.live += 1;
        }
        let point = c.live;
        c.points.push(Timing { point, replaying: g.instant.replaying, react: None, serve: None });
    }
    let reacted = g.post.as_ref().is_some_and(|p| p.reacted);
    let was_reacted = c.was_reacted;
    if let Some(s) = c.start {
        let point = c.points.last_mut().unwrap();
        if reacted && !was_reacted {
            point.react.get_or_insert(t - s);
        }
        // a change of ends between them isn't the post-point's (no serve time)
        if matches!(g.phase, Phase::Serve | Phase::ChangeEnds(_)) {
            point.serve = (g.phase == Phase::Serve).then_some(t - s);
            c.start = None;
        }
    }
    c.was_post = post;
    c.was_reacted = reacted;
}

/// The post-point timings of the match's first `points` live serves after a point, the game's own replay forced at
/// each point that allows one when `replay`.
fn timings(singles: bool, replay: bool, points: usize) -> Vec<Timing> {
    let mut app = app_for(singles);
    app.init_resource::<Clock>();
    app.add_systems(FixedUpdate, clock.after(started));
    for _ in 0..60 * 60 * 8 {
        app.update();
        let mut g = app.world_mut().resource_mut::<Game>();
        if replay && !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
        }
        let c = app.world().resource::<Clock>();
        if c.start.is_none() && c.points.iter().filter(|p| !p.replaying && p.serve.is_some()).count() >= points {
            break;
        }
    }
    app.world_mut().remove_resource::<Clock>().unwrap().points
}

/// B1060: the replay's post-point runs as the original's (PCSX2 slot 4, doubles, and the `bots_singles` save state,
/// the own replay forced as the point ends; the game's tick counter, not vsyncs: research/journal/
/// 2026-12-09-b1060-own-replay-timing): reactions on tick 33 (their frame 1), the next serve after tick 149, the same
/// live and in the replay, in singles and doubles. Each replayed point's post-point runs as the same point's without
/// replays (a game's points with the board's longer turns too); faults and lets have no reaction.
#[test]
fn own_replay_post_point_runs_as_long_as_the_original() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let reacting = |points: Vec<Timing>| -> Vec<_> { points.into_iter().filter(|p| p.react.is_some()).collect() };
    for singles in [false, true] {
        let plain = reacting(timings(singles, false, 6));
        // a point with its own replay serves twice: the replay, then the next point
        let forced = reacting(timings(singles, true, 12));
        eprintln!("singles {singles}\n  plain {plain:?}\n  forced {forced:?}");
        let paired: Vec<_> = forced.iter().filter_map(|f| plain.iter().find(|p| p.point == f.point).map(|p| (f, p))).collect();
        let replayed: Vec<_> = paired.iter().filter(|(f, _)| f.replaying).collect();
        assert!(paired.len() >= 4 && replayed.len() >= 2, "singles {singles}: too few reacting or replayed post-points: {forced:?}");
        for (f, p) in &paired {
            assert_eq!((f.react, f.serve), (p.react, p.serve), "singles {singles}: a replay's post-point ran other than its point's without replays: {forced:?} against {plain:?}");
        }
        // the kind of point measured: reactions 32 ticks after the post-point's first, the serve 149 after it
        assert!(replayed.iter().filter(|(f, _)| f.react == Some(32) && f.serve == Some(149)).count() >= 2, "singles {singles}: no replayed post-point at the original's 33/149 ticks: {forced:?}");
    }
}

/// B1060: in singles too (the original's `bots_singles` save state, own replay forced) the live post-point holds its
/// reaction and draws nothing while the own replay comes, and the replay's reaction start draws nothing, with every
/// player on the plain motion (45, 44 there).
#[test]
fn singles_own_replay_reactions_run_once_in_the_replay() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let forced = run_for(true, true, 4);
    eprintln!("singles forced: {:?}\n  live draws {:?}", forced.starts, forced.live_draws);
    assert!(!forced.live_draws.is_empty(), "no own replay started");
    assert!(forced.live_draws.iter().all(|&d| d == 0), "the live post-point drew with its own replay coming: {:?}", forced.live_draws);
    let replayed: Vec<_> = forced.starts.iter().filter(|s| s.replaying).collect();
    assert_eq!(replayed.len(), forced.live_draws.len(), "not one reaction per replayed point: {:?}", forced.starts);
    assert!(forced.starts.iter().all(|s| s.replaying || s.own.is_none()), "the live post-point reacted with its own replay coming: {:?}", forced.starts);
    for s in replayed {
        assert_eq!(s.own, Some(true), "{s:?}");
        assert_eq!(s.draws, 0, "the replay's reaction start drew: {s:?}");
        assert!(s.motions.iter().all(|&m| m < hst_sim::motion::id::TEAM), "a team reaction in the own replay: {s:?}");
    }
}

