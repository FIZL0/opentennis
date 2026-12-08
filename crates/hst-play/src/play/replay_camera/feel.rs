//! B996: the replay's feel against the original's, through the app's frame loop (pacing, replay cameras and the
//! post-point cut-away together). Needs the ISO.

use super::super::*;
use super::ReplayCamera;
use crate::{Args, GameSpace};
use std::time::Duration;

/// A bot match on the frame loop, 60 Hz, with replay pacing, the cut-away director and the replay cameras.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()));
    app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
    app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 2, pads: None });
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
    let mut app = app();
    let mut out = vec![];
    for _ in 0..frames {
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
    let f = forced(60 * 60 * 6);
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
            if frames(first.0 - 1) == 1 && frames(first.0) > 1 && close.len() >= 60 {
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
