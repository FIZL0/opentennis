//! K14: the post-point cut-away dissolves in and out as the original's does: when the shot of the player who decided
//! the point takes over, and when the next serve cuts back to the court, the outgoing picture stays on screen and
//! fades out over [`TICKS`] ticks (about a quarter of a second) on top of the incoming one. A plain blend: no blur, no
//! zoom, no dip to black. The score panel fades with the court (`panel`), the score pop-up with the shot (`popups`).
//!
//! The outgoing picture is an image of its own ([`Rig`]) that a full-screen quad lays over the scene
//! (`hst_base::dissolve`): the outgoing picture's last frame, held. Through the post-point phase a pass copies each
//! frame of the scene into the image, and stops at the cut. Out of the court that is the court's last frame before the
//! shot took over (B1063: a still picture, so the shown player's reaction doesn't start on the court as it fades);
//! back to the court it is the shot's, as the original's is (by the serve the player shown has gone to his spot, so
//! the shot can't be drawn on). Only a frame that drew that pass is held: with none yet, or with the shot gone before
//! the dissolve into it ended, the cut is plain (B965).
//! That frame stays whole for [`HOLD`] ticks before it fades (B963), as the original's does, so the next point's
//! set-up starts out of sight.
//!
//! Presentation only: nothing here writes the match, its random numbers or its timing.

use bevy::camera::visibility::{NoFrustumCulling, RenderLayers};
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat};

use super::cutaway::Director;
use super::{Game, Phase};
use crate::Orbit;
use crate::dissolve::DissolveMaterial;

/// Ticks the outgoing picture takes to fade out: the original's dissolves run about 14 frames.
pub(super) const TICKS: u32 = 14;

/// B1063: ticks the court's last frame stays on screen whole out of the court: through the tick the shot is picked, on
/// which the player's reaction starts while the court still shows; the camera changes on the next.
const PICK_HOLD: u32 = 1;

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
        .add_systems(FixedUpdate, step.after(super::replay_camera::step))
        .add_systems(Update, draw.after(super::camera));
}

/// The dissolve's state, stepped with the match's ticks.
#[derive(Resource, Default)]
pub(super) struct Dissolve {
    /// A cut-away was on screen last tick.
    was_on: bool,
    /// A cut-away was picked last tick (on screen, or taking the view next tick).
    was_picked: bool,
    /// The last tick was the post-point phase's.
    was_post: bool,
    /// The copying pass is on: the post-point phase (the court or a shot on screen), with no dissolve under way.
    keep: bool,
    /// A frame has drawn the copying pass since the pass came on or the last cut: there is a frame to hold (set by
    /// `draw`, not by the tick that wants it, which a second tick can follow before any frame draws).
    kept: bool,
    run: Option<Run>,
}

/// A dissolve under way: the outgoing picture's last frame, held, fading out.
struct Run {
    /// Ticks since the cut (0 on its tick).
    k: u32,
    /// Ticks the outgoing picture stays whole before it fades ([`HOLD`] back to the court, [`PICK_HOLD`] out of it).
    hold: u32,
    /// It dissolves back into the court (else out of it).
    to_court: bool,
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

/// After the cut-away's step: a cut into or out of a shot starts a dissolve; one under way steps on.
fn step(g: Res<Game>, d: Res<Director>, mut dis: ResMut<Dissolve>) {
    let dis = &mut *dis;
    let on = d.on_screen();
    let picked = d.showing();
    let (was, was_post) = dis.begin(on, g.phase == Phase::Post);
    let was_picked = std::mem::replace(&mut dis.was_picked, picked);
    if g.instant.replaying {
        dis.run = None;
        dis.replay_tick(on, g.phase == Phase::Post);
        return;
    }
    if let Some(r) = &mut dis.run {
        r.k += 1;
        if r.k >= r.hold + TICKS {
            dis.run = None;
        }
    }
    dis.cut(picked && !was_picked, on, was, was_post, g.phase == Phase::Post, g.phase == Phase::Serve);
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
    /// and a held frame on screen is gone (the rest of the cut is plain).
    fn picture_lost(&mut self) {
        self.kept = false;
        self.run = None;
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

    /// After the run under way has stepped: a cut into or out of a shot starts a dissolve (out of the court from the tick
    /// the shot is `picked`); then the copying pass's want.
    #[allow(clippy::too_many_arguments)]
    fn cut(&mut self, picked: bool, on: bool, was: bool, was_post: bool, post: bool, serve: bool) {
        if ((was && !on) || (was_post && !post)) && self.run.as_ref().is_some_and(|r| !r.to_court) {
            // the shot (or the post-point phase) ended before the court had faded out under it: the old court stops
            // with it (a plain cut back)
            self.run = None;
        }
        if picked && !was && post {
            // out of the court: its last frame before the shot was picked, copied while it showed in the post-point phase
            // (B1063: held, so the players' reactions, which start on the pick's tick, don't show on it; none kept: a
            // plain cut)
            if std::mem::take(&mut self.kept) {
                self.run = Some(Run { k: 0, hold: PICK_HOLD, to_court: false });
            }
        } else if was && was_post && serve && self.run.is_none() {
            // back to the court from the serve's first tick: the shot may still show it, but the player it shows has gone
            // to his spot, so the frame held is the post-point phase's last (none kept: a plain cut)
            if std::mem::take(&mut self.kept) {
                self.run = Some(Run { k: 0, hold: HOLD, to_court: true });
            }
        }
        self.keep = post && self.run.is_none();
        if !self.keep && self.run.is_none() {
            // the pass is off with nothing held: what the picture holds is stale
            self.kept = false;
        }
    }
}

/// The outgoing picture, the pass copying the scene into it and the composite.
#[derive(Resource)]
struct Rig {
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
    world.insert_resource(Rig { keep, composite, picture, material, quads, scene });
}

/// Each frame, after the match camera: the copying pass on through the post-point phase; in a dissolve the composite
/// at its weight. While the loading screen draws everything (`mode.rs` `warm`) they all draw, the composite at weight 0, so
/// their pipelines compile behind the cover.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut dis: ResMut<Dissolve>,
    rig: Option<ResMut<Rig>>,
    time: Res<Time<Fixed>>,
    loading: Query<&crate::mode::Loading>,
    main: Query<&Camera, (With<Orbit>, Without<RigCam>)>,
    mut cams: Query<&mut Camera, With<RigCam>>,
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
    let shown = main.is_some() && (warming || dis.run.is_some() || dis.was_on || dis.keep);
    // B1025a: the copying pass was on through the last frame, so a frame has rendered it
    let copied = cams.get(rig.keep).is_ok_and(|c| c.is_active);
    let on = [
        (rig.keep, warming || dis.keep),
        (rig.composite, warming || dis.run.is_some()),
    ];
    for (e, want) in on {
        if let Ok(mut c) = cams.get_mut(e)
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
    let Some(main) = main.filter(|_| shown) else { return };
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
}

#[cfg(test)]
mod replay_tests;

#[cfg(test)]
mod court_out_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn running(k: u32, to_court: bool) -> Dissolve {
        Dissolve { run: Some(Run { k, hold: 0, to_court }), ..default() }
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
        let back = |k: u32| Dissolve { run: Some(Run { k, hold: HOLD, to_court: true }), ..default() };
        for k in 0..HOLD {
            assert_eq!(back(k).court_share(0.0), 0.0, "court shows {k} ticks into the hold");
            assert_eq!(back(k).shot_share(0.99), 1.0, "shot fades {k} ticks into the hold");
        }
        assert_eq!(back(HOLD).court_share(0.0), 0.0);
        assert!((back(HOLD).court_share(1.0) - 1.0 / TICKS as f32).abs() < 1e-6);
        assert!((back(HOLD + TICKS - 1).court_share(1.0) - 1.0).abs() < 1e-6);
        // out of the court there is no hold past the pick's tick: the shot starts to show on the camera change
        assert!(running(0, false).court_share(0.5) < 1.0);
    }

    /// One tick of the dissolve's state as `step` runs it (the run under way not stepped).
    fn tick(d: &mut Dissolve, on: bool, post: bool, serve: bool) {
        tick_picked(d, on, on, post, serve);
    }

    /// [`tick`] with the shot picked (`picked`) apart from on screen.
    fn tick_picked(d: &mut Dissolve, picked: bool, on: bool, post: bool, serve: bool) {
        let (was, was_post) = d.begin(on, post);
        let was_picked = std::mem::replace(&mut d.was_picked, picked);
        d.cut(picked && !was_picked, on, was, was_post, post, serve);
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
        assert!(d.run.as_ref().is_some_and(|r| r.to_court), "no held frame");
    }

    /// B965: a close-up that ends while the court still fades out under it (skipped early) leaves no court behind: the
    /// dissolve stops at the cut back, which is plain (nothing of the shot was copied).
    #[test]
    fn close_up_cut_short_cuts_back_plainly() {
        let mut d = Dissolve::default();
        tick(&mut d, false, true, false);
        d.copy_drawn();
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
        assert!(d.run.as_ref().is_some_and(|r| r.to_court), "no held frame");
        // made anew during the hold: the cut back goes on plain
        d.picture_lost();
        assert!(d.run.is_none(), "kept showing a picture that holds nothing");
        // the court's frame held out of the court goes too
        let mut d = running(3, false);
        d.picture_lost();
        assert!(d.run.is_none(), "kept showing a court picture that holds nothing");
    }

    /// B1063: out of the court the held frame is the court's last, copied while it showed in the post-point phase: the
    /// pass is on from the phase's first tick, not only once the shot shows, and with no frame drawn yet the cut is
    /// plain (no live court instead). The pass is off outside the phase, and a copy from before it isn't held.
    #[test]
    fn out_of_the_court_holds_its_last_frame() {
        let mut d = Dissolve::default();
        tick(&mut d, false, false, false);
        assert!(!d.keep, "copies the rally");
        tick(&mut d, false, true, false);
        assert!(d.keep, "the court isn't copied through the post-point phase");
        d.copy_drawn();
        // the shot is picked (the reactions start) a tick before it takes the view: the copy stops there and the held
        // court covers the screen through that tick, then fades as the shot shows
        tick_picked(&mut d, true, false, true, false);
        assert!(d.run.as_ref().is_some_and(|r| !r.to_court), "no held court on the pick's tick");
        assert!(!d.keep && !d.kept, "the held court is copied over during its fade");
        assert_eq!(d.court_share(0.99), 1.0, "the live court with the reactions shows on the pick's tick");
        d.run.as_mut().unwrap().k += 1; // as `step` steps it
        tick_picked(&mut d, true, true, true, false);
        assert!(d.run.as_ref().is_some_and(|r| !r.to_court && r.k == 1), "the camera change started the dissolve over");
        assert!(d.court_share(0.5) < 1.0, "the shot doesn't show from the camera change");
        // no copy drawn before the cut: plain
        let mut d = Dissolve::default();
        tick(&mut d, false, true, false);
        tick(&mut d, true, true, false);
        assert!(d.run.is_none(), "faded a court no copy drew");
        // a copy from a rally's frames (the pass off since) isn't held
        let mut d = Dissolve::default();
        d.copy_drawn();
        tick(&mut d, false, false, false);
        tick(&mut d, true, true, false);
        assert!(d.run.is_none(), "held a stale frame");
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
