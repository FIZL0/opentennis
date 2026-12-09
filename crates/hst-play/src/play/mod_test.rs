//! F104 (ours, a tool for mod makers): mod test mode, `--mod-test` with `--mod DIR --play --court N`. In a match it
//! adds two keys, both shown in the bottom key bar:
//!
//! - [`FREE_KEY`] (F6): a free camera. Fly with the movement keys (W A S D by default), Q / E down / up, Shift faster,
//!   look by dragging the mouse or with the arrow keys; a pad's left stick flies and its right stick looks. The same key goes back to the
//!   match camera. Play is paused while it's on (the key bar says so): the movement keys fly instead of running.
//! - [`MENU_KEY`] (F7): the test menu, a list of 1P's face channels (each held at full strength until picked again),
//!   faces (each played once) and emote and reaction motions (each played once; a mod's further takes come in
//!   turn), played on demand. Play is paused while it's open too, and the free camera flies round what it plays.
//!
//! Presentation only, like the alternate camera: while either is up the match is held as the pause screen holds it
//! (the fixed tick never comes), every player's motion is kept as it was and put back when both are closed, and the
//! face weights the menu wrote go back too, so play goes on exactly where it stopped. Nothing in play reads any of
//! it. Offline only, never during the court intro or under the pause screen.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::mesh::morph::MorphWeights;
use bevy::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::controls::{Action, Bindings};
use super::legend::{self, Act, Item, Last, Legend};
use super::{Figure, Pads};
use crate::character::{CharacterData, Motion, Rig};

/// `--mod-test` was given.
pub static ON: AtomicBool = AtomicBool::new(false);

/// The free camera's switch.
pub const FREE_KEY: KeyCode = KeyCode::F6;
/// The test menu's switch.
pub const MENU_KEY: KeyCode = KeyCode::F7;
/// The free camera's flying speed (metres a second; Shift: four times).
const SPEED: f32 = 6.0;
/// The free camera's field of view (vertical, radians): wider than the match camera's long lens, for looking
/// round close up.
const FOV: f32 = 0.9;
/// Radians the view turns per pixel the mouse is dragged, and per second at a full stick or an arrow key.
const MOUSE_TURN: f32 = 0.004;
const STICK_TURN: f32 = 2.0;
/// The menu's lines shown at once.
const ROWS: usize = 18;
/// The player the menu plays on: 1P.
const PLAYER: usize = 0;

/// The reaction motions the menu lists first (those the character has): hit by the ball, won and lost a point, won
/// and lost a game (the four emotes); the doubles team reactions (`TEAM` on) follow.
const MOVES: [usize; 5] = [0x2b, 0x2c, 0x2d, 0x2e, 0x2f];
const TEAM: usize = 0x30;

/// A menu line.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Entry {
    /// A face channel (morph target, or a `face.json` channel), held at full strength.
    Channel(usize),
    /// The face of a motion (by its number), played once.
    Face(usize),
    /// An emote or reaction motion (by its number), played once.
    Move(usize),
}

/// What the menu is playing.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Playing {
    /// A channel held, or a face playing (ticks into it).
    Weights(Entry, f32),
    /// A motion on 1P's drawn motion.
    Motion(usize),
}

#[derive(Resource, Default)]
pub struct ModTest {
    /// The free camera's eye (Bevy space) and its yaw and pitch, while on.
    free: Option<(Vec3, f32, f32)>,
    /// The menu's selected line, while open.
    menu: Option<usize>,
    playing: Option<Playing>,
    /// While held: every player's motion as play left it, and 1P's face weights then.
    held: Option<Held>,
    /// Real time not yet stepped into the menu's motion or face (60 steps a second).
    acc: f32,
}

struct Held {
    motions: Vec<(Entity, Motion)>,
    weights: Option<Vec<f32>>,
}

impl ModTest {
    fn up(&self) -> bool {
        self.free.is_some() || self.menu.is_some()
    }
}

pub fn plugin(app: &mut App) {
    if !ON.load(Ordering::Relaxed) {
        return;
    }
    app.init_resource::<ModTest>()
        .add_systems(
            Update,
            (toggle, menu_keys, step)
                .chain()
                .run_if(usable)
                .after(super::read_input)
                .after(super::emote::own_facing)
                .before(crate::character::animate),
        )
        .add_systems(Update, (fly.run_if(usable).after(super::camera).before(super::draw), weights.after(crate::character::animate)))
        .add_systems(PostUpdate, (hold, list, keys.after(super::key_hints::fill).before(legend::draw)));
}

/// The keys work: offline, past the intro, not under the pause screen.
fn usable(w: &World) -> bool {
    !w.contains_resource::<super::netplay::Netplay>() && !super::intro::running(w) && !super::front_end::paused(w)
}

/// The menu's lines for a character: its channels, its faces, its emote and reaction motions.
pub fn entries(d: &CharacterData) -> Vec<Entry> {
    let mut faces: Vec<usize> = d.faces.keys().copied().collect();
    faces.sort_unstable();
    let mut team: Vec<usize> = d.motions.keys().chain(d.visual.keys()).copied().filter(|&m| m >= TEAM).collect();
    team.sort_unstable();
    team.dedup();
    (0..d.morph_names.len())
        .map(Entry::Channel)
        .chain(faces.into_iter().map(Entry::Face))
        .chain(MOVES.into_iter().filter(|m| d.drawn(*m).is_some()).chain(team).map(Entry::Move))
        .collect()
}

/// A motion by number, in words.
fn motion_name(id: usize) -> String {
    let n = match id {
        0 => "stand",
        1 => "turn forehand",
        2 => "turn backhand",
        3 => "run forward",
        4 => "run back",
        5 => "run left",
        6 => "run right",
        7 => "dash",
        8 => "tired",
        0x10..=0x19 => "stroke",
        0x1a | 0x1b => "volley",
        0x1c | 0x1d => "soft follow-through",
        0x1e => "receive",
        0x1f => "smash",
        0x20 => "serve stance",
        0x21 | 0x22 => "serve step",
        0x23 | 0x24 => "toss",
        0x25 | 0x26 => "serve",
        0x27..=0x2a => "whiff",
        0x2b => "hit by the ball (re_ball)",
        0x2c => "won point (re_gu, emote 3)",
        0x2d => "lost point (re_di, emote 4)",
        0x2e => "won game (re_gu_set, emote 1)",
        0x2f => "lost game (re_di_set, emote 2)",
        TEAM.. => return format!("team reaction {} {id:#04x}", id - TEAM),
        _ => "motion",
    };
    format!("{n} {id:#04x}")
}

/// A menu line in words: `held`, a channel held now.
fn label(d: &CharacterData, e: Entry, held: bool) -> String {
    match e {
        Entry::Channel(k) => format!("Channel {}{}", d.morph_names.get(k).map_or("?", |s| s.as_str()), if held { "  (held)" } else { "" }),
        Entry::Face(id) => format!("Face of {}", motion_name(id)),
        Entry::Move(id) => {
            let takes = d.takes.get(&id).map_or(0, |t| t.len());
            let own = if d.visual.contains_key(&id) { " (own clip)" } else { "" };
            match takes {
                0 => format!("Motion {}{own}", motion_name(id)),
                n => format!("Motion {}{own}, {} takes in turn", motion_name(id), n + 1),
            }
        }
    }
}

fn rig_of<'a>(rigs: &'a Query<(Entity, &Figure, &Rig, &mut Motion, Option<&mut MorphWeights>)>) -> Option<&'a Rig> {
    rigs.iter().find(|r| r.1.0 == PLAYER).map(|r| r.2)
}

fn toggle(keys: Option<Res<ButtonInput<KeyCode>>>, mut t: ResMut<ModTest>, cam: Query<&Transform, With<crate::Orbit>>) {
    let Some(keys) = keys else { return };
    if keys.just_pressed(FREE_KEY) {
        t.free = match t.free {
            Some(_) => None,
            None => cam.single().ok().map(|tf| {
                let (yaw, pitch, _) = tf.rotation.to_euler(EulerRot::YXZ);
                (tf.translation, yaw, pitch)
            }),
        };
    }
    if keys.just_pressed(MENU_KEY) {
        t.menu = if t.menu.is_some() { None } else { Some(0) };
    }
}

/// The menu's keys: up / down choose, Enter (or the topspin key) plays.
fn menu_keys(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    bind: Option<Res<Bindings>>,
    mut t: ResMut<ModTest>,
    mut rigs: Query<(Entity, &Figure, &Rig, &mut Motion, Option<&mut MorphWeights>)>,
) {
    let (Some(sel), Some(keys), Some(bind)) = (t.menu, keys, bind) else { return };
    let Some(rig) = rig_of(&rigs) else { return };
    let list = entries(&rig.data);
    if list.is_empty() {
        return;
    }
    let n = list.len();
    let mut sel = sel.min(n - 1);
    if keys.just_pressed(KeyCode::ArrowDown) || bind.key_just_pressed(&keys, Action::Down) {
        sel = (sel + 1) % n;
    }
    if keys.just_pressed(KeyCode::ArrowUp) || bind.key_just_pressed(&keys, Action::Up) {
        sel = (sel + n - 1) % n;
    }
    t.menu = Some(sel);
    if !(keys.just_pressed(KeyCode::Enter) || bind.key_just_pressed(&keys, Action::Normal)) || t.held.is_none() {
        return;
    }
    let e = list[sel];
    let again = matches!(t.playing, Some(Playing::Weights(Entry::Channel(k), _)) if e == Entry::Channel(k));
    stop(&mut t, &mut rigs);
    if again {
        return;
    }
    t.playing = Some(match e {
        Entry::Move(id) => {
            if let Some((.., mut m, _)) = rigs.iter_mut().find(|r| r.1.0 == PLAYER) {
                let serial = m.serial.wrapping_add(1);
                m.set(id, 1.0, false, None, serial);
            }
            Playing::Motion(id)
        }
        Entry::Face(id) => {
            // the face's texture offsets (`.UVA`) play on the motion's UV clock, its weights below (`weights`)
            if let Some((.., mut m, _)) = rigs.iter_mut().find(|r| r.1.0 == PLAYER) {
                m.face = id;
                m.face_clock = hst_sim::motion::Clock::start(1.0, false, None);
                m.uv_clock = m.face_clock;
            }
            Playing::Weights(e, 0.0)
        }
        e => Playing::Weights(e, 0.0),
    });
    t.acc = 0.0;
}

/// Ends what the menu plays: 1P's motion back to where play left it, and the face weights as they were (before
/// `animate`, which writes them again only if the motion's face changes).
fn stop(t: &mut ModTest, rigs: &mut Query<(Entity, &Figure, &Rig, &mut Motion, Option<&mut MorphWeights>)>) {
    let Some(p) = t.playing.take() else { return };
    let Some(held) = &t.held else { return };
    for (e, f, _, mut m, w) in rigs.iter_mut() {
        if f.0 != PLAYER {
            continue;
        }
        if let Some((_, kept)) = held.motions.iter().find(|k| k.0 == e) {
            *m = *kept;
        }
        if let (Playing::Weights(..), Some(mut w), Some(kept)) = (p, w, &held.weights) {
            restore(&mut w, kept);
        }
    }
}

fn restore(w: &mut MorphWeights, kept: &[f32]) {
    let w = w.weights_mut();
    let n = w.len().min(kept.len());
    w[..n].copy_from_slice(&kept[..n]);
}

/// The menu's motion or face, a step each 60th of a second of real time; the emote clips keep their own facing.
fn step(time: Res<Time<Real>>, mut t: ResMut<ModTest>, mut rigs: Query<(Entity, &Figure, &Rig, &mut Motion, Option<&mut MorphWeights>)>, mut commands: Commands) {
    let Some(p) = t.playing else { return };
    t.acc += time.delta_secs();
    let steps = (t.acc * 60.0) as u32;
    t.acc -= steps as f32 / 60.0;
    let Some((e, _, rig, mut m, _)) = rigs.iter_mut().find(|r| r.1.0 == PLAYER) else { return };
    match p {
        Playing::Motion(_) => {
            for _ in 0..steps {
                advance(&rig.data, &mut m);
            }
            commands.entity(e).insert(crate::character::OwnFacing);
        }
        Playing::Weights(Entry::Face(id), tick) => {
            let end = rig.data.faces.get(&id).map_or(0.0, |f| f.length);
            t.playing = Some(Playing::Weights(Entry::Face(id), (tick + steps as f32).min(end)));
            let uv = rig.data.faces.get(&id).map_or(0.0, |f| f.uv_length);
            for _ in 0..steps {
                m.face_clock.tick(end);
                m.uv_clock.tick(uv);
            }
        }
        Playing::Weights(..) => {}
    }
}

/// One game frame of a motion, as the game's motion player steps it (`character::tick`), for one character.
fn advance(d: &CharacterData, m: &mut Motion) {
    let length = d.motions.get(&m.id).map_or(0.0, |c| c.length);
    let old = d.motions.get(&(m.fade.id as usize)).map_or(0.0, |c| c.length);
    m.prev = m.clock.sampled;
    m.mix = m.fade.tick(old).map(|w| (w, false));
    m.clock.tick(length);
    if let Some(w) = m.fade.tick_hold() {
        m.mix = Some((w, true));
    }
    let face = d.faces.get(&m.face).map_or(0.0, |f| f.length);
    m.face_clock.tick(face);
    m.uv_clock.speed = m.face_clock.speed;
    m.uv_clock.tick(d.faces.get(&m.face).map_or(0.0, |f| f.uv_length));
    m.drawn_prev = m.drawn.sampled;
    (m.drawn.speed, m.drawn.looping) = (m.clock.speed, m.clock.looping);
    m.drawn.tick(d.drawn_take(m.id, m.sets).map_or(0.0, |c| c.length));
}

/// A held channel or a playing face over what `animate` wrote.
fn weights(t: Option<Res<ModTest>>, mut rigs: Query<(&Figure, &Rig, &mut MorphWeights)>) {
    let Some(Playing::Weights(e, tick)) = t.and_then(|t| t.playing) else { return };
    let Some((_, rig, mut w)) = rigs.iter_mut().find(|r| r.0.0 == PLAYER) else { return };
    let w = w.weights_mut();
    match e {
        Entry::Channel(k) => {
            w.fill(0.0);
            if let Some(x) = w.get_mut(k) {
                *x = 1.0;
            }
        }
        Entry::Face(id) => {
            if let Some(f) = rig.data.faces.get(&id) {
                w.fill(0.0);
                f.weights(hst_sim::ps2::mul(tick, 80.0), w);
            }
        }
        Entry::Move(_) => {}
    }
}

/// The free camera: flies and looks, written over the match camera's view.
#[allow(clippy::too_many_arguments)]
fn fly(
    time: Res<Time<Real>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    motion: Option<Res<AccumulatedMouseMotion>>,
    bind: Option<Res<Bindings>>,
    pads: Query<&Gamepad>,
    mut t: ResMut<ModTest>,
    mut cam: Query<(&mut Transform, &mut Projection), With<crate::Orbit>>,
) {
    let menu = t.menu.is_some();
    let (Some(keys), Some(bind)) = (keys, bind) else { return };
    let Some((eye, yaw, pitch)) = &mut t.free else { return };
    let dt = time.delta_secs();
    let mut look = Vec2::ZERO;
    if mouse.is_some_and(|m| m.any_pressed([MouseButton::Left, MouseButton::Right])) {
        look += motion.map_or(Vec2::ZERO, |m| m.delta) * MOUSE_TURN;
    }
    let mut go = Vec3::ZERO;
    // the menu takes the up / down keys while open
    if !menu {
        let k = |a: Action| if bind.key_pressed(&keys, a) { 1.0 } else { 0.0 };
        go.x += k(Action::Right) - k(Action::Left);
        go.z += k(Action::Down) - k(Action::Up);
        go.y += keys.pressed(KeyCode::KeyE) as u8 as f32 - keys.pressed(KeyCode::KeyQ) as u8 as f32;
        let a = |c: KeyCode| keys.pressed(c) as u8 as f32;
        look += Vec2::new(a(KeyCode::ArrowRight) - a(KeyCode::ArrowLeft), a(KeyCode::ArrowDown) - a(KeyCode::ArrowUp)) * STICK_TURN * dt;
    }
    for g in pads.iter().filter(|g| super::controls::readable(g)) {
        let (l, r) = (g.left_stick(), g.right_stick());
        if l.length() > 0.2 {
            go += Vec3::new(l.x, 0.0, -l.y);
        }
        if r.length() > 0.2 {
            look += Vec2::new(r.x, -r.y) * STICK_TURN * dt;
        }
    }
    *yaw -= look.x;
    *pitch = (*pitch - look.y).clamp(-1.5, 1.5);
    let rot = Quat::from_euler(EulerRot::YXZ, *yaw, *pitch, 0.0);
    let fast = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) { 4.0 } else { 1.0 };
    *eye += rot * go.clamp_length_max(1.0) * SPEED * fast * dt;
    if let Ok((mut tf, mut proj)) = cam.single_mut() {
        *tf = Transform { translation: *eye, rotation: rot, scale: Vec3::ONE };
        if let Projection::Perspective(p) = &mut *proj {
            p.fov = FOV;
        }
    }
}

/// Holds the match while either is up, as the pause screen does, and lets it go on exactly where it stopped.
fn hold(world: &mut World) {
    let Some(up) = world.get_resource::<ModTest>().map(ModTest::up) else { return };
    let holding = world.resource::<ModTest>().held.is_some();
    if up && !holding {
        let motions = world.query::<(Entity, &Figure, &Motion)>().iter(world).map(|(e, _, m)| (e, *m)).collect();
        let weights = world.query::<(&Figure, &MorphWeights)>().iter(world).find(|f| f.0.0 == PLAYER).map(|f| f.1.weights().to_vec());
        world.resource_mut::<ModTest>().held = Some(Held { motions, weights });
    }
    if up {
        // every frame: the pause screen closing sets the match's rate back
        let mut fixed = world.resource_mut::<Time<Fixed>>();
        if fixed.timestep() < Duration::from_secs(1 << 19) {
            fixed.set_timestep(Duration::from_secs(1 << 20));
        }
        return;
    }
    let Some(held) = world.resource_mut::<ModTest>().held.take() else { return };
    world.resource_mut::<ModTest>().playing = None;
    for (e, m) in held.motions {
        if let Some(mut now) = world.get_mut::<Motion>(e) {
            *now = m;
        }
    }
    if let Some(kept) = held.weights {
        let mut q = world.query::<(&Figure, &mut MorphWeights)>();
        if let Some((_, mut w)) = q.iter_mut(world).find(|f| f.0.0 == PLAYER) {
            restore(&mut w, &kept);
        }
    }
    if !super::front_end::paused(world) {
        let mut fixed = world.resource_mut::<Time<Fixed>>();
        fixed.set_timestep_hz(crate::match_speed::MatchHz::now().hz());
        let over = fixed.overstep();
        fixed.discard_overstep(over);
    }
    // a shot, serve or emote (a right stick looking round) pressed meanwhile doesn't wait for the first tick
    if let Some(mut pads) = world.get_resource_mut::<Pads>() {
        for s in &mut pads.slots {
            (s.shot, s.serve, s.emote) = (None, false, None);
        }
    }
    let figures: Vec<Entity> = world.query_filtered::<Entity, With<Figure>>().iter(world).collect();
    for e in figures {
        world.entity_mut(e).remove::<crate::character::OwnFacing>();
    }
}

/// The menu's panel on the left: its lines around the selected one.
#[derive(Component)]
struct Panel;

fn list(mut commands: Commands, t: Res<ModTest>, rigs: Query<(&Figure, &Rig)>, mut panel: Query<(Entity, &mut Text, &mut Visibility), With<Panel>>) {
    let rig = rigs.iter().find(|r| r.0.0 == PLAYER).map(|r| r.1);
    let (Some(sel), Some(rig)) = (t.menu, rig) else {
        for (_, _, mut v) in &mut panel {
            v.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    let text = menu_text(&rig.data, sel, t.playing);
    if let Ok((_, mut words, mut v)) = panel.single_mut() {
        if words.0 != text {
            words.0 = text;
        }
        v.set_if_neq(Visibility::Visible);
        return;
    }
    // sized by the window's shorter side: the same shape at any aspect ratio
    let node = Node { position_type: PositionType::Absolute, left: Val::VMin(2.0), top: Val::VMin(2.0), padding: UiRect::all(Val::VMin(1.5)), ..default() };
    commands.spawn((
        Panel,
        node,
        Text::new(text),
        TextFont { font_size: FontSize::VMin(2.6), ..default() },
        TextColor(Color::WHITE),
        TextLayout::no_wrap(),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        GlobalZIndex(i32::MAX - 3),
        Pickable::IGNORE,
    ));
}

/// The panel's words: a title, then [`ROWS`] lines around the selected one, marked.
fn menu_text(d: &CharacterData, sel: usize, playing: Option<Playing>) -> String {
    let list = entries(d);
    let mut s = format!("MOD TEST  {} of {}  (play paused)\n", (sel + 1).min(list.len()), list.len());
    let first = sel.saturating_sub(ROWS / 2).min(list.len().saturating_sub(ROWS));
    for (k, e) in list.iter().enumerate().skip(first).take(ROWS) {
        let held = matches!(playing, Some(Playing::Weights(p, _)) if p == *e);
        s += &format!("{} {}\n", if k == sel { ">" } else { " " }, label(d, *e, held));
    }
    s.trim_end().to_string()
}

/// The key bar's items for mod test mode: `free`, the free camera is on; `menu`, the menu is open.
pub fn items(bind: &Bindings, free: bool, menu: bool) -> Vec<Item> {
    let k = |a: Action| bind.key(a).unwrap_or_default();
    let mut v = Vec::new();
    if menu {
        v.push(Item { act: Act::Key, label: "Choose".into(), keys: vec!["Up".into(), "Down".into()], dim: [false; 2] });
        v.push(Item { act: Act::Key, label: "Play".into(), keys: vec!["Enter".into()], dim: [false; 2] });
    } else if free {
        v.push(Item { act: Act::Key, label: "Fly".into(), keys: vec![k(Action::Up), k(Action::Left), k(Action::Down), k(Action::Right)], dim: [false; 2] });
        v.push(legend::item(Act::Key, "Down / Up", &["Q", "E"]));
        v.push(legend::item(Act::Key, "Look", &["Mouse drag", "Arrows"]));
        v.push(legend::item(Act::Key, "Pad fly / look", &["L stick", "R stick"]));
    }
    v.push(legend::item(Act::Key, if free { "Match camera" } else { "Free camera (pauses)" }, &["F6"]));
    v.push(legend::item(Act::Key, if menu { "Close test menu" } else { "Test menu (pauses)" }, &["F7"]));
    v
}

/// Both binds in the bottom key bar: after the match's own key hints, or in place of them while either is up.
fn keys(t: Option<Res<ModTest>>, bind: Option<Res<Bindings>>, out: Option<ResMut<Legend>>) {
    let (Some(t), Some(bind), Some(mut out)) = (t, bind, out) else { return };
    let ours = items(&bind, t.free.is_some(), t.menu.is_some());
    if t.up() {
        out.one(Last::Keys, ours);
        return;
    }
    // only beside the match's key hints (not over the pause screen's or the result screen's legend)
    match out.0.first_mut() {
        None => out.one(Last::Keys, ours),
        Some(g) if g.items.iter().any(|i| i.act == Act::Key && i.label == "Pause") => g.items.extend(ours),
        Some(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both binds show in the key bar, and what they say follows what's up.
    #[test]
    fn key_bar_shows_both_binds() {
        let (b, _) = Bindings::parse("");
        let line = |free, menu| items(&b, free, menu).into_iter().map(|i| format!("{} {}", i.label, i.keys.join(" "))).collect::<Vec<_>>();
        assert_eq!(line(false, false), ["Free camera (pauses) F6", "Test menu (pauses) F7"]);
        assert_eq!(line(true, false), ["Fly W A S D", "Down / Up Q E", "Look Mouse drag Arrows", "Pad fly / look L stick R stick", "Match camera F6", "Test menu (pauses) F7"]);
        assert_eq!(line(false, true), ["Choose Up Down", "Play Enter", "Free camera (pauses) F6", "Close test menu F7"]);
    }

    #[test]
    fn motion_names_say_the_emotes() {
        assert_eq!(motion_name(0x2c), "won point (re_gu, emote 3) 0x2c");
        assert_eq!(motion_name(0x31), "team reaction 1 0x31");
    }
}
