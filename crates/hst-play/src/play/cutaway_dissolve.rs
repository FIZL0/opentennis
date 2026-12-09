//! K14: the post-point cut-away dissolves in and out as the original's does: when the shot of the player who decided
//! the point takes over, and when the next serve cuts back to the court, the outgoing picture stays on screen and
//! fades out over [`TICKS`] ticks (about a quarter of a second) on top of the incoming one. A plain blend: no blur, no
//! zoom, no dip to black. The score panel fades with the court (`panel`), the score pop-up with the shot (`popups`).
//!
//! The outgoing picture is an image of its own ([`Rig`]) that a full-screen quad lays over the scene
//! (`hst_base::dissolve`). Out of the court a second camera draws it, from a copy of the match camera stepped on as
//! the match steps it (the one shown moves on to the cut-away), so the court keeps moving under the incoming shot.
//! Back to the court it is the shot's last frame, held, as the original's is: while a shot is on screen a pass copies
//! each frame of the scene into the image, and stops at the cut (by the serve the player shown has gone to his spot,
//! so the shot can't be drawn on). Only a frame that drew that pass is held: with none yet, or with the shot gone
//! before the dissolve into it ended, the cut back is plain (B965).
//! That frame stays whole for [`HOLD`] ticks before it fades (B963), as the original's does, so the next point's
//! set-up starts out of sight.
//!
//! Presentation only: nothing here writes the match, its random numbers or its timing.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};
use hst_sim::camera::{Camera as MatchCamera, Scene, View};

use super::cutaway::{self, Director};
use super::own_camera::{self, OwnCam};
use super::{Game, Phase, SHOWN_ASPECT};
use crate::Orbit;
use crate::dissolve::DissolveMaterial;

/// Ticks the outgoing picture takes to fade out: the original's dissolves run about 14 frames.
pub(super) const TICKS: u32 = 14;

/// B963: ticks the shot's last frame stays on screen whole after the serve takes over, before it starts to fade: the
/// original's picture stands still through the serve's first two ticks (`point_in` frames 5–9; its score panel is
/// two of its five slide-in steps in on the dissolve's first frame), so the next point's set-up starts out of sight
/// and the markers and the panel come on faded with the court.
pub(super) const HOLD: u32 = 2;

/// The composite quad's render layer and the copying pass's (clear of the scene's, the menus', the split view's,
/// `shadow::EYE_HIDDEN` and `hud_gamma`'s).
const COMPOSITE: usize = 26;
const KEEP: usize = 25;

pub fn plugin(app: &mut App) {
    // the composite renders through the base app's `MaterialPlugin` (`main.rs`); headless tests only hold it
    if !app.world().contains_resource::<Assets<DissolveMaterial>>() {
        app.init_asset::<DissolveMaterial>();
    }
    app.init_resource::<Dissolve>()
        .add_systems(PostStartup, setup)
        .add_systems(FixedUpdate, (before_cut.after(super::simulate).before(cutaway::step), step.after(super::replay_camera::step)))
        .add_systems(Update, draw.after(super::camera));
}

/// The dissolve's state, stepped with the match's ticks.
#[derive(Resource, Default)]
pub(super) struct Dissolve {
    /// The match camera as this tick's step left it and its view the tick before, until a cut-away takes its view.
    court: Option<(MatchCamera, View)>,
    /// The views the picture showed the last two ticks, when they weren't the match camera's (this machine's own or
    /// the alternate camera's): the dissolve out of the court holds them.
    own: Option<(View, View)>,
    /// A cut-away was on screen last tick.
    was_on: bool,
    /// The last tick was the post-point phase's.
    was_post: bool,
    /// The copying pass is on: a shot on screen through the post-point phase, with no dissolve under way.
    keep: bool,
    /// A frame has drawn the copying pass since the last cut into a shot: there is a frame of it to hold (set by `draw`,
    /// not by the tick that wants it, which a second tick can follow before any frame draws).
    kept: bool,
    run: Option<Run>,
}

/// A dissolve under way.
struct Run {
    /// What the outgoing picture shows.
    from: Source,
    /// Ticks since the cut (0 on its tick).
    k: u32,
    /// Ticks the outgoing picture stays whole before it fades ([`HOLD`] back to the court, else 0).
    hold: u32,
    /// It dissolves back into the court (else out of it).
    to_court: bool,
}

enum Source {
    /// The court, drawn on: its views last tick and this tick, stepped on by the match camera's copy (`None`: held).
    Court { cam: Option<Box<MatchCamera>>, prev: View, now: View },
    /// The shot's last frame, held.
    Held,
}

impl Run {
    /// The incoming picture's share of the screen at `a` of the way from the last tick to this one.
    fn share(&self, a: f32) -> f32 {
        ((self.k as f32 + a - self.hold as f32) / TICKS as f32).clamp(0.0, 1.0)
    }
}

impl Dissolve {
    /// How much of the court's picture shows at `a` of the way from the last tick to this one (1 without a dissolve):
    /// the court's own overlays (the score panel) fade with it.
    pub(super) fn court_share(&self, a: f32) -> f32 {
        match &self.run {
            Some(r) if r.to_court => r.share(a),
            Some(r) => 1.0 - r.share(a),
            None => 1.0,
        }
    }

    /// How much of the cut-away's shot shows (1 without a dissolve): its overlays (the score pop-up) fade with it.
    pub(super) fn shot_share(&self, a: f32) -> f32 {
        if self.run.is_some() { 1.0 - self.court_share(a) } else { 1.0 }
    }
}

/// [`Dissolve::court_share`] for the overlays' systems (1 outside a match).
pub(super) fn court_share(d: Option<&Dissolve>, time: Option<&Time<Fixed>>) -> f32 {
    d.map_or(1.0, |d| d.court_share(time.map_or(1.0, |t| t.overstep_fraction())))
}

/// [`Dissolve::shot_share`] for the overlays' systems (1 outside a match).
pub(super) fn shot_share(d: Option<&Dissolve>, time: Option<&Time<Fixed>>) -> f32 {
    d.map_or(1.0, |d| d.shot_share(time.map_or(1.0, |t| t.overstep_fraction())))
}

/// After the match's step, before the cut-away's: the match camera as it stands, until a cut-away takes its view.
fn before_cut(g: Res<Game>, d: Res<Director>, own: Option<Res<OwnCam>>, mut dis: ResMut<Dissolve>) {
    if d.on_screen() {
        return;
    }
    dis.court = Some((g.cam, g.prev_view));
    let shown = own_camera::shown(&g, own.as_deref());
    dis.own = (shown != (g.prev_view, g.cam.view)).then_some(shown);
}

/// After the cut-away's step: a cut into or out of a shot starts a dissolve; one under way steps its court on.
fn step(g: Res<Game>, d: Res<Director>, mut dis: ResMut<Dissolve>) {
    let dis = &mut *dis;
    let on = d.on_screen();
    let (was, was_post) = dis.begin(on, g.phase == Phase::Post);
    if g.instant.replaying {
        dis.run = None;
        dis.replay_tick(on, g.phase == Phase::Post);
        return;
    }
    if let Some(r) = &mut dis.run {
        r.k += 1;
        if r.k >= r.hold + TICKS {
            dis.run = None;
        } else if let Source::Court { cam, prev, now } = &mut r.from {
            let next = match cam {
                Some(c) => {
                    let players: Vec<_> = g.players.iter().map(|p| p.pos).collect();
                    c.step(&Scene { players: &players, ball: g.flight.ball.pos });
                    c.view
                }
                None => *now,
            };
            *prev = std::mem::replace(now, next);
        }
    }
    dis.cut(on, was, was_post, g.phase == Phase::Post, g.phase == Phase::Serve);
}

impl Dissolve {
    /// A tick's start, after the cut-away's step: whether a shot was on screen and the post-point phase ran last tick.
    fn begin(&mut self, on: bool, post: bool) -> (bool, bool) {
        let was = std::mem::replace(&mut self.was_on, on);
        let was_post = std::mem::replace(&mut self.was_post, post);
        self.keep = false;
        (was, was_post)
    }

    /// A frame has drawn the copying pass: the picture holds the shot's frame, to hold at the cut back.
    fn copy_drawn(&mut self) {
        self.kept = true;
    }

    /// B967: the picture was made anew (resized with the screen or the render scale) and holds nothing: no frame to hold,
    /// and a held frame on screen is gone (the rest of the cut back is plain).
    fn picture_lost(&mut self) {
        self.kept = false;
        if self.run.as_ref().is_some_and(|r| matches!(r.from, Source::Held)) {
            self.run = None;
        }
    }

    /// B1025a: a tick of an instant replay, which cuts plainly: a frame copied before it (the replay rewound the point)
    /// is dropped once no shot is on screen, and the replay's own post-point shot is copied, so the cut back at its end
    /// holds the replay's last frame, not the one the shot before the replay left in the picture.
    fn replay_tick(&mut self, on: bool, post: bool) {
        if !on {
            self.kept = false;
        }
        self.keep = on && post;
    }

    /// After the run under way has stepped: a cut into or out of a shot starts a dissolve; then the copying pass's want.
    fn cut(&mut self, on: bool, was: bool, was_post: bool, post: bool, serve: bool) {
        if ((was && !on) || (was_post && !post)) && self.run.as_ref().is_some_and(|r| !r.to_court) {
            // the shot (or the post-point phase) ended before the court had faded out under it: the old court stops
            // with it (a plain cut back)
            self.run = None;
        }
        if on && !was && post {
            // out of the court: its view this tick as the match camera had it before the shot took it
            let from = match (self.own, self.court) {
                (Some((prev, now)), _) => Source::Court { cam: None, prev, now },
                (None, Some((c, prev))) => Source::Court { cam: Some(Box::new(c)), prev, now: c.view },
                (None, None) => return,
            };
            self.run = Some(Run { from, k: 0, hold: 0, to_court: false });
            self.kept = false;
        } else if was && was_post && serve && self.run.is_none() {
            // back to the court from the serve's first tick: the shot may still show it, but the player it shows has gone
            // to his spot, so the frame held is the post-point phase's last (none kept: a plain cut)
            if std::mem::take(&mut self.kept) {
                self.run = Some(Run { from: Source::Held, k: 0, hold: HOLD, to_court: true });
            }
        }
        self.keep = on && post && self.run.is_none();
    }
}

/// The outgoing picture, the camera drawing the court into it, the pass copying the scene into it and the composite.
#[derive(Resource)]
struct Rig {
    source: Entity,
    keep: Entity,
    composite: Entity,
    picture: Handle<Image>,
    material: Handle<DissolveMaterial>,
    /// The composite's quad, the copying pass's and the scene image it reads (B967).
    quads: [Entity; 2],
    scene: Handle<Image>,
}

/// The rig's cameras.
#[derive(Component)]
struct RigCam;

fn setup(world: &mut World) {
    let Some(scene) = crate::hud_gamma::scene_image(world) else { return };
    // raw like the scene image (`hud_gamma`): the composite lays its encoded values over the scene's as they are; no
    // pixels on the CPU side (the GPU starts it cleared, P57)
    let picture = world.resource_mut::<Assets<Image>>().add(Image { data: None, copy_on_resize: false, ..Image::new_target_texture(1, 1, TextureFormat::Rgba8Unorm, None) });
    let quad = world.resource_mut::<Assets<Mesh>>().add(Rectangle::new(2.0, 2.0));
    let mut materials = world.resource_mut::<Assets<DissolveMaterial>>();
    let material = materials.add(DissolveMaterial { weight: Vec4::ZERO, picture: picture.clone() });
    let copy = materials.add(DissolveMaterial { weight: Vec4::ONE, picture: scene.clone() });
    let target = RenderTarget::Image(ImageRenderTarget { handle: picture.clone(), scale_factor: 1.0 });
    // as the scene cameras (`main.rs`, `hud_gamma::retarget`)
    let raw = (bevy::core_pipeline::tonemapping::Tonemapping::Linear, bevy::core_pipeline::tonemapping::DebandDither::Disabled);
    let source = world
        .spawn((
            RigCam,
            Camera3d::default(),
            // before the match camera (0), whose composite (1) shows its picture
            Camera { order: -1, is_active: false, ..default() },
            target.clone(),
            raw,
            Projection::Perspective(PerspectiveProjection { far: 20_000.0, ..default() }),
            Transform::default(),
        ))
        .id();
    // after the match camera: it copies the scene it drew (never on with the composite, which reads the copy)
    let keep = world
        .spawn((RigCam, Camera3d::default(), Camera { order: 1, is_active: false, ..default() }, target, raw, Msaa::Off, Transform::default(), RenderLayers::layer(KEEP), bevy::pbr::ReusesShadowMaps))
        .id();
    let composite = world
        .spawn((
            RigCam,
            Camera3d::default(),
            // over the match camera's picture, before the split view's (2) and the calls' (3): the calls go over both
            Camera { order: 1, is_active: false, clear_color: ClearColorConfig::None, ..default() },
            bevy::core_pipeline::tonemapping::Tonemapping::Linear,
            Transform::default(),
            RenderLayers::layer(COMPOSITE),
            // it draws one quad, no shadow of its own
            bevy::pbr::ReusesShadowMaps,
        ))
        .id();
    let quads = [(material.clone(), COMPOSITE), (copy, KEEP)].map(|(material, layer)| {
        world
            .spawn((
                Mesh3d(quad.clone()),
                MeshMaterial3d(material),
                Transform::default(),
                Visibility::default(),
                RenderLayers::layer(layer),
                NoFrustumCulling,
                bevy::light::NotShadowCaster,
                bevy::light::NotShadowReceiver,
            ))
            .id()
    });
    world.insert_resource(Rig { source, keep, composite, picture, material, quads, scene });
}

/// Each frame, after the match camera: the copying pass on while a shot is on screen; in a dissolve the composite at
/// its weight and, out of the court, the court's camera at its view (between the last two ticks', as the match
/// camera's). While the loading screen draws everything (`mode.rs` `warm`) they all draw, the composite at weight 0, so
/// their pipelines compile behind the cover.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut dis: ResMut<Dissolve>,
    rig: Option<ResMut<Rig>>,
    time: Res<Time<Fixed>>,
    window: Query<&Window>,
    loading: Query<&crate::mode::Loading>,
    main: Query<(&Camera, &Transform, &Msaa), (With<Orbit>, Without<RigCam>)>,
    mut cams: Query<(&mut Camera, &mut Transform, &mut Projection, &mut Msaa), With<RigCam>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<DissolveMaterial>>,
    mut image_events: MessageReader<AssetEvent<Image>>,
    mut quads: Query<&mut MeshMaterial3d<DissolveMaterial>>,
) {
    let Some(mut rig) = rig else { return };
    // B967: a resized image is a new texture, but a material goes on reading the one it was first bound to: the copying
    // pass would copy the scene image's old texture (the picture left holding an old frame). A new material binds the
    // new one.
    if image_events.read().filter(|e| matches!(e, AssetEvent::Modified { id } if *id == rig.scene.id())).count() > 0
        && let Ok(mut m) = quads.get_mut(rig.quads[1])
    {
        m.0 = materials.add(DissolveMaterial { weight: Vec4::ONE, picture: rig.scene.clone() });
    }
    let warming = loading.iter().any(|l| l.built);
    let main = main.single().ok().filter(|_| super::split_view::split_shown().is_none());
    let court = dis.run.as_ref().and_then(|r| match &r.from {
        Source::Court { prev, now, .. } => Some((*prev, *now)),
        Source::Held => None,
    });
    let shown = main.is_some() && (warming || dis.run.is_some() || dis.was_on);
    // B1025a: the copying pass was on through the last frame, so a frame has rendered it
    let copied = cams.get(rig.keep).is_ok_and(|(c, ..)| c.is_active);
    let on = [
        (rig.source, warming || court.is_some()),
        (rig.keep, warming || dis.keep),
        (rig.composite, warming || dis.run.is_some()),
    ];
    for (e, want) in on {
        if let Ok((mut c, ..)) = cams.get_mut(e)
            && c.is_active != (want && shown)
        {
            c.is_active = want && shown;
        }
    }
    // the copy the last frame rendered is in the picture, and this frame copies again (its render comes before any frame
    // the composite shows it in); B1025a: not the frame that turns the pass on, which may not render it yet (a phone
    // reported a black frame there)
    if dis.keep && shown && copied && !dis.kept {
        dis.copy_drawn();
    }
    let Some((main, main_tf, msaa)) = main.filter(|_| shown) else { return };
    let a = time.overstep_fraction();
    let weight = dis.run.as_ref().map_or(0.0, |r| 1.0 - r.share(a));
    if materials.get(&rig.material).is_some_and(|m| m.weight.x != weight) {
        materials.get_mut(&rig.material).expect("checked").weight.x = weight;
    }
    // the scene's size (the composite's picture fills it)
    if let Some(size) = main.physical_target_size()
        && images.get(&rig.picture).is_some_and(|i| i.size() != size)
    {
        images.get_mut(&rig.picture).expect("checked").resize(Extent3d { width: size.x.max(1), height: size.y.max(1), depth_or_array_layers: 1 });
        // B967: the composite reads the new picture (a new material, as the copy's above); it holds a frame once a later
        // frame's copy has drawn into it (this frame's may still read the scene image's old texture)
        dis.picture_lost();
        let weight = dis.run.as_ref().map_or(0.0, |r| 1.0 - r.share(a));
        rig.material = materials.add(DissolveMaterial { weight: Vec4::new(weight, 0.0, 0.0, 0.0), picture: rig.picture.clone() });
        if let Ok(mut m) = quads.get_mut(rig.quads[0]) {
            m.0 = rig.material.clone();
        }
    }
    let (clear, msaa) = (main.clear_color, *msaa);
    let Ok((mut c, mut tf, mut proj, mut m)) = cams.get_mut(rig.source) else { return };
    // the scene cameras' encoded clear colour (`hud_gamma::clear`)
    let same = match (&c.clear_color, &clear) {
        (ClearColorConfig::Custom(x), ClearColorConfig::Custom(y)) => x == y,
        (x, y) => std::mem::discriminant(x) == std::mem::discriminant(y),
    };
    if !same {
        c.clear_color = clear;
    }
    m.set_if_neq(msaa);
    let Some((prev, now)) = court else {
        *tf = *main_tf;
        return;
    };
    let mix = |x: [f32; 3], y: [f32; 3]| Vec3::from(x).lerp(Vec3::from(y), a).to_array();
    let (eye, pitch, yaw) = super::orbit_from(mix(prev.eye, now.eye), mix(prev.rot[2], now.rot[2]));
    let fov = prev.fov + (now.fov - prev.fov) * a;
    let rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
    *tf = Orbit { focus: eye - rot * Vec3::Z * 40.0, radius: 40.0, yaw, pitch }.transform();
    if let Projection::Perspective(p) = &mut *proj {
        // as the match camera's (`play::camera`)
        let aspect = window.single().map_or(4.0 / 3.0, crate::play::widescreen::scene_aspect);
        p.fov = 2.0 * (fov.tan() * SHOWN_ASPECT.max(1.0 / aspect)).atan();
        p.near = 0.1;
    }
}

#[cfg(test)]
mod replay_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> View {
        View { rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], eye: [0.0; 3], fov: 0.5 }
    }

    fn running(k: u32, to_court: bool) -> Dissolve {
        Dissolve { run: Some(Run { from: Source::Court { cam: None, prev: view(), now: view() }, k, hold: 0, to_court }), ..default() }
    }

    /// Parked (F66): with no dissolve resource the panel and the pop-ups show in full.
    #[test]
    fn parked_overlays_full() {
        assert_eq!(court_share(None, None), 1.0);
        assert_eq!(shot_share(None, None), 1.0);
    }

    /// The incoming shot takes over in even steps over the dissolve's ticks, from nothing on the cut's tick to all of
    /// the screen at the end of the last.
    #[test]
    fn share_runs_over_the_ticks() {
        let d = running(0, false);
        assert_eq!(d.court_share(0.0), 1.0);
        let r = d.run.as_ref().unwrap();
        assert!((r.share(1.0) - 1.0 / 14.0).abs() < 1e-6);
        let last = running(TICKS - 1, false);
        assert!((last.run.as_ref().unwrap().share(1.0) - 1.0).abs() < 1e-6);
        // halfway through each way: the court's share falls going out and rises coming back
        assert!(running(6, false).court_share(0.5) > running(7, false).court_share(0.0));
        assert!((running(7, false).court_share(0.0) - 0.5).abs() < 1e-6);
        assert!((running(6, true).court_share(1.0) - 0.5).abs() < 1e-6);
        assert!(running(3, true).court_share(0.0) < running(4, true).court_share(0.0));
    }

    /// B963: back to the court the shot's last frame covers the whole screen for the hold's ticks (the court and its
    /// panel and markers out of sight while the next point is set up), then fades out over the dissolve's ticks.
    #[test]
    fn back_to_court_holds_then_fades() {
        let back = |k: u32| Dissolve { run: Some(Run { from: Source::Held, k, hold: HOLD, to_court: true }), ..default() };
        for k in 0..HOLD {
            assert_eq!(back(k).court_share(0.0), 0.0, "court shows {k} ticks into the hold");
            assert_eq!(back(k).shot_share(0.99), 1.0, "shot fades {k} ticks into the hold");
        }
        assert_eq!(back(HOLD).court_share(0.0), 0.0);
        assert!((back(HOLD).court_share(1.0) - 1.0 / TICKS as f32).abs() < 1e-6);
        assert!((back(HOLD + TICKS - 1).court_share(1.0) - 1.0).abs() < 1e-6);
        // out of the court there is no hold: the shot starts to show on the cut's tick
        assert!(running(0, false).court_share(0.5) < 1.0);
    }

    /// One tick of the dissolve's state as `step` runs it (the run under way not stepped).
    fn tick(d: &mut Dissolve, on: bool, post: bool, serve: bool) {
        let (was, was_post) = d.begin(on, post);
        d.cut(on, was, was_post, post, serve);
    }

    /// B965: back to the court the held frame is one the copying pass drew. On the tick the pass is first wanted no
    /// frame has drawn it yet (two ticks can run before a frame): a serve then cuts plainly, as the picture still
    /// holds the court the dissolve into the shot drew.
    #[test]
    fn no_held_frame_without_a_drawn_copy() {
        // the dissolve into the shot ended on the post-point phase's last tick: the pass wanted, not drawn
        let mut d = Dissolve { was_on: true, was_post: true, keep: true, ..default() };
        tick(&mut d, true, false, true);
        assert!(d.run.is_none(), "held a frame no copy drew");
        // a frame drew the pass before the serve: that frame is held
        let mut d = Dissolve { was_on: true, was_post: true, keep: true, ..default() };
        d.copy_drawn();
        tick(&mut d, true, false, true);
        assert!(d.run.as_ref().is_some_and(|r| r.to_court && matches!(r.from, Source::Held)), "no held frame");
    }

    /// B965: a close-up that ends while the court still fades out under it (skipped early) leaves no court behind: the
    /// dissolve stops at the cut back, which is plain (nothing of the shot was copied).
    #[test]
    fn close_up_cut_short_cuts_back_plainly() {
        let mut d = Dissolve { own: Some((view(), view())), ..default() };
        tick(&mut d, true, true, false);
        assert!(d.run.as_ref().is_some_and(|r| !r.to_court), "no dissolve into the shot");
        tick(&mut d, true, true, false);
        // the serve's first tick still shows the shot (the old court no longer over it), the next the court
        tick(&mut d, true, false, true);
        assert!(d.run.is_none(), "the court before the close-up still fades out over the shot");
        tick(&mut d, false, false, true);
        assert!(d.run.is_none(), "the court before the close-up still fades out over the court");
        assert_eq!(d.court_share(0.5), 1.0);
    }

    /// B967: a picture made anew (the screen or the render scale changed) holds no frame of the shot: the cut back after
    /// it is plain unless a copy draws into it again, and a held frame already on screen stops there.
    #[test]
    fn remade_picture_holds_nothing() {
        let mut d = Dissolve { was_on: true, was_post: true, keep: true, ..default() };
        d.copy_drawn();
        d.picture_lost();
        tick(&mut d, true, false, true);
        assert!(d.run.is_none(), "held a frame from before the picture was made anew");
        // a copy drawn after it is held
        let mut d = Dissolve { was_on: true, was_post: true, keep: true, ..default() };
        d.picture_lost();
        d.copy_drawn();
        tick(&mut d, true, false, true);
        assert!(d.run.as_ref().is_some_and(|r| matches!(r.from, Source::Held)), "no held frame");
        // made anew during the hold: the cut back goes on plain
        d.picture_lost();
        assert!(d.run.is_none(), "kept showing a picture that holds nothing");
        // a dissolve out of the court redraws its picture every frame: it goes on
        let mut d = running(3, false);
        d.picture_lost();
        assert!(d.run.is_some());
    }

    /// Without a dissolve, or outside a match, the court's overlays show in full.
    #[test]
    fn court_shows_without_a_dissolve() {
        assert_eq!(Dissolve::default().court_share(0.3), 1.0);
        assert_eq!(court_share(None, None), 1.0);
        assert_eq!(court_share(Some(&running(0, true)), None), 1.0 / 14.0);
        assert_eq!(Dissolve::default().shot_share(0.3), 1.0);
        assert_eq!(shot_share(None, None), 1.0);
        assert!((running(7, true).shot_share(0.0) - 0.5).abs() < 1e-6);
        assert!(running(3, false).shot_share(0.0) < running(4, false).shot_share(0.0));
    }
}
