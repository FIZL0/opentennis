//! M7: the original's alternate match camera (`hst_sim::alt_cam`): low behind the one human, switched on and off with
//! the `camera` bind (Select) when exactly one human plays on this machine, gliding over 15 ticks each way, and fading
//! the human toward half transparency while their body hides the ball coming at them.
//!
//! B667: online the same, for the humans on this machine's own seats (`Lockstep::mine`): the other machines' players
//! don't count, and it steps only on a new tick (a rollback's re-run ticks don't step it again, as `own_camera`).
//!
//! B658: humans on one team only (doubles, two humans against the computers) switch the same way to the doubles zoom
//! (`Follow::aim_team`): the same shot and ball tracking, backed off to keep both of them in the picture; the first
//! human's Select (lowest seat) switches it, and nobody fades.
//!
//! Presentation only: the shared match camera (`Game::cam`, which the cut-aways and reaction voices read) keeps
//! stepping as before and nothing in play reads this one; the picture shows it through `own_camera::shown`. The
//! choice is kept (`camera.txt` in the per-user data folder, user 2026-10-23); with none saved yet a touch device
//! starts on this camera, anything else on the normal one. A match starting on it shows the intro on the normal one
//! and glides in once play is live, as Select does (B669). Select only switches in live play (`live`): a press
//! while the players can't move (the intro, post-point, cut-aways, change of ends, replays) is dropped.

use bevy::prelude::*;
use hst_sim::alt_cam::{self, Fade, Follow, GLIDE};
use hst_sim::camera::{Camera, Scene, View, swing};

use super::own_camera::{self, OwnCam};
use super::netplay::Netplay;
use super::{Figure, Game, Phase, Pads, controls};

/// Rally ticks the fade waits before it looks at the ball.
const SETTLE: u32 = 30;

#[derive(Resource, Default)]
pub(super) struct AltCamera {
    /// The alternate camera is chosen.
    on: bool,
    /// The humans it follows and their end, and the shot following them (made at the first tick it shows).
    follow: Option<(Vec<usize>, bool, Follow)>,
    /// A switch's glide: ticks left and the view it started from.
    glide: Option<(u32, View)>,
    /// After switching off: a freshly reset match camera, shown until the shared one cuts to the next point.
    normal: Option<Camera>,
    /// The view shown last tick.
    last: Option<View>,
    fade: Fade,
    /// Rally ticks so far.
    rally: u32,
    /// Last tick's phase was the serve's.
    serving: bool,
    /// A Select press waiting for the next tick.
    press: bool,
    /// B669: the camera chosen at the match's start, switched to (gliding, as a press) once play is live.
    start_on: bool,
    /// The ball the shot looks at: the live one, held where the rally left it once the point is over (B628).
    held: [f32; 3],
    /// The change of ends' move into the shot: its start view and pivot (`change_ends::start`).
    move_in: Option<(View, [f32; 3])>,
    /// B667: online, the newest tick it stepped (the lockstep's pad log length).
    tick: usize,
    /// B1067: the humans playing on this machine last tick (none before the match's first).
    locals: Option<Vec<usize>>,
}

impl AltCamera {
    /// The human's alpha this tick (1 when not faded).
    pub(super) fn alpha(&self) -> f32 {
        self.fade.alpha()
    }

    /// B1067: the alternate camera (or the doubles zoom) is chosen (tests).
    #[cfg(test)]
    pub(super) fn chosen(&self) -> bool {
        self.on
    }

    /// A Select press for the next tick (tests).
    #[cfg(test)]
    pub(super) fn select(&mut self) {
        self.press = true;
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<AltCamera>()
        .add_systems(Update, (press.run_if(|w: &World| !super::front_end::paused(w) && !super::intro::running(w)), fade, hide_eyes))
        // after every system that writes the shared camera's view this tick, as `own_camera::plain`
        .add_systems(
            FixedUpdate,
            step.after(super::simulate)
                .after(super::cutaway::step)
                .after(super::replay_camera::step)
                .after(super::change_ends::step)
                .after(super::start_effects),
        );
}

/// B667: the humans playing on this machine, by player number: online only those on its own seats.
fn locals(g: &Game, pads: &Pads, np: Option<&Netplay>) -> Vec<usize> {
    let n = g.players.len();
    (0..n).filter(|&i| pads.slot_of(i, n).is_some_and(|s| np.is_none_or(|np| np.lock.mine.contains(&s)))).collect()
}

/// The one human playing on this machine, if exactly one does.
pub(super) fn human(g: &Game, pads: &Pads, np: Option<&Netplay>) -> Option<usize> {
    match locals(g, pads, np)[..] {
        [i] => Some(i),
        _ => None,
    }
}

/// B658: the humans playing on this machine when they're all on one team (one human included), by player number.
pub(super) fn team(g: &Game, pads: &Pads, np: Option<&Netplay>) -> Option<Vec<usize>> {
    let humans = locals(g, pads, np);
    let &first = humans.first()?;
    humans.iter().all(|&i| i & 1 == first & 1).then_some(humans)
}

/// B658: the seat whose Select switches the camera: the lowest seat a human plays from.
pub(super) fn first_seat(g: &Game, pads: &Pads) -> Option<usize> {
    let n = g.players.len();
    (0..n).filter_map(|i| pads.slot_of(i, n)).min()
}

/// B658: Select switches a camera here: the alternate one or the doubles zoom (humans on one team), or the split
/// (humans on both, `split_view`).
pub(super) fn offered(g: &Game, pads: &Pads, np: Option<&Netplay>, original: bool) -> bool {
    team(g, pads, np).is_some() || super::split_view::eligible(g, pads, np.is_some(), original)
}

/// `camera.txt` in the per-user data folder: "close" (this camera) or "normal".
fn path(args: &crate::Args) -> std::path::PathBuf {
    crate::store::path(&args.iso, "camera.txt")
}

/// The camera last chosen, if one was.
fn saved(args: Option<&crate::Args>) -> Option<bool> {
    let t = crate::store::read_to_string(path(args?)).ok()?;
    match t.trim() {
        "close" => Some(true),
        "normal" => Some(false),
        _ => None,
    }
}

fn save(args: Option<&crate::Args>, on: bool) {
    // tests never write beside the disc
    if !cfg!(test)
        && let Some(a) = args
        && let Err(e) = crate::store::write(path(a), if on { "close\n" } else { "normal\n" })
    {
        warn!("camera.txt: {e}");
    }
}

/// Played by touch: a phone, the touch pad, or a browser on a touch screen.
fn touch() -> bool {
    super::legend::mobile() || super::touch_pad::on()
}

/// B622: the players can move (the serve or the rally, no cut-away or replay on screen), the only time Select
/// switches cameras.
fn live(g: &Game, d: &super::cutaway::Director) -> bool {
    matches!(g.phase, Phase::Serve | Phase::Rally) && !d.showing() && !g.instant.replaying
}

/// Latches the one human's Select (their keyboard or pad) for the next tick.
fn press(
    alt: Option<ResMut<AltCamera>>,
    g: Option<Res<Game>>,
    pads: Option<Res<Pads>>,
    np: Option<Res<super::netplay::Netplay>>,
    keys: Res<ButtonInput<KeyCode>>,
    bind: Option<Res<controls::Bindings>>,
    held: Option<Res<controls::PadSlots>>,
    gamepads: Query<&Gamepad>,
) {
    let (Some(mut alt), Some(g), Some(pads), Some(bind), Some(held)) = (alt, g, pads, bind, held) else { return };
    let Some(humans) = team(&g, &pads, np.as_deref()) else { return };
    // the lowest seat of this machine's humans (online, each local device sits in its seat's slot)
    let n = g.players.len();
    let Some(slot) = humans.iter().filter_map(|&i| pads.slot_of(i, n)).min() else { return };
    let key = held.keys() == Some(slot) && bind.key_just_pressed(&keys, controls::Action::Camera);
    let pad = held.0[slot].and_then(|e| gamepads.get(e).ok()).is_some_and(|p| bind.pad_just_pressed(p, controls::Action::Camera));
    alt.press |= key || pad;
}

fn step(
    alt: Option<ResMut<AltCamera>>,
    g: Option<Res<Game>>,
    pads: Option<Res<Pads>>,
    np: Option<Res<super::netplay::Netplay>>,
    d: Option<Res<super::cutaway::Director>>,
    mut own: Option<ResMut<OwnCam>>,
    args: Option<Res<crate::Args>>,
    intro: Option<Res<super::intro::Intro>>,
    mut commands: Commands,
) {
    let (Some(mut alt), Some(g), Some(pads), Some(d)) = (alt, g, pads, d) else { return };
    let alt = &mut *alt;
    if g.is_added() {
        alt.on = false;
        alt.start_on = saved(args.as_deref()).unwrap_or_else(touch);
        alt.locals = None;
    }
    // B1067: a player joining or leaving mid-match goes back to the shared camera, as at the match's start
    let now = locals(&g, &pads, np.as_deref());
    if alt.locals.as_ref().is_some_and(|was| *was != now) {
        drop_choice(alt, own.as_deref_mut(), &mut commands);
    }
    alt.locals = Some(now);
    // B667: online, a rollback's re-run ticks (and a frame with no new tick) don't step it again
    if let Some(np) = np.as_deref() {
        let tick = np.lock.log.len();
        if tick <= alt.tick {
            return;
        }
        alt.tick = tick;
    }
    let mut press = std::mem::take(&mut alt.press);
    // B669: every match starts on the normal camera (the intro and its banner); a chosen alternate one glides in
    // once play is live, as Select does
    let start = alt.start_on && !alt.on && intro.is_none() && live(&g, &d);
    if start {
        alt.start_on = false;
        press = true;
    }
    let Some(humans) = team(&g, &pads, np.as_deref()) else { return };
    let i = humans[0];
    let changing_ends = matches!(g.phase, Phase::ChangeEnds(_));
    if press && alt.glide.is_none() && live(&g, &d) {
        alt.on = !alt.on;
        info!("alternate camera {}", if alt.on { "on" } else { "off" });
        if !start {
            save(args.as_deref(), alt.on);
        }
        let (prev, now) = own_camera::shown(&g, own.as_deref());
        alt.glide = Some((GLIDE, alt.last.unwrap_or(now)));
        alt.last.get_or_insert(prev);
        if alt.on {
            alt.normal = None;
        } else {
            // the match camera freshly reset, as a new point leaves it (this machine's own, B534, if it has one)
            let mut c = own.as_deref().and_then(own_camera::OwnCam::camera).unwrap_or(g.cam);
            c.cut();
            alt.normal = Some(c);
        }
    }
    if !changing_ends {
        alt.move_in = None;
    }
    alt.rally = if g.phase == Phase::Rally { alt.rally + 1 } else { 0 };
    let placed = g.phase == Phase::Serve && !std::mem::replace(&mut alt.serving, g.phase == Phase::Serve);
    let p = &g.players[i];
    let (spot, near, ball) = ([p.pos[0], p.pos[1], p.pos[2]], p.end > 0.0, g.flight.ball.pos);
    // B669: the change of ends' move already aims at the next point (the ball in the server's hand, nothing struck),
    // so the serve carries on from it without a jump
    if matches!(g.phase, Phase::Serve | Phase::Rally) || changing_ends {
        alt.held = ball;
    }
    let shots = if changing_ends { 0 } else { g.shots.max(0) as u32 };
    let play = alt_cam::Play::new(shots, (g.phase == Phase::Rally).then_some(alt.rally));
    // this tick's target: the shot behind the human, the reset match camera, else none (the shared camera shows)
    // B621: a post-point cut-away shows on the shared camera as with the normal one; the next point cuts back to a
    // fresh shot behind the human
    // B1027: a replay's flag stays up after it, through the replayed point's post-point and change of ends, until the
    // next serve's set-up; the change of ends' move shows (`change_ends::step` writes it over the replay camera's
    // shot), so this camera glides through it as without a replay instead of cutting in at the serve
    let replay_shown = g.instant.replaying && !changing_ends;
    let target = if replay_shown || d.on_screen() {
        alt.glide = None;
        alt.follow = None;
        None
    } else if alt.on {
        // a new shot for a new human or end (the change of ends), cut straight to it
        if alt.follow.as_ref().is_none_or(|f| (&f.0, f.1) != (&humans, near)) {
            alt.follow = Some((humans.clone(), near, Follow::new(&d.shots, g.players.len() == 4)));
        }
        let spots: Vec<_> = humans.iter().map(|&h| g.players[h].pos).collect();
        let to = alt.follow.as_mut().expect("made").2.aim_team(&spots, near, alt.held, play, 1.0);
        // the change of ends glides from behind the new end into the shot, as the normal camera's move does
        Some(match g.phase {
            Phase::ChangeEnds(n) => {
                let (from, pivot) = *alt.move_in.get_or_insert_with(|| super::change_ends::start(&g, &to, Some(&d), alt.last.unwrap_or(to)));
                super::change_ends::at(&from, &to, pivot, n)
            }
            _ => to,
        })
    } else {
        alt.follow = None;
        // the shared camera's cut to the next point (or the change of ends' glide) drops the reset one
        if placed || changing_ends {
            alt.normal = None;
        }
        alt.normal.as_mut().map(|c| {
            let players: Vec<_> = g.players.iter().map(|p| p.pos).collect();
            c.step(&Scene { players: &players, ball });
            c.view
        })
    };
    let shown = target.map(|to| match &mut alt.glide {
        Some((left, from)) => {
            *left -= 1;
            let v = swing(from, &to, alt_cam::glide_weight(*left), spot);
            if *left == 0 {
                alt.glide = None;
            }
            v
        }
        None => to,
    })
    // B628: the picture eases after the shot's view, the glide into it included (not the change of ends' move)
    .map(|v| match &mut alt.follow {
        Some((.., f)) if alt.move_in.is_none() => f.show(v),
        _ => v,
    });
    // the fade, behind the human only
    let post = g.phase == Phase::Post;
    let blocked = alt.on
        && humans.len() == 1
        && shown.is_some()
        && (post || g.phase == Phase::Rally && alt.rally > SETTLE)
        && g.last_hitter != i as i32
        && alt_cam::blocks(&shown.expect("checked"), spot, ball);
    alt.fade.step(blocked, post || !alt.on);
    let views = shown.map(|now| (alt.last.unwrap_or(now), now));
    alt.last = shown;
    match own {
        Some(mut o) => {
            o.alt = views;
            // the human's carrier goes once nothing is shown, the plain shared camera back
            if views.is_none() && alt.fade.alpha() == 1.0 && o.is_passive() {
                commands.remove_resource::<OwnCam>();
            }
        }
        None if views.is_some() => {
            let mut o = own_camera::passive(&g, i);
            o.alt = views;
            commands.insert_resource(o);
        }
        None => {}
    }
}

/// B1067: the humans on this machine changed (a player joined or left): the alternate camera and the start's choice
/// go, with no glide or fade left over, and the shared camera shows (the human's carrier goes); Select switches from
/// there as at the match's start. The saved choice stays for the next match.
fn drop_choice(alt: &mut AltCamera, own: Option<&mut OwnCam>, commands: &mut Commands) {
    if alt.on || alt.last.is_some() {
        info!("alternate camera off: the players changed");
    }
    *alt = AltCamera { tick: alt.tick, press: alt.press, ..default() };
    if let Some(o) = own {
        o.alt = None;
        if o.is_passive() {
            commands.remove_resource::<OwnCam>();
        }
    }
}

/// Draws the human see-through by the fade's alpha: every material under their figure (body, face, eyes, racket)
/// takes it as the GS alpha, blended; at 1 they get back what they had. B860: what the figure draws is looked up
/// again each tick, so a part or material that arrives mid-fade (a face or eye draw, a prop) fades too.
fn fade(
    alt: Option<Res<AltCamera>>,
    g: Option<Res<Game>>,
    pads: Option<Res<Pads>>,
    np: Option<Res<super::netplay::Netplay>>,
    figures: Query<(Entity, &Figure)>,
    children: Query<&Children>,
    mats: Query<&MeshMaterial3d<crate::gs::GsMaterial>>,
    mut materials: ResMut<Assets<crate::gs::GsMaterial>>,
    loading: Query<&crate::mode::Loading>,
    mut kept: Local<Vec<Kept>>,
) {
    // while the loading screen draws everything (`mode.rs` `warm`) the human is drawn faded at full alpha, so the
    // blended draw's pipelines (and its shadow's) compile behind the cover, not at the first fade mid-rally: in the
    // browser each one froze the match for ~0.25–0.5 s
    let warming = loading.iter().any(|l| l.built);
    let a = alt.as_ref().map_or(1.0, |a| a.alpha());
    if a == 1.0 && !warming {
        fade_drawn(&mut kept, &[], 1.0, &mut materials);
        return;
    }
    let (Some(g), Some(pads)) = (g, pads) else { return };
    let Some(i) = human(&g, &pads, np.as_deref()) else { return };
    let Some((e, _)) = figures.iter().find(|(_, f)| f.0 == i) else { return };
    let drawn = drawn_by(e, &children, &mats);
    fade_drawn(&mut kept, &drawn, a, &mut materials);
}

/// B898: while the human is faded their eyes aren't drawn at all, and come back as they were when the fade ends. The
/// half-transparent head, seen from behind, would show the eyes on its far side through it (they draw before the
/// head, back to front, so the head's depth can't hide them).
fn hide_eyes(
    alt: Option<Res<AltCamera>>,
    g: Option<Res<Game>>,
    pads: Option<Res<Pads>>,
    np: Option<Res<super::netplay::Netplay>>,
    figures: Query<(Entity, &Figure, &crate::character::Rig)>,
    children: Query<&Children>,
    meshes: Query<&Mesh3d>,
    mut shown: Query<&mut Visibility>,
    mut hidden: Local<Vec<(Entity, Visibility)>>,
) {
    let a = alt.as_ref().map_or(1.0, |a| a.alpha());
    let mut eyes = Vec::new();
    if a < 1.0
        && let (Some(g), Some(pads)) = (g, pads)
        && let Some(i) = human(&g, &pads, np.as_deref())
        && let Some((e, _, rig)) = figures.iter().find(|(_, f, _)| f.0 == i)
    {
        eyes = eye_draws(e, &rig.data, &children, &meshes);
    }
    hide_drawn(&mut hidden, &eyes, &mut shown);
}

/// The draws under `figure` that show its eyes: the parts the eyes' texture scroll moves (a disc character's eye
/// part, a mod's eye materials), or a CPU-morphed copy of one.
fn eye_draws(figure: Entity, d: &crate::character::CharacterData, children: &Query<&Children>, meshes: &Query<&Mesh3d>) -> Vec<Entity> {
    let uv = d.faces.values().flat_map(|f| f.uv.iter().map(|t| t.0));
    let parts: Vec<AssetId<Mesh>> = eye_parts(&d.part_nodes, uv).into_iter().filter_map(|k| d.parts.get(k).map(|p| p.0.id())).collect();
    drawing(figure, &parts, children, meshes)
}

/// The draws under `figure` that show one of `parts` (or a CPU-morphed copy of one).
fn drawing(figure: Entity, parts: &[AssetId<Mesh>], children: &Query<&Children>, meshes: &Query<&Mesh3d>) -> Vec<Entity> {
    if parts.is_empty() {
        return Vec::new();
    }
    children
        .iter_descendants(figure)
        .filter(|&c| meshes.get(c).is_ok_and(|m| parts.contains(&m.0.id()) || parts.contains(&crate::cpu_morph::shared(m.0.id()))))
        .collect()
}

/// Of a character's parts (each by the skeleton nodes it's skinned to), the eyes: those holding a node the face's
/// texture scroll binds (`uv`), or the mod eye node.
fn eye_parts(part_nodes: &[(Vec<usize>, bool)], uv: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut uv: Vec<usize> = uv.collect();
    uv.push(crate::character::EYES);
    part_nodes.iter().enumerate().filter(|(_, (nodes, _))| nodes.iter().any(|n| uv.contains(n))).map(|(k, _)| k).collect()
}

/// Hides the `eyes` draws, remembering what each showed; one in `hidden` no longer among them (all of them once the
/// fade ends) gets back what it had.
fn hide_drawn(hidden: &mut Vec<(Entity, Visibility)>, eyes: &[Entity], shown: &mut Query<&mut Visibility>) {
    hidden.retain(|(e, was)| {
        if eyes.contains(e) {
            return true;
        }
        if let Ok(mut v) = shown.get_mut(*e) {
            *v = *was;
        }
        false
    });
    for &e in eyes {
        let Ok(mut v) = shown.get_mut(e) else { continue };
        if !hidden.iter().any(|h| h.0 == e) {
            hidden.push((e, *v));
        }
        if *v != Visibility::Hidden {
            *v = Visibility::Hidden;
        }
    }
}

/// A material the fade changed: its handle, and the alpha and key it had before.
type Kept = (Handle<crate::gs::GsMaterial>, f32, crate::gs::GsKey);

/// Every material drawn under `figure`, each once.
fn drawn_by(
    figure: Entity,
    children: &Query<&Children>,
    mats: &Query<&MeshMaterial3d<crate::gs::GsMaterial>>,
) -> Vec<Handle<crate::gs::GsMaterial>> {
    let mut drawn: Vec<Handle<crate::gs::GsMaterial>> = Vec::new();
    for m in children.iter_descendants(figure).filter_map(|d| mats.get(d).ok()) {
        if !drawn.contains(&m.0) {
            drawn.push(m.0.clone());
        }
    }
    drawn
}

/// Fades the `drawn` materials to `a` times their own alpha (blended), remembering what each had the first time it
/// is seen; one in `kept` no longer drawn (swapped out, or all of them when the fade ends) gets back what it had.
fn fade_drawn(kept: &mut Vec<Kept>, drawn: &[Handle<crate::gs::GsMaterial>], a: f32, materials: &mut Assets<crate::gs::GsMaterial>) {
    kept.retain(|(h, alpha, key)| {
        if drawn.contains(h) {
            return true;
        }
        if let Some(mut m) = materials.get_mut(h) {
            m.uniform.color.w = *alpha;
            m.key = unfaded(m.key, *key);
        }
        false
    });
    for h in drawn {
        if !kept.iter().any(|k| k.0 == *h)
            && let Some(m) = materials.get(h)
        {
            kept.push((h.clone(), m.uniform.color.w, m.key));
        }
    }
    for (h, alpha, key) in kept.iter() {
        let Some(key) = materials.get(h).map(|m| faded(m.key, key)) else { continue };
        if materials.get(h).is_some_and(|m| m.uniform.color.w != alpha * a || m.key != key) {
            let mut m = materials.get_mut(h).expect("checked");
            (m.uniform.color.w, m.key) = (alpha * a, key);
        }
    }
}

/// A faded draw's key: blended in TFX MODULATE (its own blend if it has one). Only those two change: the rest stays
/// as other systems keep it now (B693: the rig's mirror, set by `shade::light` once a left-hander's flip shows, which
/// a whole key kept from before the flip turned back, so the human's one-sided parts dropped their front faces).
fn faded(now: crate::gs::GsKey, kept: &crate::gs::GsKey) -> crate::gs::GsKey {
    crate::gs::GsKey { modulate: true, blend: kept.blend.or(Some(hst_data::mtl::Blend::Normal)), ..now }
}

/// The key back unfaded: what the fade changed as it was, the rest as it is now.
fn unfaded(now: crate::gs::GsKey, kept: crate::gs::GsKey) -> crate::gs::GsKey {
    crate::gs::GsKey { modulate: kept.modulate, blend: kept.blend, ..now }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::AltCamera;
    use crate::{Args, GameSpace};
    use bevy::mesh::skinning::SkinnedMeshInverseBindposes;

    /// A singles match, player 0 human (standing idle), player 1 a bot; with the alternate camera's plugin or not.
    fn app(alt: bool) -> App {
        app_with(alt, true, [true, false, false, false])
    }

    /// A match (singles: players 6 and 1, doubles: 6, 1, 2, 3) with `seats` human (standing idle).
    fn app_with(alt: bool, singles: bool, seats: [bool; 4]) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>();
        app.init_asset::<crate::gs::GsMaterial>();
        app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles, chars: if singles { vec![6, 1] } else { vec![6, 1, 2, 3] }, outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(Pads { slots: default(), connected: 0, seats: Some(seats), autoplay: false });
        app.init_resource::<tick_input::TickPads>().init_resource::<ButtonInput<KeyCode>>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_plugins((cutaway::plugin, change_ends::plugin, own_camera::plugin));
        if alt {
            app.add_plugins(super::plugin);
        }
        app.add_systems(Startup, setup);
        let time = |mut g: ResMut<Game>| g.match_stats.tick();
        app.add_systems(FixedUpdate, (remember, control, simulate, time, motions, character::tick, played_out, held_ball).chain());
        app.update();
        app
    }

    /// M7: Select glides to the view behind the one human over 15 ticks, which then follows them, and back; the match
    /// underneath (the shared camera the cut-aways and voices read included) plays exactly as without it (skipped
    /// without the ISO).
    #[test]
    fn select_glides_behind_the_human_and_leaves_the_match_alone() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let (mut a, mut b) = (app(true), app(false));
        a.insert_resource(AltCamera { press: true, ..default() });
        let state = |app: &App| {
            let g = app.world().resource::<Game>();
            (g.cam.view, g.prev_view, g.flight.ball.pos, g.players.iter().map(|p| p.pos).collect::<Vec<_>>(), g.score.clone())
        };
        let mut glides = Vec::new();
        for tick in 0..600 {
            if tick == 300 {
                a.world_mut().resource_mut::<AltCamera>().press = true;
            }
            a.world_mut().run_schedule(FixedUpdate);
            b.world_mut().run_schedule(FixedUpdate);
            assert!(state(&a) == state(&b), "tick {tick}: the match changed");
            let w = a.world();
            let alt = w.resource::<AltCamera>();
            glides.push(alt.glide.map(|g| g.0));
            if tick == 299 {
                assert!(alt.on && alt.glide.is_none());
                let (g, own) = (w.resource::<Game>(), w.get_resource::<own_camera::OwnCam>());
                let (_, now) = own_camera::shown(g, own);
                assert_ne!(now, g.cam.view, "the shared camera shows");
                let z = g.players[0].pos[2];
                assert!(now.eye[2] * z > 0.0 && now.eye[2].abs() > z.abs() + 5.0, "eye {:?} not behind the human at z {z}", now.eye);
                assert!((now.fov - 0.3054).abs() < 1e-3, "fov {}", now.fov);
            }
        }
        let (on, off) = (&glides[..16], &glides[300..316]);
        let want: Vec<_> = (1..15).rev().map(Some).chain([None, None]).collect();
        assert_eq!(on, want, "glide on");
        assert_eq!(off, want, "glide off");
        let alt = a.world().resource::<AltCamera>();
        assert!(!alt.on && alt.follow.is_none());
    }

    /// B658: two humans on one team (1P and 2P against two computers): Select glides the one picture to the doubles
    /// zoom, low behind both of them with both in the picture, and back to this machine's own camera; the match plays
    /// exactly as without it (skipped without the ISO).
    #[test]
    fn a_team_of_humans_gets_the_doubles_zoom() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let seats = [true, true, false, false];
        let (mut a, mut b) = (app_with(true, false, seats), app_with(false, false, seats));
        a.insert_resource(AltCamera { press: true, ..default() });
        let state = |app: &App| {
            let g = app.world().resource::<Game>();
            (g.cam.view, g.flight.ball.pos, g.players.iter().map(|p| p.pos).collect::<Vec<_>>(), g.score.clone())
        };
        for tick in 0..400 {
            if tick == 300 {
                a.world_mut().resource_mut::<AltCamera>().press = true;
            }
            a.world_mut().run_schedule(FixedUpdate);
            b.world_mut().run_schedule(FixedUpdate);
            assert!(state(&a) == state(&b), "tick {tick}: the match changed");
            let w = a.world();
            let (g, own, alt) = (w.resource::<Game>(), w.get_resource::<own_camera::OwnCam>(), w.resource::<AltCamera>());
            assert_eq!(alt.alpha(), 1.0, "a team of humans never fades");
            if (20..300).contains(&tick) {
                assert!(alt.on);
                assert_eq!(alt.follow.as_ref().map(|f| f.0.clone()), Some(vec![0, 2]));
                let (_, v) = own_camera::shown(g, own);
                for i in [0, 2] {
                    let p = g.players[i].pos;
                    let [x, _, z] = v.local([p[0], p[1] + 1.0, p[2]]);
                    assert!(z > 0.0 && x.abs() < z * v.fov.tan(), "tick {tick}: player {i} at {p:?} out of the picture ({x}, {z})");
                    assert!(v.eye[2] * p[2] > 0.0 && v.eye[2].abs() > p[2].abs(), "tick {tick}: eye {:?} not behind player {i}", v.eye);
                }
            }
        }
        let alt = a.world().resource::<AltCamera>();
        assert!(!alt.on && alt.follow.is_none());
        assert!(a.world().get_resource::<own_camera::OwnCam>().is_some_and(|o| !o.is_passive()), "the own camera went");
    }

    /// B669: with the doubles zoom on, the picture doesn't jump when the change of ends' move hands over to the serve
    /// (skipped without the ISO).
    #[test]
    fn the_doubles_zoom_carries_on_after_the_change_of_ends() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        // all bots (idle humans never serve); the camera, stepped after each tick, follows the 1P/2P team
        let seats = [true, true, false, false];
        let mut a = app_with(false, false, seats);
        a.init_resource::<AltCamera>();
        // the match's first step reads the saved choice: turn it on after
        a.world_mut().run_system_cached(super::step).unwrap();
        a.world_mut().resource_mut::<AltCamera>().on = true;
        let pads = |autoplay| Pads { slots: default(), connected: 0, seats: Some(seats), autoplay };
        let (mut last, mut was) = (None::<[f32; 3]>, false);
        for _ in 0..60 * 600 {
            a.insert_resource(pads(true));
            a.world_mut().run_schedule(FixedUpdate);
            a.insert_resource(pads(false));
            a.world_mut().run_system_cached(super::step).unwrap();
            let w = a.world();
            let (g, own) = (w.resource::<Game>(), w.get_resource::<own_camera::OwnCam>());
            let (_, now) = own_camera::shown(g, own);
            let changing = matches!(g.phase, Phase::ChangeEnds(_));
            if changing {
                assert!(w.resource::<AltCamera>().on, "the camera went off");
            }
            if was && !changing {
                let jump = Vec3::from(now.eye).distance(Vec3::from(last.expect("shown")));
                assert!(jump < 0.2, "the eye jumps {jump} m after the change of ends");
                return;
            }
            (last, was) = (Some(now.eye), changing);
        }
        panic!("no change of ends");
    }

    /// B1027: with the alternate camera on in singles, the picture glides through the change of ends: every tick of
    /// the move and on into the serve, no tick's eye jumps; also after an instant replay of the game's last point,
    /// whose replay flag stays up through its post-point and the change of ends until the next serve's set-up
    /// (it showed the normal camera's move there, then cut to the alternate camera at the serve; skipped without
    /// the ISO).
    #[test]
    fn the_alternate_camera_glides_through_the_change_of_ends() {
        for replayed in [false, true] {
            glides_through_the_change_of_ends(replayed);
        }
    }

    fn glides_through_the_change_of_ends(replayed: bool) {
        if !hst_data::fixture::has_iso() {
            return;
        }
        // player 0 the human the camera follows, played by the bots through each tick (an idle human never serves);
        // the camera steps after each tick, with no bot playing
        let seats = [true, false, false, false];
        let mut a = app_with(false, true, seats);
        a.init_resource::<AltCamera>();
        // the match's first step reads the saved choice: turn it on after
        a.world_mut().run_system_cached(super::step).unwrap();
        a.world_mut().resource_mut::<AltCamera>().on = true;
        let pads = |autoplay| Pads { slots: default(), connected: 0, seats: Some(seats), autoplay };
        let mut eyes: Vec<(String, Vec3, Vec3)> = Vec::new();
        let mut after = 0;
        for _ in 0..60 * 600 {
            a.insert_resource(pads(true));
            a.world_mut().run_schedule(FixedUpdate);
            a.insert_resource(pads(false));
            // the replayed point's post-point and change of ends: the flag the next serve's set-up clears (no replay
            // plays here; the first change-ends tick cuts to the move's start whichever camera showed before)
            if replayed {
                let mut g = a.world_mut().resource_mut::<Game>();
                g.instant.replaying = matches!(g.phase, Phase::Post | Phase::ChangeEnds(_));
            }
            a.world_mut().run_system_cached(super::step).unwrap();
            let w = a.world();
            let (g, own) = (w.resource::<Game>(), w.get_resource::<own_camera::OwnCam>());
            let (prev, now) = own_camera::shown(g, own);
            let changing = matches!(g.phase, Phase::ChangeEnds(_));
            if changing {
                assert!(w.resource::<AltCamera>().on, "the camera went off");
            }
            if changing || !eyes.is_empty() {
                eyes.push((format!("{:?}", g.phase), Vec3::from(prev.eye), Vec3::from(now.eye)));
            }
            if !eyes.is_empty() && !changing {
                after += 1;
                if after == 10 {
                    break;
                }
            }
        }
        assert!(!eyes.is_empty(), "no change of ends");
        let span = eyes[0].1.distance(eyes[eyes.len() - 1].2);
        // the phase's first tick blends from the cut's start (the move starts behind the new end, as the normal camera's)
        for w in eyes.windows(2) {
            assert!(w[1].1.distance(w[0].2) < 1e-3, "{}: starts at {} where {} ended at {}", w[1].0, w[1].1, w[0].0, w[0].2);
            let step = w[1].2.distance(w[0].2);
            assert!(step < span.max(0.5) / 4.0, "replayed {replayed}, {}: the eye jumps {step} m (glide {span} m)", w[1].0);
        }
    }

    /// B667: online, the camera follows this machine's own human (player 1 here, the other machine's player 0 not
    /// counted), and steps once per new tick of the lockstep: a frame that runs no new tick (a rollback's re-run)
    /// leaves its glide where it was (skipped without the ISO).
    #[test]
    fn online_it_follows_this_machines_human() {
        use crate::net::{Pick, Room, Seat};
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut a = app_with(true, true, [true, true, false, false]);
        let s = |peer: &str| Some(Seat { peer: peer.into(), pick: Pick::disc(0, 0) });
        let room = Room { seats: vec![s("host"), s("g")], delay: 4, ..Default::default() };
        let np = netplay::Netplay::new(room, "g".into());
        {
            let w = a.world();
            let (g, pads) = (w.resource::<Game>(), w.resource::<Pads>());
            assert_eq!(super::team(g, pads, None), None, "offline: humans on both teams");
            assert_eq!(super::team(g, pads, Some(&np)), Some(vec![1]), "online: only this machine's");
        }
        a.insert_resource(np);
        a.insert_resource(AltCamera { press: true, ..default() });
        let new_tick = |a: &mut App| a.world_mut().resource_mut::<netplay::Netplay>().lock.log.push([tick_input::IDLE; 4]);
        for tick in 0..40 {
            new_tick(&mut a);
            a.world_mut().run_schedule(FixedUpdate);
            if tick == 5 {
                // no new tick: it doesn't step
                let glide = a.world().resource::<AltCamera>().glide.map(|g| g.0);
                a.world_mut().run_schedule(FixedUpdate);
                assert_eq!(a.world().resource::<AltCamera>().glide.map(|g| g.0), glide, "a re-run stepped the glide");
            }
        }
        let w = a.world();
        let alt = w.resource::<AltCamera>();
        assert!(alt.on && alt.glide.is_none());
        assert_eq!(alt.follow.as_ref().map(|f| f.0.clone()), Some(vec![1]));
        let (g, own) = (w.resource::<Game>(), w.get_resource::<own_camera::OwnCam>());
        let (_, now) = own_camera::shown(g, own);
        let z = g.players[1].pos[2];
        assert!(now.eye[2] * z > 0.0 && now.eye[2].abs() > z.abs() + 5.0, "eye {:?} not behind player 1 at z {z}", now.eye);
    }

    /// B622: Select does nothing while the players can't move (the point over, the change of ends, a replay), and
    /// switches again once the serve is up (skipped without the ISO).
    #[test]
    fn select_is_ignored_while_play_is_stopped() {
        use bevy::ecs::system::RunSystemOnce;
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut a = app(true);
        for set in [|g: &mut Game| g.phase = Phase::Post, |g: &mut Game| g.phase = Phase::ChangeEnds(0), |g: &mut Game| g.instant.replaying = true] {
            let w = a.world_mut();
            let mut g = w.resource::<Game>().clone();
            set(&mut g);
            let mut alt = w.resource_mut::<AltCamera>();
            alt.press = true;
            let on = alt.on;
            w.insert_resource(g);
            w.run_system_once(super::step).expect("step");
            assert_eq!(w.resource::<AltCamera>().on, on, "switched while stopped");
            assert!(!w.resource::<AltCamera>().press, "the press stayed latched");
        }
        let w = a.world_mut();
        let mut g = w.resource::<Game>().clone();
        (g.phase, g.instant.replaying) = (Phase::Serve, false);
        let on = w.resource::<AltCamera>().on;
        w.resource_mut::<AltCamera>().press = true;
        w.insert_resource(g);
            w.run_system_once(super::step).expect("step");
        assert_ne!(w.resource::<AltCamera>().on, on, "no switch in the serve");
    }

    /// B621: with the alternate camera on, a post-point cut-away takes the picture as with the normal camera (from the
    /// shot's first step), and the next point cuts back behind the human (skipped without the ISO).
    #[test]
    fn cut_aways_show_in_the_alternate_camera() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        // the match all bots (an idle human never serves); the camera, stepped after each tick, follows player 0
        let mut a = app(false);
        a.insert_resource(AltCamera { on: true, ..default() });
        let pads = |autoplay| Pads { slots: default(), connected: 0, seats: Some([true, false, false, false]), autoplay };
        let (mut shots, mut was, mut back) = (0, false, 0);
        for _ in 0..60 * 120 {
            a.insert_resource(pads(true));
            a.world_mut().run_schedule(FixedUpdate);
            a.insert_resource(pads(false));
            bevy::ecs::system::RunSystemOnce::run_system_once(a.world_mut(), super::step).unwrap();
            let w = a.world();
            let (g, own) = (w.resource::<Game>(), w.get_resource::<own_camera::OwnCam>());
            let on = w.resource::<cutaway::Director>().on_screen();
            let (prev, now) = own_camera::shown(g, own);
            if on {
                assert_eq!((prev, now), (g.prev_view, g.cam.view), "cut-away {shots}: the picture isn't the shot");
            } else if was {
                // the cut back: no blend from the shot
                let z = g.players[0].pos[2];
                assert_eq!(prev, now, "the cut back blends");
                assert!(now.eye[2] * z > 0.0 && now.eye[2].abs() > z.abs() + 5.0, "eye {:?} not behind the human at z {z}", now.eye);
                back += 1;
            }
            shots += (on && !was) as u32;
            was = on;
            if back == 2 {
                break;
            }
        }
        assert_eq!(back, 2, "{shots} cut-aways, {back} back behind the human");
    }

    /// B693: a left-hander's mirror set while they are faded (the loading screen's warm-up draws the human faded
    /// before `shade::light` sees their flip) survives the fade and its end; only modulate and blend come back.
    #[test]
    fn the_fade_keeps_a_mirror_set_meanwhile() {
        let kept = crate::gs::GsKey { textured: true, modulate: false, test: crate::gs::Test::Always, blend: None, fog: true, cull: true, mirror: false, guard: false, clear: false };
        let flipped = crate::gs::GsKey { mirror: true, ..super::faded(kept, &kept) };
        let faded = super::faded(flipped, &kept);
        assert!(faded.mirror && faded.modulate && faded.blend == Some(hst_data::mtl::Blend::Normal));
        assert_eq!(super::unfaded(faded, kept), crate::gs::GsKey { mirror: true, ..kept });
    }

    /// B860: a face or eye draw that arrives under the human mid-fade (a swapped material, a part spawned late) fades
    /// with the rest, the one it replaced gets its own alpha back, and at the fade's end everything is as it was.
    #[test]
    fn the_fade_takes_every_draw_the_human_has_now() {
        use crate::gs::GsMaterial;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<GsMaterial>();
        let draw = |app: &mut App, alpha: f32| {
            let mut header = [0; 0x30];
            header[0x1e] = 5;
            let m = hst_data::mtl::Material { texture: None, color: [1.0, 1.0, 1.0, alpha], attributes: None, two_sided: false, name: "part".into(), header };
            let g = GsMaterial::for_batch(&m, 0, None).remove(0);
            app.world_mut().resource_mut::<Assets<GsMaterial>>().add(g)
        };
        let (body, eyes, blinked, prop) = (draw(&mut app, 1.0), draw(&mut app, 1.0), draw(&mut app, 0.75), draw(&mut app, 1.0));
        let figure = app.world_mut().spawn_empty().id();
        let head = app.world_mut().spawn(ChildOf(figure)).id();
        app.world_mut().spawn((MeshMaterial3d(body.clone()), ChildOf(figure)));
        let eye = app.world_mut().spawn((MeshMaterial3d(eyes.clone()), ChildOf(head))).id();
        let mut kept: Vec<super::Kept> = Vec::new();
        let mut step = move |w: &mut bevy::ecs::world::World, a: f32| {
            let mut state = bevy::ecs::system::SystemState::<(Query<&Children>, Query<&MeshMaterial3d<GsMaterial>>, ResMut<Assets<GsMaterial>>)>::new(w);
            let (children, mats, mut materials) = state.get_mut(w).unwrap();
            let drawn = if a == 1.0 { vec![] } else { super::drawn_by(figure, &children, &mats) };
            super::fade_drawn(&mut kept, &drawn, a, &mut materials);
        };
        let look = |w: &bevy::ecs::world::World, h: &Handle<GsMaterial>| {
            let m = w.resource::<Assets<GsMaterial>>().get(h).unwrap();
            (m.uniform.color.w, m.key.blend.is_some())
        };
        step(app.world_mut(), 0.5);
        assert_eq!([look(app.world(), &body), look(app.world(), &eyes)], [(0.5, true); 2]);
        // mid-fade the eyes swap to another draw and a part arrives under the head
        app.world_mut().entity_mut(eye).insert(MeshMaterial3d(blinked.clone()));
        app.world_mut().spawn((MeshMaterial3d(prop.clone()), ChildOf(head)));
        step(app.world_mut(), 0.5);
        assert_eq!(look(app.world(), &body), (0.5, true));
        assert_eq!(look(app.world(), &blinked), (0.375, true), "the new eye draw fades by its own alpha");
        assert_eq!(look(app.world(), &prop), (0.5, true));
        assert_eq!(look(app.world(), &eyes), (1.0, false), "the draw swapped out is back as it was");
        // the whole human draws faded: nothing under the figure keeps full alpha
        let all: Vec<_> = app.world_mut().query::<&MeshMaterial3d<GsMaterial>>().iter(app.world()).map(|m| m.0.clone()).filter(|h| *h != eyes).collect();
        assert!(all.iter().all(|h| look(app.world(), h).0 < 1.0 && look(app.world(), h).1));
        step(app.world_mut(), 1.0);
        for (h, alpha) in [(&body, 1.0), (&blinked, 0.75), (&prop, 1.0), (&eyes, 1.0)] {
            assert_eq!(look(app.world(), h), (alpha, false), "the fade's end gives back what each had");
        }
    }

    /// B898: while faded the human's eye draws aren't drawn, the rest of them is, and at the fade's end each eye is
    /// back as it was (one hidden before stays hidden).
    #[test]
    fn the_fade_hides_the_eyes_and_gives_them_back() {
        let mut app = App::new();
        let figure = app.world_mut().spawn_empty().id();
        let head = app.world_mut().spawn((Visibility::Inherited, ChildOf(figure))).id();
        let body = app.world_mut().spawn((Visibility::Inherited, ChildOf(figure))).id();
        let left = app.world_mut().spawn((Visibility::Inherited, ChildOf(head))).id();
        let right = app.world_mut().spawn((Visibility::Hidden, ChildOf(head))).id();
        // the eye part's mesh drawn twice under the head, the body's elsewhere
        let mut meshes = Assets::<Mesh>::default();
        let (eye, skin) = (meshes.add(Cuboid::default()), meshes.add(Cuboid::default()));
        app.world_mut().entity_mut(left).insert(Mesh3d(eye.clone()));
        app.world_mut().entity_mut(right).insert(Mesh3d(eye.clone()));
        app.world_mut().entity_mut(body).insert(Mesh3d(skin));
        let mut hidden: Vec<(Entity, Visibility)> = Vec::new();
        let mut step = move |w: &mut bevy::ecs::world::World, faded: bool| {
            let mut state = bevy::ecs::system::SystemState::<(Query<&Children>, Query<&Mesh3d>, Query<&mut Visibility>)>::new(w);
            let (children, drawn, mut shown) = state.get_mut(w).unwrap();
            let mut eyes = if faded { super::drawing(figure, &[eye.id()], &children, &drawn) } else { vec![] };
            eyes.sort();
            let mut want = [left, right];
            want.sort();
            assert!(!faded || eyes == want, "the eye draws found: {eyes:?}");
            super::hide_drawn(&mut hidden, &eyes, &mut shown);
        };
        let look = |w: &bevy::ecs::world::World| [head, body, left, right].map(|e| *w.get::<Visibility>(e).unwrap());
        use Visibility::{Hidden, Inherited};
        for _ in 0..3 {
            step(app.world_mut(), true);
            assert_eq!(look(app.world()), [Inherited, Inherited, Hidden, Hidden], "faded: no eyes, the rest drawn");
        }
        step(app.world_mut(), false);
        assert_eq!(look(app.world()), [Inherited, Inherited, Inherited, Hidden], "the fade's end gives each eye back");
    }

    /// B898: the eyes are the parts skinned to a node the face's texture scroll binds, or to the mod eye node; a
    /// disc character's eye part is found, its body parts aren't.
    #[test]
    fn the_eyes_are_the_parts_the_face_scrolls() {
        let parts = [(vec![1, 2], false), (vec![10], false), (vec![3], false), (vec![crate::character::EYES], false)];
        assert_eq!(super::eye_parts(&parts, [10].into_iter()), [1, 3]);
        assert_eq!(super::eye_parts(&parts[..3], std::iter::empty()), Vec::<usize>::new());
        let Ok(mut iso) = hst_data::fixture::iso() else { return };
        let (mut a, mut b, mut c, mut d) = (Assets::default(), Assets::default(), Assets::default(), Assets::default());
        let data = crate::character::load_disc(&mut iso, 1, 0, &mut a, &mut b, &mut c, &mut d).unwrap();
        let eyes = super::eye_parts(&data.part_nodes, data.faces.values().flat_map(|f| f.uv.iter().map(|t| t.0)));
        assert_eq!(eyes.len(), 1, "one eye part of {}", data.parts.len());
        let names: Vec<_> = data.part_nodes[eyes[0]].0.iter().map(|&n| data.skeleton.names[n].as_str()).collect();
        assert_eq!(names, ["eye"]);
    }
}
