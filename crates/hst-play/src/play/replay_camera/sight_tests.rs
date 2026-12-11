//! B1062: a replay eye that can't see the play on a court mod gives way; a disc court picks as before.

use super::super::super::*;
use super::super::ReplayCamera;
use super::super::hold_tests::app_of;
use super::{Blind, ReplaySight};

/// A quad from `a` to `c` through `b` and `a + c − b`.
fn quad(a: Vec3, b: Vec3, c: Vec3) -> [[Vec3; 3]; 2] {
    let d = a + c - b;
    [[a, b, c], [a, c, d]]
}

/// A TV studio's shell: a floor 60 m square (its ground plan) and a wall across it at z = 20, 10 m tall (up −y).
fn studio() -> ReplaySight {
    let floor = quad(
        Vec3::new(-30.0, 0.0, -30.0),
        Vec3::new(30.0, 0.0, -30.0),
        Vec3::new(30.0, 0.0, 30.0),
    );
    let wall = quad(
        Vec3::new(-30.0, 0.0, 20.0),
        Vec3::new(30.0, 0.0, 20.0),
        Vec3::new(30.0, -10.0, 20.0),
    );
    ReplaySight::new(floor.into_iter().chain(wall).collect())
}

/// An eye behind the wall can't see a ball in front of it; one in front can. A ball on the floor or a player's feet on
/// it don't count as blocked by the floor itself.
#[test]
fn an_eye_behind_scenery_is_blind() {
    let s = studio();
    let ball = Vec3::new(1.0, -1.0, 5.0);
    let feet = [Vec3::new(3.0, 0.0, -12.0), Vec3::new(-3.0, 0.0, 12.0)];
    assert_eq!(
        s.blind(Vec3::new(3.0, -1.5, 25.0), ball, &feet),
        Some(Blind::Ball)
    );
    assert_eq!(s.blind(Vec3::new(3.0, -1.5, 15.0), ball, &feet), None);
    assert_eq!(
        s.blind(Vec3::new(3.0, -1.5, 15.0), Vec3::new(1.0, 0.0, 5.0), &feet),
        None,
        "the floor under the ball"
    );
    // above the wall's top the ball shows again
    assert_eq!(s.blind(Vec3::new(0.0, -20.0, 25.0), ball, &feet), None);
}

/// A ball the eye sees with both players hidden still loses the view.
#[test]
fn an_eye_that_sees_no_player_is_blind() {
    let s = studio();
    let feet = [Vec3::new(3.0, 0.0, -12.0), Vec3::new(-3.0, 0.0, -10.0)];
    let eye = Vec3::new(0.0, -1.0, 25.0);
    assert_eq!(
        s.blind(eye, Vec3::new(0.0, -1.0, 22.0), &feet),
        Some(Blind::Players)
    );
    assert_eq!(
        s.blind(
            eye,
            Vec3::new(0.0, -1.0, 22.0),
            &[feet[0], Vec3::new(0.0, 0.0, 23.0)]
        ),
        None,
        "one player in sight"
    );
}

/// An eye out past the court's ground plan stands in the void, whatever it looks at.
#[test]
fn an_eye_past_the_scenery_is_blind() {
    let s = studio();
    let ball = Vec3::new(0.0, -1.0, 0.0);
    for eye in [
        Vec3::new(0.0, -2.0, 31.0),
        Vec3::new(-40.0, -2.0, 0.0),
        Vec3::new(0.0, -2.0, -45.0),
    ] {
        assert_eq!(s.blind(eye, ball, &[]), Some(Blind::Outside), "eye {eye}");
    }
}

/// The match camera's eyes pass, even out past the scenery, and the plan reaches out to them on their side only.
#[test]
fn the_match_cameras_eyes_pass() {
    let mut s = studio();
    let ball = Vec3::new(0.0, -1.0, 0.0);
    let eye = Vec3::new(0.0, -12.0, -40.0);
    assert_eq!(s.blind(eye, ball, &[]), Some(Blind::Outside));
    s.match_eye(eye);
    assert_eq!(s.blind(eye, ball, &[]), None);
    assert_eq!(
        s.blind(Vec3::new(2.0, -8.0, -38.0), ball, &[]),
        None,
        "within the plan reached out"
    );
    assert_eq!(
        s.blind(Vec3::new(0.0, -2.0, 31.0), ball, &[]),
        Some(Blind::Outside),
        "the far side"
    );
}

/// A disc court has no triangles: nothing is ever blind.
#[test]
fn a_disc_court_sees_everything() {
    let s = ReplaySight::default();
    assert_eq!(
        s.blind(Vec3::new(0.0, -2.0, 99.0), Vec3::ZERO, &[Vec3::ZERO]),
        None
    );
}

/// What a bot match's forced replays showed: each replay frame's shot (0 = the match camera) and eye, and the match's
/// generators and ball at the end.
fn replays(sight: Option<ReplaySight>, frames: usize) -> (Vec<(u8, [f32; 3])>, String) {
    let mut app = app_of(vec![6, 1]);
    match sight {
        Some(s) => app.world_mut().insert_resource(s),
        None => drop(app.world_mut().remove_resource::<ReplaySight>()),
    }
    let mut shown = vec![];
    for _ in 0..frames {
        app.update();
        let w = app.world_mut();
        let mut g = w.resource_mut::<Game>();
        if !g.instant.replaying
            && g.phase == Phase::Post
            && g.instant.decision.allowed
            && g.instant.shown == 0
        {
            g.instant.decision.replay = true;
        }
        let g = w.resource::<Game>();
        if g.instant.replaying {
            let rc = w.resource::<ReplayCamera>();
            shown.push((rc.shot.as_ref().map_or(0, |s| s.number), g.cam.view.eye));
        }
    }
    let g = app.world().resource::<Game>();
    (
        shown,
        format!("{:?} {:?} {:?}", g.rng, g.flight.ball.pos, g.score),
    )
}

/// On a disc court the sight check changes nothing; with a wall in the way, every replay view it lets through sees
/// the play (or is the match camera's own), some pick was turned down, and the match itself runs the same: same
/// generators, same ball, same score.
#[test]
fn blind_picks_give_way_and_the_match_runs_the_same() {
    if !hst_data::fixture::has_iso() {
        return;
    }
    let frames = 60 * 60 * 2;
    let (plain, end) = replays(None, frames);
    assert!(plain.len() > 600, "only {} replay frames", plain.len());
    assert_eq!(
        replays(Some(ReplaySight::default()), frames),
        (plain.clone(), end.clone()),
        "a disc court's replays changed"
    );
    let behind = plain.iter().filter(|(n, e)| *n != 0 && e[2] > 20.0).count();
    assert!(behind > 0, "no replay eye behind z = 20 to turn down");
    let (walled, walled_end) = replays(Some(studio()), frames);
    assert_eq!(walled_end, end, "the sight check moved the match");
    // a shot never opens behind the wall, and a running one that drifts behind it gives way within HIDDEN_FRAMES
    let (mut run, mut last) = (0, 0);
    for (i, &(n, e)) in walled.iter().enumerate() {
        let behind = n != 0 && e[2] > 20.0;
        assert!(
            !(behind && n != last),
            "replay frame {i}: shot {n:#x} opens behind the wall at {e:?}"
        );
        run = if behind { run + 1 } else { 0 };
        assert!(
            run < super::HIDDEN_FRAMES,
            "replay frame {i}: shot {n:#x} behind the wall {run} frames"
        );
        last = n;
    }
    assert_ne!(walled, plain, "no pick turned down");
}

/// A view looking along `forward` from `eye` (game space, up −y), with horizontal half-angle `fov`.
fn looking(eye: Vec3, forward: Vec3, fov: f32) -> hst_sim::camera::View {
    let f = forward.normalize();
    let right = Vec3::NEG_Y.cross(f).normalize();
    let down = f.cross(right);
    hst_sim::camera::View {
        rot: [right.to_array(), down.to_array(), f.to_array()],
        eye: eye.to_array(),
        fov,
    }
}

/// B1135: a clear sight line isn't enough: a shot whose frame holds neither the ball nor any player (a tracking shot
/// swung off the play) is blind too; one that frames a player's feet or chest but not the ball still sees the play.
#[test]
fn a_view_that_frames_no_play_is_blind() {
    let s = studio();
    let ball = Vec3::new(1.0, -1.0, 5.0);
    let feet = [Vec3::new(3.0, 0.0, -12.0), Vec3::new(-3.0, 0.0, 12.0)];
    let eye = Vec3::new(-7.0, -4.0, -7.0);
    let at = |p: Vec3| looking(eye, p - eye, 0.3);
    assert_eq!(s.blind_view(&at(ball), ball, &feet), None);
    // off to the side of everything: the sight lines are clear, the frame is empty
    let away = at(Vec3::new(-20.0, -1.0, 25.0));
    assert_eq!(s.blind(eye, ball, &feet), None);
    assert_eq!(s.blind_view(&away, ball, &feet), Some(Blind::Frame));
    // straight away from the play: everything is behind the lens
    let back = looking(eye, Vec3::new(-1.0, 0.0, -1.0), 1.2);
    assert_eq!(s.blind_view(&back, ball, &feet), Some(Blind::Frame));
    // a player's chest alone in frame
    assert_eq!(s.blind_view(&at(feet[1] - Vec3::Y), ball, &feet), None);
    // the frame is 4:3: just above it, a player on the centre line doesn't count
    let high = looking(eye, (feet[1] - eye).normalize() + Vec3::NEG_Y * 0.35, 0.3);
    assert_eq!(s.blind_view(&high, feet[1] + Vec3::X * 50.0, &[feet[1]]), Some(Blind::Frame));
    // scenery still comes first, and a disc court checks nothing
    let behind = Vec3::new(3.0, -1.5, 25.0);
    let walled = looking(behind, ball - behind, 0.3);
    assert_eq!(s.blind_view(&walled, ball, &feet), Some(Blind::Ball));
    assert_eq!(ReplaySight::default().blind_view(&away, ball, &feet), None);
}
