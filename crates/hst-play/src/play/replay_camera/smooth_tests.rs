//! B1092: the replay's moving tracking cameras turn smoothly within a shot, across hits too (bug report
//! 20261210-155403: they jerked at every hit). Needs the ISO.

use super::super::*;
use super::ReplayCamera;

/// One app frame of a replay under a shot: (tick, shot, the shot's drawn frames, hits so far, view forward, eye).
type Drawn = (i32, u8, u32, i32, [f32; 3], [f32; 3]);

/// An eye that moves this far (m) in one tick is a cut the shot's script makes (0x15 moves to its second angle in one
/// tick after 700 ticks, 10 m away). The snaps at hits turn the view without moving the eye.
const SCRIPTED_CUT: f32 = 3.0;

/// Most a tracking shot's aim turns in one drawn frame within the shot. Before the fix, 0x8 turned 8.35° in one
/// frame at every hit; its smooth turns stay under 1°.
const MAX_TURN: f32 = 2.0;

/// Most the eye moves (m) in one drawn frame within a tracking shot, short of a scripted cut.
const MAX_MOVE: f32 = 0.3;

fn angle(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() * (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
    (d / n).clamp(-1.0, 1.0).acos().to_degrees()
}

/// The frames drawn by the replays that □ asks for in each post-point of a bot match of `chars`. `changes` sets how
/// many times △ has changed the tracking pair, so it picks which tracking camera is used. Stops after `replays`.
fn drawn(chars: Vec<usize>, changes: i32, replays: usize, frames: usize) -> Vec<Vec<Drawn>> {
    let mut app = super::hold_tests::app_of(chars);
    app.world_mut().resource_mut::<ReplayCamera>().changes = changes;
    let (mut out, mut was): (Vec<Vec<Drawn>>, bool) = (vec![], false);
    for _ in 0..frames {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        g.instant.decision.replay = false;
        let ask = !g.instant.replaying && g.phase == Phase::Post && g.instant.decision.allowed && g.instant.shown != 0 && g.instant.point_asked == 0;
        if ask {
            w.resource_mut::<Pads>().slots[0].serve = true;
        }
        let g = w.resource::<Game>();
        let rc = w.resource::<ReplayCamera>();
        let on = g.instant.replaying && rc.on;
        if on && !was {
            out.push(vec![]);
        }
        if !on && was && out.len() == replays {
            break;
        }
        was = on;
        if let (true, Some(s)) = (on, rc.shot.as_ref()) {
            out.last_mut().unwrap().push((g.instant.ticks, s.number, rc.drawn_frames, g.shots, g.cam.view.rot[2], g.cam.view.eye));
        }
        if g.score.match_over && !g.instant.replaying && g.phase != Phase::Post {
            break;
        }
    }
    out
}

fn eye_move(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The most the aim turns and the eye moves in one drawn frame within a tracking shot (`tracking`), how many hits
/// those shots saw, and the tick of the biggest turn.
/// A tick held for n app frames turns over all n of them.
fn worst(replays: &[Vec<Drawn>], tracking: u8) -> (f32, f32, usize, i32) {
    let (mut most, mut moved, mut hits, mut at) = (0f32, 0f32, 0, 0);
    for rep in replays {
        let mut held = 1;
        for w in rep.windows(2) {
            let (a, b) = (w[0], w[1]);
            if a.0 == b.0 {
                held += 1;
                continue;
            }
            let frames = std::mem::replace(&mut held, 1);
            // the same shot, not started over
            if a.1 != tracking || b.1 != tracking || b.2 < a.2 || eye_move(a.5, b.5) > SCRIPTED_CUT {
                continue;
            }
            hits += (b.3 != a.3) as usize;
            moved = moved.max(eye_move(a.5, b.5) / frames as f32);
            let turn = angle(a.4, b.4) / frames as f32;
            if turn > most {
                (most, at) = (turn, b.0);
            }
        }
    }
    (most, moved, hits, at)
}

/// In asked replays tracking on 0x8 (after three △), the aim never turns more than `MAX_TURN` (the eye never moves
/// more than `MAX_MOVE`) in one drawn frame
/// within the shot, across hits too. 0x8 is the tracking camera that turns toward the last hitter. 0x6 and 0x15 read no
/// role frames, so a hit doesn't move them (measured: 0x6 never turns, 0x15 turns at most 0.05° a frame).
#[test]
fn tracking_cameras_turn_smoothly_across_hits() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let replays = drawn(vec![6, 1], 3, 2, 60 * 60 * 3);
    let (most, moved, hits, at) = worst(&replays, 0x8);
    eprintln!("tracking 0x8: {} replays, {hits} hits, most turn {most:.2}° a frame (tick {at}), eye {moved:.3} m", replays.len());
    assert!(moved < MAX_MOVE, "tracking 0x8's eye moves {moved:.2} m in one frame");
    assert!(hits >= 3, "tracking 0x8: only {hits} hits seen under it");
    assert!(most < MAX_TURN, "tracking 0x8 turns {most:.2}° in one frame at tick {at}");
}

/// Prints the aim's yaw a frame across the first hits under 0x8 (the journal's frame sheet).
#[test]
#[ignore]
fn sheet() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let replays = drawn(vec![6, 1], 3, 2, 60 * 60 * 3);
    for d in replays[0].iter().filter(|d| d.1 == 0x8 && (346..=378).contains(&d.0)) {
        eprintln!("tick {} hits {} yaw {:.2}°", d.0, d.3, d.4[0].atan2(d.4[2]).to_degrees());
    }
}
