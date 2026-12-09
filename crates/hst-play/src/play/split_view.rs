//! B633/M146: split screen for humans on both teams on one machine (singles, or doubles with a human or two a side;
//! never online, not in the original look). B658: a half whose team has two humans shows the doubles zoom
//! (`Follow::aim_team`, both in the picture). Every match starts on the normal shared camera; the first human's
//! Select (the lowest seat's, 1P's when 1P plays; only theirs) switches the split
//! on and off in live play, and the choice isn't kept (user 2026-10-21). Split, each half
//! shows the original's alternate camera (`alt_camera`) low behind that team's human, so everyone plays from behind
//! themselves. Side by side on a wide window (1P's team left; the Split Screen setting can stack them instead),
//! stacked on a tall one (1P's team on top). Shown on the plain match view (serve, rally, B650 the umpire's
//! call and pop-ups after the point, as the one-human alternate camera stays through them, and the change of ends,
//! each half gliding into its own shot): the intro, cut-aways and replays show the one picture as before. B661: from the match point's end (the
//! game-set-match call, the celebration, the result) the split is dropped for the one full-screen picture.
//!
//! Each human's stick and d-pad turn with their own half's picture as they're read, before the tick's pads are
//! recorded (`tick_input`), so instant replays and the tick hash replay what was played.
//!
//! Presentation only: the match camera (`Game::cam`) and this machine's own (`own_camera`) step as before and nothing
//! in play reads these views; the main camera takes the first half's view after `camera` has placed it, so the
//! billboards and the eye-hiding passes that follow the main camera follow that half. B634: the second half's
//! camera is the second view (`twin_view`): the camera-facing quads get copies turned to it, drawn there only, and
//! the crowd's and the eye-hiding culls keep what either half needs.

use bevy::camera::Viewport;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use hst_sim::alt_cam::{self, Follow};
use hst_sim::camera::View;

use super::own_camera::{self, OwnCam};
use super::{Game, Pads, Phase, controls};
use crate::twin_view::{self, SecondEye};
use crate::Orbit;

pub fn plugin(app: &mut App) {
    app.add_plugins(crate::twin_view::plugin);
    app.init_resource::<Split>()
        .init_resource::<StickTurn>()
        .init_resource::<TeamCams>()
        .init_resource::<Personal>()
        .add_systems(Update, (press.run_if(|w: &World| !super::front_end::paused(w) && !super::intro::running(w)), split.after(super::camera).before(super::draw)))
        // as `own_camera::step`: on the scene the tick starts from
        .add_systems(FixedUpdate, (step, step_teams).chain().after(super::control).before(super::simulate));
}

/// B659: how the picture is split now: 0 not, 1 side by side, 2 stacked (the score panel shows each team's side at
/// the top of its half, `panel`; the umpire's calls go over the whole window, `popups`).
static HALVES: AtomicU8 = AtomicU8::new(0);

/// The Split Screen setting: halves stacked (Horizontal) on a wide window instead of side by side (Vertical, the
/// default). A tall window always stacks them.
pub static STACKED: AtomicBool = AtomicBool::new(false);

/// The split's orientation while the picture is split (`true` side by side, `false` stacked); team 0's half first.
pub(super) fn split_shown() -> Option<bool> {
    match HALVES.load(Ordering::Relaxed) {
        0 => None,
        k => Some(k == 1),
    }
}

/// The bottom half's camera.
#[derive(Component)]
struct SplitCam;

#[derive(Resource, Default)]
struct Split {
    cam: Option<Entity>,
    /// The main camera's field of view `both` last wrote and the 4:3 picture's half-height tangent it came from: a
    /// camera that doesn't rewrite its fov every frame leaves the written one, which mustn't be refitted again.
    wrote: Option<(f32, f32)>,
}

/// Live play or the post-point call (B650) on the plain match view, the remaster's own look.
fn plain_play(w: &World) -> bool {
    let Some(g) = w.get_resource::<Game>() else { return false };
    g.players.len() >= 2
        && matches!(g.phase, Phase::Serve | Phase::Rally | Phase::Post | Phase::ChangeEnds(_))
        && !w.get_resource::<crate::graphics::Graphics>().is_some_and(|gr| gr.original)
        && !super::intro::running(w)
        && !super::instant_replay::playing(w)
        && !w.get_resource::<super::cutaway::Director>().is_some_and(|d| d.showing())
        && w.get_resource::<OwnCam>().is_none_or(|o| o.plain_view())
}

pub(super) fn split(w: &mut World) {
    let aspect = w.query_filtered::<&Window, With<PrimaryWindow>>().single(w).ok().map_or(1.0, crate::play::widescreen::scene_aspect);
    // chosen, the split stays through everything (user 2026-10-21: cutting back to one picture looks bad); the
    // halves follow their humans in live play and both show the one picture otherwise (intro, calls, replays)
    let on = w.get_resource::<Personal>().is_some_and(|p| p.showing) && w.contains_resource::<Game>();
    let own = on && plain_play(w) && w.get_resource::<TeamCams>().is_some_and(|t| t.0.len() == 2);
    let wide = aspect >= 1.0 && !STACKED.load(Ordering::Relaxed);
    HALVES.store(if !on { 0 } else if wide { 1 } else { 2 }, Ordering::Relaxed);
    let mut state = w.remove_resource::<Split>().unwrap_or_default();
    if own {
        // 1P's team left (or on top), the other right (or below)
        place(w, &mut state, aspect, wide, [0, 1]);
    } else if on {
        both(w, &mut state, aspect, wide);
    } else {
        // (also after a mode's teardown dropped `Split` mid-split: the main camera still has its split layers)
        let split = w.query_filtered::<&RenderLayers, With<Orbit>>().single(w).is_ok_and(|l| *l == top_layers());
        if state.cam.is_none() && !split {
            w.insert_resource(state);
            return;
        }
        if let Some(e) = state.cam.take() {
            w.despawn(e);
        }
        let mut q = w.query_filtered::<(Entity, &mut Camera, Option<&RenderLayers>), With<Orbit>>();
        if let Ok((e, mut cam, layers)) = q.single_mut(w) {
            cam.viewport = None;
            if layers == Some(&top_layers()) {
                w.entity_mut(e).remove::<RenderLayers>();
            }
        }
        w.insert_resource(SecondEye(None));
    }
    w.insert_resource(state);
}

/// The main camera's picture size (physical px).
fn target(w: &mut World) -> Option<UVec2> {
    let mut q = w.query_filtered::<&Camera, With<Orbit>>();
    q.single(w).ok()?.physical_target_size()
}

/// Puts the main camera (`Orbit`) and the second one at the halves' eyes, each with its vertical field of view and
/// its part of the picture (position, size; physical px); `aspect` is a half's width over height.
fn show(w: &mut World, state: &mut Split, eyes: [(Transform, f32); 2], views: [(UVec2, UVec2); 2], aspect: f32) {
    let cam = *state.cam.get_or_insert_with(|| {
        w.spawn((
            SplitCam,
            Camera3d::default(),
            // the main camera clears the whole picture first (`hud_gamma` leaves a camera that clears nothing as it is)
            // B636: and it writes its half as drawn: Bevy blends a later camera's picture onto the target by its alpha,
            // and the players' draws leave alpha under 1 (their texels' A), which showed what lay beneath through them
            Camera {
                order: 2,
                clear_color: ClearColorConfig::None,
                output_mode: bevy::camera::CameraOutputMode::Write { blend_state: Some(bevy::render::render_resource::BlendState::REPLACE), clear_color: ClearColorConfig::None },
                // the multisampled texture still holds the main camera's samples (nothing runs between them), so no
                // full-screen copy of its resolved picture back into it first: a phone's GPU pays most for such a pass
                msaa_writeback: bevy::camera::MsaaWriteback::Off,
                ..default()
            },
            bevy::core_pipeline::tonemapping::Tonemapping::Linear, // P143: 0.19's None (0.20's None also drops dither and the clamp)
            Projection::Perspective(PerspectiveProjection { far: 20_000.0, ..default() }),
            Transform::default(),
            RenderLayers::from_layers(&[0, twin_view::BOTTOM]),
            // the sun's shadow maps the main camera drew just before (`twin_view::shared_cascades`)
            bevy::pbr::ReusesShadowMaps,
        ))
        .id()
    });
    let set = |(eye, fov): (Transform, f32), (at, size): (UVec2, UVec2), tf: &mut Transform, proj: &mut Projection, cam: &mut Camera| {
        *tf = eye;
        if let Projection::Perspective(p) = proj {
            p.fov = fov;
            p.near = 0.1;
        }
        let v = Some(Viewport { physical_position: at, physical_size: size.max(UVec2::ONE), ..default() });
        if cam.viewport.as_ref().map(|v| (v.physical_position, v.physical_size)) != v.as_ref().map(|v| (v.physical_position, v.physical_size)) {
            cam.viewport = v;
        }
    };
    let mut q = w.query_filtered::<(Entity, &mut Transform, &mut Projection, &mut Camera, Option<&RenderLayers>), With<Orbit>>();
    let Ok((main_e, mut tf, mut proj, mut main, layers)) = q.single_mut(w) else { return };
    let relayer = layers != Some(&top_layers());
    set(eyes[0], views[0], &mut tf, &mut proj, &mut main);
    if relayer {
        w.entity_mut(main_e).insert(top_layers());
    }
    let mut q = w.query_filtered::<(&mut Transform, &mut Projection, &mut Camera), With<SplitCam>>();
    let mut second = None;
    if let Ok((mut tf, mut proj, mut c)) = q.get_mut(w, cam) {
        set(eyes[1], views[1], &mut tf, &mut proj, &mut c);
        if let Projection::Perspective(p) = &mut *proj {
            // the billboards size themselves by this half's picture
            p.aspect_ratio = aspect;
            second = Some((cam, *tf, p.clone()));
        }
    }
    w.insert_resource(SecondEye(second));
}

/// M146: the personal split's state.
#[derive(Resource, Default)]
pub(super) struct Personal {
    /// Chosen (1P's Select).
    on: bool,
    /// A Select press waiting for the next tick.
    press: bool,
    /// It plays (chosen, and the match can have it).
    showing: bool,
    /// B1067: who is human, by seat, last tick (none before the match's first).
    seats: Option<[bool; 4]>,
}

/// Each team's half (team 0's first) while split: the alternate camera behind that team's human (or B658 the doubles
/// zoom on its two), as a match with one human shows it (`alt_camera`), the rally ticks so far and the ball the shots look at (the live one, held
/// where the rally left it once the point is over, as `alt_camera`'s).
/// B658: and the share of the 4:3 picture's width a half shows (`split` sets it; a doubles zoom fits its humans in it).
// ponytail: no glide on switching and no see-through fade per half (the fade's materials are shared by both views)
#[derive(Resource, Default)]
struct TeamCams(Vec<Half>, u32, [f32; 3], f32);

struct Half {
    /// The humans it follows and their end (−z when near).
    humans: Vec<usize>,
    near: bool,
    follow: Follow,
    /// The view shown last tick and this tick.
    prev: View,
    now: View,
    /// The change of ends' move into this half's shot: its start view and pivot (`change_ends::start`).
    move_in: Option<(View, [f32; 3])>,
}

/// M146: per seat (1P..4P), whether the stick and d-pad turn round as they're read (`tick_input`).
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub(super) struct StickTurn(pub(super) [bool; 4]);

/// Every match starts on the shared camera and the choice isn't kept (user 2026-10-21); `HST_SPLIT2=on`: split from
/// the start (shots, `tools/bench.sh`), `HST_SPLIT2=stacked`: the same with the halves stacked (T30: a `--play` run
/// skips the menu, so the Split Screen setting is never applied there).
fn start_on() -> bool {
    let v = std::env::var("HST_SPLIT2");
    if v.as_deref() == Ok("stacked") {
        STACKED.store(true, Ordering::Relaxed);
    }
    let on = v.as_deref().is_ok_and(|v| v == "on" || v == "stacked");
    if on {
        info!("split view on from the start ({})", if STACKED.load(Ordering::Relaxed) { "stacked" } else { "side by side" });
    }
    on
}

/// The split can play: humans on both teams on this device (B658: any count), not online, the remaster's own look.
pub(super) fn eligible(g: &Game, pads: &Pads, online: bool, original: bool) -> bool {
    let n = g.players.len();
    let humans = |team: usize| (0..n).filter(|&i| i & 1 == team && pads.slot_of(i, n).is_some()).count();
    !online && !original && n >= 2 && humans(0) >= 1 && humans(1) >= 1
}

/// Latches the first human's Select (their keyboard or pad) for the next tick.
fn press(
    p: Option<ResMut<Personal>>,
    pads: Option<Res<Pads>>,
    keys: Res<ButtonInput<KeyCode>>,
    bind: Option<Res<controls::Bindings>>,
    held: Option<Res<controls::PadSlots>>,
    gamepads: Query<&Gamepad>,
    g: Option<Res<Game>>,
) {
    let (Some(mut p), Some(pads), Some(bind), Some(held), Some(g)) = (p, pads, bind, held, g) else { return };
    let Some(slot) = super::alt_camera::first_seat(&g, &pads) else { return };
    let key = held.keys() == Some(slot) && bind.key_just_pressed(&keys, controls::Action::Camera);
    let pad = held.0[slot].and_then(|e| gamepads.get(e).ok()).is_some_and(|g| bind.pad_just_pressed(g, controls::Action::Camera));
    p.press |= key || pad;
}

/// Switches on Select in live play (the serve or the rally, nothing else on screen) and sets which sticks turn: those whose own picture looks from the other end than the one their stick follows
/// in play (`own_camera::flipped`, the shared camera's).
fn step(
    p: Option<ResMut<Personal>>,
    g: Option<Res<Game>>,
    pads: Option<Res<Pads>>,
    np: Option<Res<super::netplay::Netplay>>,
    d: Option<Res<super::cutaway::Director>>,
    gr: Option<Res<crate::graphics::Graphics>>,
    mut turn: ResMut<StickTurn>,
) {
    let (Some(mut p), Some(g), Some(pads)) = (p, g, pads) else { return };
    let press = std::mem::take(&mut p.press);
    if g.is_added() {
        p.on = start_on();
        p.seats = None;
    }
    // B1067: a player joining or leaving mid-match drops the split for the shared camera, as at the match's start
    let n = g.players.len();
    let seats = std::array::from_fn(|s| (0..n).any(|i| pads.slot_of(i, n) == Some(s)));
    if p.seats.is_some_and(|was| was != seats) && p.on {
        info!("split view off: the players changed");
        p.on = false;
    }
    p.seats = Some(seats);
    // B661: from the match point's end (the game-set-match call, the celebration, the result) the one full picture;
    // the next match starts on the shared camera, as every match does
    if g.score.match_over {
        p.on = false;
    }
    if !eligible(&g, &pads, np.is_some(), gr.is_some_and(|gr| gr.original)) {
        p.showing = false;
        *turn = StickTurn::default();
        return;
    }
    let live = matches!(g.phase, Phase::Serve | Phase::Rally) && !d.is_some_and(|d| d.showing()) && !g.instant.replaying;
    if press && live {
        p.on = !p.on;
        info!("split view {}", if p.on { "on" } else { "off" });
    }
    p.showing = p.on;
    if !p.on {
        *turn = StickTurn::default();
        return;
    }
    let mut t = StickTurn::default();
    for i in 0..n {
        if let Some(s) = pads.slot_of(i, n) {
            t.0[s] = (g.players[i].end < 0.0) != own_camera::flipped(&g, i);
        }
    }
    if *turn != t {
        *turn = t;
    }
}

/// Steps each team's alternate camera on the scene the tick starts from, while split.
fn step_teams(g: Option<Res<Game>>, p: Option<Res<Personal>>, pads: Option<Res<Pads>>, d: Option<Res<super::cutaway::Director>>, mut t: ResMut<TeamCams>) {
    let (Some(g), Some(pads), Some(d)) = (g, pads, d) else { return };
    if !p.is_some_and(|p| p.showing) {
        t.0.clear();
        return;
    }
    let n = g.players.len();
    t.1 = if g.phase == Phase::Rally { t.1 + 1 } else { 0 };
    // B669: the change of ends' move aims at the next point already (the ball in the server's hand, nothing struck),
    // so the serve carries on from it without a jump
    let changing = matches!(g.phase, Phase::ChangeEnds(_));
    let shots = if changing { 0 } else { g.shots.max(0) as u32 };
    let play = alt_cam::Play::new(shots, (g.phase == Phase::Rally).then_some(t.1));
    if matches!(g.phase, Phase::Serve | Phase::Rally) || changing || t.0.is_empty() {
        t.2 = g.flight.ball.pos;
    }
    let ball = t.2;
    // where the ball in flight lands next, as the smash marker steps it on (`smash_marker::receivers`)
    // ponytail: stepped afresh each tick (up to PATH_MAX frames of flight); cache it per shot if it ever shows
    let land = (g.phase == Phase::Rally && g.flight.in_play && !g.flight.rolling).then(|| {
        let mut f = g.flight;
        let bounces = f.bounces;
        (0..super::PATH_MAX).find_map(|_| {
            f.step(&g.shot, &super::COURTS[g.court]);
            (f.bounces > bounces).then_some(f.ball.pos)
        })
    }).flatten();
    let width = if t.3 > 0.0 { t.3 } else { 1.0 };
    for team in 0..2 {
        // the team's humans (eligible: every team has one or two)
        let humans: Vec<usize> = (0..n).filter(|&i| i & 1 == team && pads.slot_of(i, n).is_some()).collect();
        let Some(&first) = humans.first() else { return };
        let spots: Vec<_> = humans.iter().map(|&i| g.players[i].pos).collect();
        let near = g.players[first].end > 0.0;
        // a new shot for new humans or end (the change of ends) or a new point: cut straight to it
        let fresh = t.0.get(team).is_none_or(|h| (&h.humans, h.near) != (&humans, near)) || g.cam_cut;
        if fresh {
            let mut follow = Follow::new(&d.shots, n == 4);
            let now = follow.step_team(&spots, near, ball, land, play, width);
            let h = Half { humans, near, follow, prev: now, now, move_in: None };
            if team < t.0.len() { t.0[team] = h } else { t.0.push(h) }
        } else {
            let h = &mut t.0[team];
            h.prev = h.now;
            h.now = h.follow.step_team(&spots, near, ball, land, play, width);
        }
        // the change of ends glides each half from behind the new end into its own shot, as the one picture's move
        // glides into the match camera's
        let h = &mut t.0[team];
        if let Phase::ChangeEnds(n) = g.phase {
            let (from, pivot) = *h.move_in.get_or_insert_with(|| super::change_ends::start(&g, &h.now, Some(&d), h.prev));
            h.now = super::change_ends::at(&from, &h.now, pivot, n);
        } else {
            h.move_in = None;
        }
    }
}

/// Each half's aspect (width over height) and its part of the picture (position, size; physical px).
fn halves(target: UVec2, aspect: f32, wide: bool) -> (f32, [(UVec2, UVec2); 2]) {
    if wide {
        let x = target.x / 2;
        (aspect / 2.0, [(UVec2::ZERO, UVec2::new(x, target.y)), (UVec2::new(x, 0), UVec2::new(target.x - x, target.y))])
    } else {
        let y = target.y / 2;
        (aspect * 2.0, [(UVec2::ZERO, UVec2::new(target.x, y)), (UVec2::new(0, y), UVec2::new(target.x, target.y - y))])
    }
}

/// The one picture the main camera was given this frame, whole in both halves (the 4:3 picture fitted to each, as
/// the full window fits it).
fn both(w: &mut World, state: &mut Split, aspect: f32, wide: bool) {
    let Some(target) = target(w) else { return };
    let (half, views) = halves(target, aspect, wide);
    let mut q = w.query_filtered::<(&Transform, &Projection), With<Orbit>>();
    let Ok((tf, Projection::Perspective(p))) = q.single(w) else { return };
    let tan = match state.wrote {
        Some((fov, tan)) if fov == p.fov => tan,
        _ => (p.fov / 2.0).tan() / super::SHOWN_ASPECT.max(1.0 / aspect),
    };
    let fov = 2.0 * (tan * super::SHOWN_ASPECT.max(1.0 / half)).atan();
    let tf = *tf;
    state.wrote = Some((fov, tan));
    show(w, state, [(tf, fov); 2], views, half);
}

/// Shows team `order[0]`'s own camera on the first half (left, or top) and `order[1]`'s on the second.
fn place(w: &mut World, state: &mut Split, aspect: f32, wide: bool, order: [usize; 2]) {
    let a = w.resource::<Time<Fixed>>().overstep_fraction();
    let Some(target) = target(w) else { return };
    let (half, views) = halves(target, aspect, wide);
    state.wrote = None;
    // B658: the 4:3 picture's height shows, so this much of its width
    let width = (half * super::SHOWN_ASPECT).min(1.0);
    if w.resource::<TeamCams>().3 != width {
        w.resource_mut::<TeamCams>().3 = width;
    }
    let t = w.resource::<TeamCams>();
    let eye = |i: usize| {
        let (v0, v) = (t.0[i].prev, t.0[i].now);
        let mix = |x: [f32; 3], y: [f32; 3]| Vec3::from(x).lerp(Vec3::from(y), a).to_array();
        let (eye, pitch, yaw) = super::orbit_from(mix(v0.eye, v.eye), mix(v0.rot[2], v.rot[2]));
        let fov = v0.fov + (v.fov - v0.fov) * a;
        // the game's 4:3 picture's height: a half is near square, so fitting its width would show everyone small
        let fov = 2.0 * (fov.tan() * super::SHOWN_ASPECT).atan();
        (Transform::from_translation(eye).with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0)), fov)
    };
    let eyes = order.map(eye);
    show(w, state, eyes, views, half);
}

/// The main camera's layers while split: the scene's and its own billboards' (`twin_view::TOP`).
fn top_layers() -> RenderLayers {
    RenderLayers::from_layers(&[0, twin_view::TOP])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// M146: 2P singles with the split on: each player's camera looks from behind them, the stick of the one
    /// the shared camera has at the far end turns, and the match plays exactly as without it (skipped without the
    /// ISO).
    #[test]
    fn each_human_has_their_own_camera() {
        use super::super::*;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let app = |split: bool| match_app(split, true, [true, true, false, false]);
        let (mut a, mut b) = (app(true), app(false));
        // after the match's first tick, which starts it on the shared camera
        a.world_mut().run_schedule(FixedUpdate);
        b.world_mut().run_schedule(FixedUpdate);
        a.world_mut().resource_mut::<super::Personal>().on = true;
        let state = |app: &App| {
            let g = app.world().resource::<Game>();
            (g.cam.view, g.flight.ball.pos, g.players.iter().map(|p| p.pos).collect::<Vec<_>>(), app.world().resource::<tick_input::TickPads>().now())
        };
        for tick in 0..300 {
            a.world_mut().run_schedule(FixedUpdate);
            b.world_mut().run_schedule(FixedUpdate);
            assert!(state(&a) == state(&b), "tick {tick}: the match changed");
            let w = a.world();
            let (g, p) = (w.resource::<Game>(), w.resource::<super::TeamCams>());
            assert!(w.resource::<super::Personal>().showing);
            assert_eq!(p.0.len(), 2);
            for i in 0..2 {
                let z = g.players[i].pos[2];
                let eye = p.0[i].now.eye;
                assert!(eye[2] * z > 0.0 && eye[2].abs() > z.abs(), "tick {tick}: player {i}'s eye {eye:?}, at z {z}");
                // turned when its own picture's end isn't the shared camera's
                let shared = g.cam.view.eye[2] * z > 0.0;
                assert_eq!(w.resource::<super::StickTurn>().0[i], !shared, "tick {tick}: player {i}'s stick");
            }
            assert_eq!(w.resource::<super::StickTurn>().0.iter().filter(|t| **t).count(), 1);
        }
    }

    /// A match app (singles: both human, doubles: all CPUs), this module's plugin added or not.
    fn match_app(split: bool, singles: bool, seats: [bool; 4]) -> App {
        match_app_with(split, singles, seats, false)
    }

    /// `match_app`, with the alternate camera's plugin too or not.
    fn match_app_with(split: bool, singles: bool, seats: [bool; 4], alt: bool) -> App {
        use super::super::*;
        use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles, chars: if singles { vec![6, 1] } else { vec![6, 1, 2, 3] }, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(Pads { slots: default(), connected: 0, seats: Some(seats), autoplay: false });
        app.init_resource::<tick_input::TickPads>().init_resource::<ButtonInput<KeyCode>>();
        app.world_mut().spawn((crate::GameSpace, Transform::default(), Visibility::default()));
        app.add_plugins((cutaway::plugin, change_ends::plugin, own_camera::plugin, tick_input::plugin));
        if split {
            app.add_plugins(super::plugin);
        }
        if alt {
            app.init_asset::<crate::gs::GsMaterial>();
            app.add_plugins(alt_camera::plugin);
        }
        app.add_systems(Startup, setup);
        let time = |mut g: ResMut<Game>| g.match_stats.tick();
        app.add_systems(FixedUpdate, (remember, control, simulate, time, motions, character::tick, played_out, held_ball).chain());
        app.update();
        app
    }

    /// B650: split, the halves keep their own cameras through the umpire's call after a point or fault (the post-point
    /// phase), and only the change of ends goes back to the one picture (skipped without the ISO).
    #[test]
    fn halves_stay_through_the_call() {
        use super::super::*;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut a = match_app(true, true, [true, true, false, false]);
        a.world_mut().run_schedule(FixedUpdate);
        a.world_mut().resource_mut::<super::Personal>().on = true;
        for _ in 0..30 {
            a.world_mut().run_schedule(FixedUpdate);
        }
        assert!(super::plain_play(a.world()), "serve");
        let held = a.world().resource::<super::TeamCams>().2;
        a.world_mut().resource_mut::<Game>().phase = Phase::Post;
        assert!(super::plain_play(a.world()), "the call");
        // the shots keep looking where the point ended
        a.world_mut().resource_mut::<Game>().flight.ball.pos[1] += 5.0;
        a.world_mut().run_system_cached(super::step_teams).unwrap();
        assert_eq!(a.world().resource::<super::TeamCams>().2, held);
        assert_eq!(a.world().resource::<super::TeamCams>().0.len(), 2);
        a.world_mut().resource_mut::<Game>().phase = Phase::ChangeEnds(0);
        assert!(super::plain_play(a.world()), "the change of ends");
        // each half glides into its own shot from behind its own end
        a.world_mut().resource_mut::<Game>().phase = Phase::ChangeEnds(40);
        a.world_mut().run_system_cached(super::step_teams).unwrap();
        let t = a.world().resource::<super::TeamCams>();
        assert!(t.0.iter().all(|h| h.move_in.is_some()), "the move runs");
        assert_ne!(t.0[0].move_in.unwrap().1, t.0[1].move_in.unwrap().1, "each half's own pivot");
    }

    /// B661: split, the match point's end (the game-set-match call and the celebration) goes back to the one full
    /// picture, and the next match starts on it (skipped without the ISO).
    #[test]
    fn match_end_is_one_picture() {
        use super::super::*;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut a = match_app(true, true, [true, true, false, false]);
        a.world_mut().run_schedule(FixedUpdate);
        a.world_mut().resource_mut::<super::Personal>().on = true;
        for _ in 0..30 {
            a.world_mut().run_schedule(FixedUpdate);
        }
        assert!(a.world().resource::<super::Personal>().showing, "split in play");
        {
            let mut g = a.world_mut().resource_mut::<Game>();
            g.phase = Phase::Post;
            g.score.match_over = true;
        }
        a.world_mut().run_system_cached(super::step).unwrap();
        a.world_mut().run_system_cached(super::step_teams).unwrap();
        let w = a.world();
        assert!(!w.resource::<super::Personal>().showing && !w.resource::<super::Personal>().on, "the match call");
        assert!(w.resource::<super::TeamCams>().0.is_empty());
        assert_eq!(*w.resource::<super::StickTurn>(), super::StickTurn::default());
    }

    /// B658: 1P, 2P and 3P (two humans on the first team, one on the other) split too: the first team's half is the
    /// doubles zoom, its eye behind both its humans with both in the picture, and the match plays as without it
    /// (skipped without the ISO).
    #[test]
    fn a_team_of_two_humans_shares_its_half() {
        use super::super::*;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let seats = [true, true, true, false];
        let (mut a, mut b) = (match_app(true, false, seats), match_app(false, false, seats));
        a.world_mut().run_schedule(FixedUpdate);
        b.world_mut().run_schedule(FixedUpdate);
        a.world_mut().resource_mut::<super::Personal>().on = true;
        let state = |app: &App| {
            let g = app.world().resource::<Game>();
            (g.cam.view, g.flight.ball.pos, g.players.iter().map(|p| p.pos).collect::<Vec<_>>())
        };
        for tick in 0..300 {
            a.world_mut().run_schedule(FixedUpdate);
            b.world_mut().run_schedule(FixedUpdate);
            assert!(state(&a) == state(&b), "tick {tick}: the match changed");
            let w = a.world();
            let (g, t) = (w.resource::<Game>(), w.resource::<super::TeamCams>());
            assert!(w.resource::<super::Personal>().showing);
            // 1P plays player 0, 2P player 2 (both the first team), 3P player 1
            assert_eq!((&t.0[0].humans[..], &t.0[1].humans[..]), (&[0, 2][..], &[1][..]));
            for i in [0, 2] {
                let v = t.0[0].now;
                let p = g.players[i].pos;
                let [x, _, z] = v.local([p[0], p[1] + 1.0, p[2]]);
                assert!(z > 0.0 && x.abs() < z * v.fov.tan(), "tick {tick}: player {i} at {p:?} out of the picture ({x}, {z})");
                assert!(v.eye[2] * p[2] > 0.0 && v.eye[2].abs() > p[2].abs(), "tick {tick}: eye {:?} not behind player {i}", v.eye);
            }
        }
    }

    /// B637: in doubles with a human on each team (1P and 3P), split on, each half's camera looks from behind that
    /// team's human, and the match plays as without it (skipped without the ISO).
    #[test]
    fn each_team_has_its_own_camera() {
        use super::super::*;
        if !hst_data::fixture::has_iso() {
            return;
        }
        // 1P plays player 0 (the first team), 3P player 1 (the other)
        let humans = [true, false, true, false];
        let (mut a, mut b) = (match_app(true, false, humans), match_app(false, false, humans));
        a.world_mut().run_schedule(FixedUpdate);
        b.world_mut().run_schedule(FixedUpdate);
        a.world_mut().resource_mut::<super::Personal>().on = true;
        let state = |app: &App| {
            let g = app.world().resource::<Game>();
            (g.cam.view, g.flight.ball.pos, g.players.iter().map(|p| p.pos).collect::<Vec<_>>())
        };
        for tick in 0..300 {
            a.world_mut().run_schedule(FixedUpdate);
            b.world_mut().run_schedule(FixedUpdate);
            assert!(state(&a) == state(&b), "tick {tick}: the match changed");
            let w = a.world();
            let (g, t) = (w.resource::<Game>(), w.resource::<super::TeamCams>());
            assert_eq!(g.players.len(), 4);
            assert!(w.resource::<super::Personal>().showing);
            for team in 0..2 {
                // the team's human: 1P is player 0, 3P player 1
                let (h, z) = (&t.0[team], g.players[team].pos[2]);
                assert_eq!(h.humans, [team]);
                let eye = h.now.eye;
                assert!(eye[2] * z > 0.0 && eye[2].abs() > z.abs(), "tick {tick}: team {team}'s eye {eye:?}, its human at z {z}");
            }
        }
    }

    /// B1067: 1P on the alternate camera against the computer, and a 2P joins mid-match: the alternate camera and any
    /// split go, the shared camera is back, and Select splits from there with each half behind its own human
    /// (skipped without the ISO).
    #[test]
    fn a_player_joining_drops_the_alternate_camera() {
        use super::super::*;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut a = match_app_with(true, true, [true, false, false, false], true);
        a.world_mut().run_schedule(FixedUpdate);
        a.world_mut().resource_mut::<alt_camera::AltCamera>().select();
        for _ in 0..40 {
            a.world_mut().run_schedule(FixedUpdate);
        }
        let shown = |a: &App| {
            let w = a.world();
            own_camera::shown(w.resource::<Game>(), w.get_resource::<OwnCam>()).1
        };
        assert!(a.world().resource::<alt_camera::AltCamera>().chosen(), "the alternate camera is on");
        assert_ne!(shown(&a), a.world().resource::<Game>().cam.view, "the alternate camera shows");
        // 2P joins (the drop-in's seats taking effect)
        a.world_mut().resource_mut::<Pads>().seats = Some([true, true, false, false]);
        a.world_mut().run_schedule(FixedUpdate);
        let w = a.world();
        assert!(!w.resource::<alt_camera::AltCamera>().chosen(), "the alternate camera is off");
        assert!(w.get_resource::<OwnCam>().is_none_or(|o| o.alt.is_none()), "no alternate view left behind");
        assert_eq!(shown(&a), a.world().resource::<Game>().cam.view, "the shared camera shows");
        assert!(!a.world().resource::<super::Personal>().showing, "no split");
        // Select splits, each half behind its own human
        a.world_mut().resource_mut::<super::Personal>().press = true;
        let mut checked = 0;
        for tick in 0..60 {
            a.world_mut().run_schedule(FixedUpdate);
            let w = a.world();
            if !matches!(w.resource::<Game>().phase, Phase::Serve | Phase::Rally) {
                continue;
            }
            checked += 1;
            assert!(w.resource::<super::Personal>().showing, "tick {tick}: split");
            assert!(super::plain_play(w), "tick {tick}: each half shows its own camera");
            let (g, t) = (w.resource::<Game>(), w.resource::<super::TeamCams>());
            assert_eq!(t.0.len(), 2);
            for i in 0..2 {
                let (z, eye) = (g.players[i].pos[2], t.0[i].now.eye);
                assert!(eye[2] * z > 0.0 && eye[2].abs() > z.abs(), "tick {tick}: player {i}'s eye {eye:?}, at z {z}");
            }
        }
        assert!(checked > 30, "only {checked} ticks of live play");
    }

    /// B1067: split, and 2P hands their seat back mid-match: the split goes and the shared camera is back (skipped
    /// without the ISO).
    #[test]
    fn a_player_leaving_drops_the_split() {
        use super::super::*;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut a = match_app_with(true, true, [true, true, false, false], true);
        a.world_mut().run_schedule(FixedUpdate);
        a.world_mut().resource_mut::<super::Personal>().on = true;
        for _ in 0..10 {
            a.world_mut().run_schedule(FixedUpdate);
        }
        assert!(a.world().resource::<super::Personal>().showing);
        a.world_mut().resource_mut::<Pads>().seats = Some([true, false, false, false]);
        a.world_mut().run_schedule(FixedUpdate);
        let w = a.world();
        assert!(!w.resource::<super::Personal>().showing && !w.resource::<super::Personal>().on, "no split");
        assert!(!w.resource::<alt_camera::AltCamera>().chosen(), "and no alternate camera");
        assert!(w.get_resource::<OwnCam>().is_none_or(|o| o.alt.is_none()));
    }
}
