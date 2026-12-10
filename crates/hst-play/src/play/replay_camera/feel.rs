//! B996: the replay's feel against the original's, through the app's frame loop (pacing, replay cameras and the
//! post-point cut-away together). Needs the ISO.

use super::super::*;
use super::ReplayCamera;
use crate::{Args, GameSpace};
use std::time::Duration;

/// A bot match on the frame loop, 60 Hz, with replay pacing, the cut-away director and the replay cameras.
fn app() -> App {
    app_of(vec![6, 1])
}

/// B1011: `app` with characters `chars`.
fn app_of(chars: Vec<usize>) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
    app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
    app.init_resource::<tick_input::TickPads>();
    app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
    app.add_systems(Startup, setup);
    app.init_resource::<instant_replay::Recorder>();
    app.add_plugins((cutaway::plugin, replay_pace::plugin));
    app.add_systems(FixedUpdate, (remember, tick_input::systems(), control, simulate, motions, character::tick, played_out, held_ball, instant_replay::run).chain());
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)));
    app.update();
    app
}

/// One frame: (tick, phase, replaying, replay camera's shot, a cut-away on screen, the match is over).
type Frame = (i32, Phase, bool, Option<u8>, bool, bool);

/// `frames` frames of a bot match with the game's own replay forced at every decided point that allows one (as the
/// original was driven in PCSX2).
fn forced(frames: usize) -> Vec<Frame> {
    forced_with(frames, Duration::from_secs_f64(1.0 / 60.0))
}

/// B1022: `forced` with the frame after each replay's skip lasting `after_skip` of real time (in the app the skip's
/// hundreds of ticks make its frame long, and the next frame's clock sees that).
fn forced_with(frames: usize, after_skip: Duration) -> Vec<Frame> {
    let mut app = app();
    let mut out: Vec<Frame> = vec![];
    for _ in 0..frames {
        let skipped = out.len() >= 2 && out[out.len() - 1].2 && !out[out.len() - 2].2;
        let step = if skipped { after_skip } else { Duration::from_secs_f64(1.0 / 60.0) };
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step));
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
        }
        let g = w.resource::<Game>();
        let rc = w.resource::<ReplayCamera>();
        let shot = if rc.on { rc.shot.as_ref().map(|s| s.number) } else { None };
        out.push((g.instant.ticks, g.phase.clone(), g.instant.replaying, shot, w.resource::<cutaway::Director>().on_screen(), g.score.match_over));
        if g.score.match_over && !g.instant.replaying && g.phase != Phase::Post {
            break;
        }
    }
    out
}

/// Prints each forced replay's timeline as the PCSX2 probe does (context/b996): the camera by tick, the held ticks.
#[test]
#[ignore]
fn probe() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let f = forced(60 * 60 * 12);
    let mut last: Option<&Frame> = None;
    let mut held: Vec<String> = vec![];
    for (i, fr) in f.iter().enumerate() {
        let was = last.is_some_and(|l| l.2);
        if fr.2 && !was {
            eprintln!("replay from frame {i}");
        }
        if !fr.2 && was {
            eprintln!("   held: {}\nreplay over at frame {i} (tick {}, {:?})", held.join(" "), fr.0, fr.1);
            held.clear();
        }
        if fr.2 || fr.4 {
            let cam = |x: &Frame| (x.3, x.4, x.1.clone());
            if last.is_none_or(|l| cam(l) != cam(fr)) {
                eprintln!("   frame {i} tick {} {:?} replay cam {:?} cut-away {}", fr.0, fr.1, fr.3.map(|n| format!("{n:#x}")), fr.4);
            }
            if fr.2 && last.is_some_and(|l| l.0 == fr.0) {
                match held.last_mut() {
                    Some(h) if h.starts_with(&format!("{}x", fr.0)) => {
                        let n: u32 = h.split('x').nth(1).unwrap().parse().unwrap();
                        *h = format!("{}x{}", fr.0, n + 1);
                    }
                    _ => held.push(format!("{}x2", fr.0)),
                }
            }
        }
        last = Some(fr);
    }
}

/// B996: as the original's (context/b996/run1, nine replays forced on slot 5): the slow motion starts on the tick the
/// close-up cuts in (the winning shot's swing; the tick before it is the first shown, at full speed), so the close-up
/// plays slowed (80–117 vsyncs there), and a replay that isn't the match's last plays the post-point cut-away in its post-point (shots
/// 0x61..0x68), after its closing shot.
#[test]
fn replays_slow_on_the_close_up_and_cut_away_after() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    slowed_and_cut_away(&forced(60 * 60 * 6));
}

/// B1022: as in the app, where the frame running the skip takes most of a second: the frame after it still shows the
/// replay from its first tick and the close-up still plays slowed, not caught up at full speed in one frame.
#[test]
fn a_long_skip_frame_still_slows_the_close_up() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    slowed_and_cut_away(&forced_with(60 * 60 * 6, Duration::from_millis(600)));
}

/// B1025: as on the iPhone, where a frame mid-replay can stall (a 105 ms update as a replay began, 2026-12-09): with
/// the first frames after each skip and every 25th replay frame after them lasting 105 ms, each close-up still plays
/// slowed from its first tick, its time not caught up at full speed in the long frame.
#[test]
fn a_long_frame_mid_replay_still_slows_the_close_up() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let long = Duration::from_millis(105);
    slowed_and_cut_away(&forced_by(60 * 60 * 6, |k| if k == 0 { Duration::from_millis(600) } else if k <= 3 || k % 25 == 0 { long } else { Duration::from_secs_f64(1.0 / 60.0) }));
}

/// B1025: `forced` with the `k`-th frame after each replay's skip frame (0 the first) lasting `real(k)`.
fn forced_by(frames: usize, real: impl Fn(usize) -> Duration) -> Vec<Frame> {
    let mut app = app();
    let mut out: Vec<Frame> = vec![];
    let mut since: Option<usize> = None;
    for _ in 0..frames {
        let started = out.len() >= 2 && out[out.len() - 1].2 && !out[out.len() - 2].2;
        since = match (started, since, out.last().is_some_and(|f| f.2)) {
            (true, _, _) => Some(0),
            (_, Some(k), true) => Some(k + 1),
            _ => None,
        };
        let step = since.map_or(Duration::from_secs_f64(1.0 / 60.0), &real);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(step));
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
        }
        let g = w.resource::<Game>();
        let rc = w.resource::<ReplayCamera>();
        let shot = if rc.on { rc.shot.as_ref().map(|s| s.number) } else { None };
        out.push((g.instant.ticks, g.phase.clone(), g.instant.replaying, shot, w.resource::<cutaway::Director>().on_screen(), g.score.match_over));
        if g.score.match_over && !g.instant.replaying && g.phase != Phase::Post {
            break;
        }
    }
    out
}

/// Each finished replay in `f` slows on its close-up (held from its first tick, 60 frames or more) and cuts away in
/// its post-point (the match point's holds its closing shot).
fn slowed_and_cut_away(f: &[Frame]) {
    let (mut replays, mut slowed, mut cut) = (0, 0, 0);
    let mut i = 0;
    while i < f.len() {
        if !f[i].2 {
            i += 1;
            continue;
        }
        let end = f[i..].iter().position(|x| !x.2).map_or(f.len(), |n| i + n);
        let r = &f[i..end];
        i = end;
        if end == f.len() {
            break;
        }
        replays += 1;
        // the tick held longest, and the frames the close-up (a listed stroke shot, 0x26..0x52) is on screen
        let mut held: Vec<(i32, usize)> = vec![];
        for x in r {
            match held.last_mut() {
                Some((t, n)) if *t == x.0 => *n += 1,
                _ => held.push((x.0, 1)),
            }
        }
        let close: Vec<&Frame> = r.iter().filter(|x| x.3.is_some_and(|n| (0x26..0x53).contains(&n))).collect();
        let frames = |t: i32| held.iter().find(|h| h.0 == t).map_or(0, |h| h.1);
        if let Some(first) = close.first() {
            eprintln!("replay {replays}: close-up from tick {} for {} frames, ticks before/at it {}/{} frames", first.0, close.len(), frames(first.0 - 1), frames(first.0));
            // B1029b: or it opens the drawn replay (the skip's last tick, its tick before unseen) and slows within the
            // next few ticks, from its hitter's swing
            let opens = frames(first.0 - 1) == 0 && (1..=3).any(|k| frames(first.0 + k) > 1);
            if (frames(first.0 - 1) == 1 && frames(first.0) > 1 || opens) && close.len() >= 60 {
                slowed += 1;
            }
        }
        let cut_away = r.iter().any(|x| x.1 == Phase::Post && x.4);
        if r.iter().any(|x| x.5) {
            // the match-ending point's closing shot holds to the end, as on the original (B172)
            assert!(!cut_away, "a cut-away in the match point's replay");
            cut += 1;
        } else if cut_away {
            cut += 1;
        }
    }
    assert!(replays >= 2, "only {replays} replays");
    assert_eq!(slowed, replays, "close-ups at full speed: {slowed} of {replays} slowed");
    assert_eq!(cut, replays, "no cut-away in the replay's post-point: {cut} of {replays}");
}

/// B1011: one forced replay: the point's shots as the replay camera recorded and marked them, and the frames each
/// replay tick was on screen.
struct Replayed {
    shots: Vec<super::Rec>,
    held: Vec<(i32, u32)>,
}

/// The forced replays of `frames` frames of a bot match (as `forced`), each with its point's shots.
fn replayed(chars: Vec<usize>, frames: usize) -> Vec<Replayed> {
    let mut app = app_of(chars);
    let (mut out, mut was, mut whole) = (Vec::<Replayed>::new(), false, 0);
    for _ in 0..frames {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
            g.instant.decision.replay = true;
        }
        let g = w.resource::<Game>();
        let (replaying, t, over) = (g.instant.replaying, g.instant.ticks, g.score.match_over && g.phase != Phase::Post);
        if replaying && !was {
            out.push(Replayed { shots: w.resource::<ReplayCamera>().live.clone(), held: vec![] });
        }
        if replaying && let Some(r) = out.last_mut() {
            match r.held.last_mut() {
                Some((u, n)) if *u == t => *n += 1,
                _ => r.held.push((t, 1)),
            }
        }
        if !replaying && was {
            whole = out.len();
        }
        was = replaying;
        if over && !replaying {
            break;
        }
    }
    out.truncate(whole);
    out
}

/// B1011: each kind of the game's own replay slows as the original's (context/b996/run1, slot 5; research/journal/
/// 2026-12-08-b1011-replay-slow-rows/SPEC.md), by the point's winning shot as the replay camera marks it:
/// - a won rally shot: its lead-in over the hitter's swing, then the hit's 2 → 6 → 1 ramp, full speed from 15 ticks
///   after the shot;
/// - a won smash: its own lead-in (×120 / swing ticks on the swing's first tick), nothing slowed from the smash on;
/// - no marked shot (the last shot lost the point, or an ace): 101 ticks at half speed from the first one drawn,
///   then full speed.
///
/// Frames per tick ±1 for the clock's rounding; the replay's last tick (cut off by the match going on) unchecked.
/// Characters 3 and 6: their bot match has all three kinds in its first replays (most bot points are won by the last
/// shot).
#[test]
fn each_kind_of_replay_slows_as_the_original() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    const HIT: [u32; 15] = [2, 3, 5, 6, 6, 6, 5, 5, 5, 4, 4, 3, 3, 3, 2];
    let near = |n: u32, want: u32| n.abs_diff(want) <= 1;
    let mut seen = [0; 3];
    for (i, r) in replayed(vec![3, 6], 60 * 60 * 4).iter().enumerate() {
        let held = &r.held[..r.held.len() - 1];
        let frames = |t: i32| held.iter().find(|h| h.0 == t).map(|h| h.1);
        let marked = r.shots.last().filter(|s| r.shots.len() >= 2 && matches!(s.kind, 3 | 6));
        eprintln!("replay {}: {:?} held {:?}", i + 1, marked.map(|s| (s.kind, s.tick, s.lead)), held.iter().filter(|h| h.1 > 1).collect::<Vec<_>>());
        match marked {
            Some(s) => {
                let lead = if s.lead > 0 { s.lead } else { 2 };
                let first = s.tick - lead;
                let budget = if s.kind == 6 { 120 } else { 62 };
                assert_eq!(frames(first - 1), Some(1), "replay {}: the tick before the swing", i + 1);
                let f = frames(first).unwrap_or(0);
                assert!(near(f, (budget / lead as u32).max(2)), "replay {}: swing's first tick {f} frames, budget {budget} over {lead}", i + 1);
                // the lead-in over the swing: the row's ramp from ×(budget / swing) to ×1
                let curve = if s.kind == 6 { (30.0, 7.0) } else { (2.0, 0.0) };
                for k in 0..lead {
                    let want = super::super::replay_pace::ramp(budget as i32 / lead, 1, lead, curve, k) + 1;
                    let n = frames(first + k).unwrap_or(0);
                    assert!(near(n, want), "replay {} (kind {}): lead-in tick {k} {n} frames, want {want}", i + 1, s.kind);
                }
                for (k, &(t, n)) in held.iter().filter(|h| h.0 >= s.tick).enumerate() {
                    let want = if s.kind == 6 { 1 } else { HIT.get(k).copied().unwrap_or(1) };
                    assert!(near(n, want), "replay {} (kind {}): tick {t} {n} frames, want {want}", i + 1, s.kind);
                }
                seen[if s.kind == 6 { 1 } else { 0 }] += 1;
            }
            None => {
                let at = held.iter().position(|h| h.1 > 1).expect("nothing slowed");
                let slow = held[at..].iter().take_while(|h| (2..=3).contains(&h.1)).count();
                assert!(slow >= 100.min(held.len() - at), "replay {}: {slow} ticks at half speed, {:?}", i + 1, &held[at..]);
                // then full speed (the stretch's end may round a frame long)
                assert!(held[at + slow..].iter().skip(1).all(|h| h.1 == 1), "replay {}: not full speed after half speed {:?}", i + 1, &held[at + slow..]);
                assert!(slow <= 102, "replay {}: half speed for {slow} ticks", i + 1);
                // from the first drawn tick: 20 before the last shot, after the shot ahead of it
                if let [.., before, last] = r.shots.as_slice() {
                    let from = (last.tick - 20).max(before.tick + 1);
                    assert!(held[at].0.abs_diff(from) <= 1, "replay {}: half speed from tick {}, want {from}", i + 1, held[at].0);
                }
                seen[2] += 1;
            }
        }
    }
    eprintln!("won rally shots, smashes, unmarked: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "a kind of replay not seen: {seen:?}");
}


/// B1014: a close-up that hands over to the still shot (the original's 0x37 and 0x4d) is followed at its hit by the
/// still shot, from the close-up's last view, for `cutaway::STILL_TICKS` ticks, zooming to its own field of view;
/// then the replay's next shot. Main cut from the close-up straight to the closing shot 15 ticks after the hit.
/// The still shot takes over the close-up's tilt (which grew from level since the swing) and levels it out.
#[test]
fn a_close_up_hands_over_to_the_still_shot() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut seen = 0;
    for chars in [vec![6, 1], vec![0, 3], vec![2, 5], vec![4, 7]] {
        let mut app = app_of(chars);
        // (tick, shot, its eye, its fov, hands to the still shot, its roll) for each tick of each replay
        let mut run: Vec<(i32, u8, [f32; 3], f32, bool, f32)> = vec![];
        for _ in 0..60 * 60 * 6 {
            app.update();
            let w = app.world_mut();
            let mut g = w.resource_mut::<Game>();
            if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
                g.instant.decision.replay = true;
            }
            let g = w.resource::<Game>();
            let rc = w.resource::<ReplayCamera>();
            let Some(s) = rc.shot.as_ref().filter(|_| rc.on && g.instant.replaying) else {
                seen += check(&run);
                run.clear();
                continue;
            };
            let t = g.instant.ticks;
            if run.last().is_none_or(|l| l.0 != t) {
                run.push((t, s.number, [s.cam[3][0], s.cam[3][1], s.cam[3][2]], s.fov, s.hands_to_still(), s.ch(hst_sim::cutaway::ch::ROLL)));
            }
            if g.score.match_over && g.phase != Phase::Post {
                break;
            }
        }
        if seen >= 2 {
            break;
        }
    }
    assert!(seen > 0, "no replay showed a close-up that hands over to the still shot");
}

/// Checks one replay's ticks (see `a_close_up_hands_over_to_the_still_shot`); the close-ups that handed over.
fn check(run: &[(i32, u8, [f32; 3], f32, bool, f32)]) -> usize {
    let mut n = 0;
    for (i, w) in run.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        if !a.4 || b.1 == a.1 {
            continue;
        }
        assert_eq!(b.1, hst_sim::cutaway::STILL, "close-up {:#x} cut to {:#x} at tick {}", a.1, b.1, b.0);
        // its first view is from the close-up's eye; the zoom starts from the close-up's field of view
        assert!((0..3).all(|k| (a.2[k] - b.2[k]).abs() < 1e-4), "still shot eye {:?} ≠ close-up's {:?}", b.2, a.2);
        assert!((b.3 - a.3).abs() < 0.02, "still shot fov {} from close-up's {}", b.3, a.3);
        // the close-up tilted in from level since its swing; the still shot levels out from its tilt
        let start = run[..=i].iter().rposition(|r| r.1 != a.1).map_or(0, |k| k + 1);
        assert!(run[start].5.abs() < a.5.abs() || a.5 == 0.0, "close-up {:#x} didn't tilt in: {} → {}", a.1, run[start].5, a.5);
        assert!((b.5 - a.5).abs() <= a.5.abs() / 10.0 + 1e-4, "still shot roll {} from close-up's {}", b.5, a.5);
        let len = run[i + 1..].iter().take_while(|r| r.1 == hst_sim::cutaway::STILL).count() as i32;
        let more = run.len() > i + 1 + len as usize;
        assert!(len == hst_sim::cutaway::STILL_TICKS || !more, "still shot held {len} ticks");
        eprintln!("close-up {:#x} → still shot for {len} ticks at tick {}", a.1, b.0);
        n += 1;
    }
    n
}

/// B1014: the low close-ups 0x45/0x47 frame the player from in front, below, looking up at them as the original does
/// (its frames: `every_replay_shot_on_the_games_frames`). The live table's "no frame" kept a spot (w 1), so every
/// close-up without a second subject turned to the court centre and looked down at the ground, away from the player.
#[test]
fn the_low_close_ups_look_up_at_the_player() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut seen = 0;
    for chars in [vec![0, 3], vec![2, 5]] {
        let mut app = app_of(chars.clone());
        for _ in 0..60 * 60 * 6 {
            if seen >= 16 {
                break;
            }
            app.update();
            let w = app.world_mut();
            let mut g = w.resource_mut::<Game>();
            if !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown == 0 {
                g.instant.decision.replay = true;
            }
            let g = w.resource::<Game>();
            let rc = w.resource::<ReplayCamera>();
            if let (Some(s), Some(snap)) = (rc.shot.as_ref().filter(|_| rc.on && g.instant.replaying), rc.snap)
                && matches!(s.number, 0x45 | 0x47)
            {
                let (f, e, p) = (s.cam[2], s.cam[3], g.players[snap.roles[1]].pos);
                let toward = f[0] * (p[0] - e[0]) + f[2] * (p[2] - e[2]);
                assert!(toward > 0.0 && f[1] < 0.0, "{chars:?} shot {:#x} tick {}: eye {e:.2?} looks {f:.2?}, player at {p:.2?}", s.number, g.instant.ticks);
                seen += 1;
            }
            if g.score.match_over && g.phase != Phase::Post {
                break;
            }
        }
    }
    assert!(seen > 0, "no low close-up replayed");
}

/// B1025: a replay □ asks for opens on the serve's camera as the original's do (context/b1025, □ on slots 3 and 4:
/// the serve's pick on screen from the first drawn tick to 10 ticks after the serve, then a tracking shot), not on a
/// tracking shot that hands over to it for a third of a second around the serve; and its winning shot's close-up
/// plays slowed (slot 4: 22 ticks over 109 vsyncs). Bot match on the frame loop, □ in each point's post-point.
#[test]
fn an_asked_replay_opens_on_the_serve_camera() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let mut app = app();
    let (mut asked_at, mut replays) = (0, vec![]);
    let mut frames: Vec<(i32, Option<u8>)> = vec![];
    for f in 0..60 * 60 * 2 {
        app.update();
        let w = app.world_mut();
        let g = w.resource::<Game>();
        if !g.instant.replaying && f > asked_at + 600 && super::super::instant_replay::askable(g, Some(&hst_base::replay_choice::Choice::default()), false) {
            asked_at = f;
            w.resource_mut::<Pads>().slots[0].serve = true;
        }
        let g = w.resource::<Game>();
        let rc = w.resource::<ReplayCamera>();
        if g.instant.replaying {
            if frames.is_empty() {
                let shots: Vec<(i32, u8)> = rc.live.iter().map(|r| (r.tick, r.kind)).collect();
                replays.push((shots, vec![]));
            }
            frames.push((g.instant.ticks, if rc.on { rc.shot.as_ref().map(|s| s.number) } else { None }));
        } else if !frames.is_empty() {
            replays.last_mut().unwrap().1 = std::mem::take(&mut frames);
        }
    }
    let mut checked = 0;
    for (shots, frames) in replays.iter().filter(|r| !r.1.is_empty()) {
        let serve = shots[0].0;
        let at_serve = frames.iter().find(|f| f.0 == serve).expect("serve not shown").1;
        let cams: Vec<Option<u8>> = frames.iter().take_while(|f| f.0 <= serve).map(|f| f.1).collect();
        eprintln!("shots {shots:?}: cameras to the serve {:?}", cams.iter().collect::<std::collections::BTreeSet<_>>());
        assert!(cams.iter().all(|&c| c == at_serve), "the serve's camera {at_serve:x?} not on from the first drawn tick: {cams:x?}");
        let close: Vec<&(i32, Option<u8>)> = frames.iter().filter(|f| f.1.is_some_and(|n| (0x26..0x53).contains(&n))).collect();
        if let (Some(a), Some(b)) = (close.first(), close.last()) {
            assert!(close.len() as i32 > 3 * (b.0 - a.0 + 1), "close-up at full speed: {} frames for ticks {}..={}", close.len(), a.0, b.0);
        }
        checked += 1;
    }
    assert!(checked >= 1, "no asked replay checked");
}

/// B1086: after two or four △ changes the replays' tracking pair is a fixed camera's (0x10, 0xf), which stood still for
/// the whole replay and missed the play (bug reports 20261210-153355 and -153449). Started on those pairs, every replay
/// asked for (□, which tracks from the serve) tracks on the moving camera instead, never a fixed one, and a replay whose
/// last shot won the point still cuts to a close-up of it.
#[test]
fn replays_after_camera_changes_track_the_ball() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    for changes in [2, 4] {
        let mut app = app();
        app.world_mut().resource_mut::<ReplayCamera>().changes = changes;
        let (mut asked_at, mut shown, mut was, mut close_ups, mut won) = (0, vec![], false, 0, 0);
        for f in 0..60 * 60 * 2 {
            app.update();
            let w = app.world_mut();
            let g = w.resource::<Game>();
            if !g.instant.replaying && f > asked_at + 600 && super::super::instant_replay::askable(g, Some(&hst_base::replay_choice::Choice::default()), false) {
                asked_at = f;
                w.resource_mut::<Pads>().slots[0].serve = true;
            }
            let replaying = w.resource::<Game>().instant.replaying;
            let rc = w.resource::<ReplayCamera>();
            if replaying && !was && rc.live.last().is_some_and(|r| rc.live.len() >= 2 && matches!(r.kind, 3 | 6)) {
                won += 1;
            }
            if let Some(n) = rc.shot.as_ref().filter(|_| rc.on && replaying).map(|s| s.number)
                && shown.last() != Some(&n)
            {
                shown.push(n);
                close_ups += usize::from((0x26..0x53).contains(&n));
            }
            was = replaying;
        }
        eprintln!("{changes} changes: shots {shown:x?}");
        assert!(!shown.iter().any(|n| hst_sim::cutaway::FIXED_TRACKING.contains(n)), "a fixed tracking camera after {changes} changes: {shown:x?}");
        assert!(shown.contains(&hst_sim::cutaway::MOVING_TRACKING), "no moving tracking shot after {changes} changes: {shown:x?}");
        assert!(won == 0 || close_ups > 0, "{won} won replays with no close-up after {changes} changes: {shown:x?}");
    }
}
