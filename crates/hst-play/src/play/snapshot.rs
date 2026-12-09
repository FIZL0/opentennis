//! The match state you can copy and hash (M2c), for rollback (save → re-simulate → restore) and desync checks.
//!
//! `Game` is the per-tick state; its per-match constants (trajectory tables, `CharacterData`, the collision world…)
//! sit in it behind [`Const`], shared between copies and left out of the hash. A [`Snapshot`] adds what the tick keeps
//! outside `Game`: the pads (`TickPads`, the `Pads` latches), every rig's `Motion` (`played_out`/`held_ball` read the
//! players'; the umpire, walkers and creatures play theirs), and the `play/` modules' own tick state.
//!
//! [`state_hash`] is a 64-bit hash over `Game` (constants left out), the players' motions and the tick's pads, fed by
//! their values (B960: [`hash`]; floats by their bits, NaNs aside, which all hash alike). A desync's report keeps their
//! `Debug` text ([`state_text`]): Rust prints an f32 as its shortest round-trip decimal, so different bits print
//! differently. It leaves out `Game`'s pure cosmetics (B744: [`Cosmetic`]).

use super::{Figure, Game, Pads, tick_input::TickPads};
use hst_sim::rng::Mt;
use crate::character::{Motion, Rig};
use bevy::prelude::*;
use std::fmt::{self, Write};
use std::sync::Arc;

mod hash;

/// A per-match constant inside `Game`: copies share it, the hash skips it. Only setup (and a mod's overrides) write
/// it, before any copy exists. A resync's state goes without them (`None` until `decode` puts the local ones in).
pub(super) struct Const<T>(Option<Arc<T>>);

impl<T: Default> Default for Const<T> {
    fn default() -> Self {
        Const(Some(Arc::default()))
    }
}

impl<T> Clone for Const<T> {
    fn clone(&self) -> Self {
        Const(self.0.clone())
    }
}

impl<T> std::ops::Deref for Const<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.0.as_deref().expect("a per-match constant left out of a resync (snapshot::decode)")
    }
}

impl<T> std::ops::DerefMut for Const<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::get_mut(self.0.as_mut().expect("a per-match constant")).expect("a per-match constant written after a snapshot was taken")
    }
}

impl<T: Clone> Const<T> {
    /// The one constant a tick changes (P134: `Game::world`, whose carts' wheels turn; their clocks are hashed in
    /// `Game::carts` instead): copied first when a snapshot shares it.
    pub(super) fn make_mut(&mut self) -> &mut T {
        Arc::make_mut(self.0.as_mut().expect("a per-match constant"))
    }
}

impl<T> fmt::Debug for Const<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("_")
    }
}

impl<T> From<T> for Const<T> {
    fn from(t: T) -> Self {
        Const(Some(Arc::new(t)))
    }
}

impl<T> serde::Serialize for Const<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_unit()
    }
}

impl<'de, T> serde::Deserialize<'de> for Const<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        <()>::deserialize(d).map(|()| Const(None))
    }
}

/// FNV-1a over everything written to it.
struct Fnv(u64);

impl Write for Fnv {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
        Ok(())
    }
}

/// The match's 64-bit state hash this tick: `Game` without its constants, the players' motions, the tick's pads.
/// B960: from their values ([`hash`]), not their text: the text took ~100 µs to write each hashed tick; a desync's
/// report writes it from the kept state only then.
pub fn state_hash(w: &mut World) -> u64 {
    with_state(w, |game, figures, pads| {
        let mut h = hash::State::default();
        h.add(&(game, figures, pads));
        h.finish()
    })
}

pub fn fnv(text: &str) -> u64 {
    let mut h = Fnv(0xcbf2_9ce4_8422_2325);
    let _ = h.write_str(text);
    h.0
}

/// What `state_hash` hashes, as text (a desync's report keeps it, to diff the machines').
pub fn state_text(w: &mut World) -> String {
    with_state(w, |game, figures, pads| format!("{game:?}{figures:?}{pads:?}"))
}

/// `f` of what the state hash covers. A motion's drawn clock goes as its gameplay one (B556): it runs a mod's own
/// clip, which a peer without the mod's looks doesn't have, and only draws. B744: `Game`'s pure cosmetics
/// ([`Cosmetic`]) are left out, so they can't split an online match.
fn with_state<T>(w: &mut World, f: impl FnOnce(Option<&Game>, &[(usize, Motion)], Option<&TickPads>) -> T) -> T {
    let cosmetic = w.get_resource_mut::<Game>().map(|mut g| Cosmetic::take(g.bypass_change_detection()));
    let mut figures: Vec<_> = w.query::<(&Figure, &Motion)>().iter(w).map(|(f, m)| (f.0, Motion { drawn: m.clock, drawn_prev: m.prev, ..*m })).collect();
    figures.sort_by_key(|f| f.0);
    let out = f(w.get_resource::<Game>(), &figures, w.get_resource::<TickPads>());
    if let (Some(c), Some(mut g)) = (cosmetic, w.get_resource_mut::<Game>()) {
        c.put(g.bypass_change_detection());
    }
    out
}

/// B744: the pure cosmetics in `Game`, which the state text (the online hash) leaves out: the court's generator
/// (spectators, gallery, emitters), the sound manager's (hit keys, bounces, footstep dust, hit sparks, debris), the
/// lens flare's rays and the hit sparks' kept generator, and what only they and the sound system feed: the sound
/// queues, the ambient emitters, the gallery with its cheers and the applause it takes. None of them is read back by
/// gameplay, and none of their draws calls `rand()` or the shared or AI generator, so a machine whose cosmetics went
/// another way still plays the same match. Each machine keeps its own (`save`/`restore` still copy them, so a local
/// rollback re-runs them alike); a resync sends them along. What the original's cosmetics draw from `rand()` (the
/// clouds, the flare's ticks, the court's and the sound manager's reseeds) and from the shared generator (shouts,
/// voices) seeds gameplay too, so those draws stay in the hash, as the original makes them.
#[derive(Debug)]
struct Cosmetic {
    court: Mt,
    sound: Mt,
    flare: hst_sim::rng::Flare,
    respark: Option<Mt>,
    sounds: Vec<(hst_sim::sound::Play, hst_sim::ball::V3)>,
    whooshes: Vec<(u32, usize, hst_sim::sound::Play)>,
    emitters: Vec<hst_sim::npc::Emitter>,
    gallery: hst_sim::sound::Gallery,
    cheers: Vec<(hst_sim::sound::Play, i32)>,
    applause: Option<hst_sim::sound::Reaction>,
}

impl Cosmetic {
    /// Out of `g`, blanks left in their place.
    fn take(g: &mut Game) -> Cosmetic {
        let blank = || Mt::from_words([0; 624], 0);
        Cosmetic {
            court: std::mem::replace(&mut g.rng.court, blank()),
            sound: std::mem::replace(&mut g.rng.sound, blank()),
            flare: std::mem::take(&mut g.rng.flare),
            respark: g.respark.take(),
            sounds: std::mem::take(&mut g.sounds),
            whooshes: std::mem::take(&mut g.whooshes),
            emitters: std::mem::take(&mut g.emitters),
            gallery: std::mem::take(&mut g.gallery),
            cheers: std::mem::take(&mut g.cheers),
            applause: g.applause.take(),
        }
    }

    /// Back into `g`.
    fn put(self, g: &mut Game) {
        (g.rng.court, g.rng.sound, g.rng.flare, g.respark) = (self.court, self.sound, self.flare, self.respark);
        (g.sounds, g.whooshes, g.emitters, g.gallery, g.cheers, g.applause) = (self.sounds, self.whooshes, self.emitters, self.gallery, self.cheers, self.applause);
    }
}

/// The cosmetics `state_text` leaves out, as text (tests: a rollback must still re-run them alike on one machine).
#[cfg(test)]
pub fn cosmetic_text(w: &mut World) -> String {
    let Some(mut g) = w.get_resource_mut::<Game>() else { return String::new() };
    let c = Cosmetic::take(g.bypass_change_detection());
    let text = format!("{c:?}");
    c.put(g.bypass_change_detection());
    text
}

/// Everything a match tick reads and writes, copied.
pub struct Snapshot {
    game: Option<Game>,
    pads: Option<Pads>,
    tick: Option<TickPads>,
    motions: Vec<(Entity, Motion)>,
    modules: Vec<Box<dyn Fn(&mut World) + Send + Sync>>,
}

// A `play/` module's tick state for a resync (`encode`), in hst-base beside `effects` and `weather`'s
pub(crate) use hst_base::Wire;

/// A walk over the `play/` modules' tick state, a resource at a time (`save` copies, `encode`/`decode` bytes).
trait Each {
    fn one<R: Wire>(&mut self);
}

/// The `play/` modules' tick state.
fn modules(e: &mut impl Each) {
    // the instant replay's recorder and cameras
    e.one::<super::instant_replay::Recorder>();
    e.one::<super::replay_camera::ReplayCamera>();
    e.one::<super::cutaway::Director>();
    e.one::<super::foot_fx::FootFx>();
    e.one::<super::match_stats::Serving>();
    e.one::<super::panel::Clock>();
    e.one::<super::surprise::Pops>();
    e.one::<crate::weather::Weather>();
    e.one::<super::reaction_voices::Frames>();
    e.one::<super::bodyhit::Hits>();
    e.one::<super::npcs::Npcs>();
    e.one::<super::popups::Calls>();
    // the change-ends glide writes the camera (in the hash) from its last view: a rollback mid-glide desynced (B154)
    e.one::<super::change_ends::Swing>();
    e.one::<super::replay_pace::Pace>();
    e.one::<super::bodyhit::Posed>();
    e.one::<super::look::Looks>();
    // the effects: the hit sparks draw the sound generator while they live
    e.one::<crate::effects::Impacts>();
    e.one::<crate::effects::HitSparks>();
    e.one::<crate::effects::BallFlight>();
    e.one::<crate::effects::BallBounce>();
    e.one::<crate::effects::LandingMarks>();
    // the sounds' tick number and timers (what was played stays: `heard`)
    e.one::<super::heard::Heard>();
    // B742: the weather the clouds were last made for, which lives outside the world (`crate::sky_made`)
    e.one::<CloudsMade>();
}

/// `crate::sky_made` as a resource, so the module walk copies and encodes it: refreshed before a save or an encode
/// (`mirror`), put back after a restore or a decode (`put_back`).
#[derive(Resource, Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct CloudsMade(Option<u8>);

impl Wire for CloudsMade {}

fn mirror(w: &mut World) {
    w.insert_resource(CloudsMade(crate::sky_made()));
}

fn put_back(w: &World) {
    if let Some(&CloudsMade(Some(made))) = w.get_resource::<CloudsMade>() {
        crate::set_sky_made(made);
    }
}

/// Each resource the match has, to be copied back as it was.
struct Keep<'a>(&'a World, Vec<Box<dyn Fn(&mut World) + Send + Sync>>);

impl Each for Keep<'_> {
    fn one<R: Wire>(&mut self) {
        if let Some(r) = self.0.get_resource::<R>().cloned() {
            self.1.push(Box::new(move |w| w.insert_resource(r.clone())));
        }
    }
}

pub fn save(w: &mut World) -> Snapshot {
    mirror(w);
    Snapshot {
        game: w.get_resource::<Game>().cloned(),
        pads: w.get_resource::<Pads>().cloned(),
        tick: w.get_resource::<TickPads>().cloned(),
        motions: w.query_filtered::<(Entity, &Motion), With<Rig>>().iter(w).map(|(e, m)| (e, *m)).collect(),
        modules: {
            let mut k = Keep(w, Vec::new());
            modules(&mut k);
            k.1
        },
    }
}

pub fn restore(w: &mut World, s: &Snapshot) {
    if let Some(g) = &s.game {
        w.insert_resource(g.clone());
    }
    if let Some(p) = &s.pads {
        // B196: who's human stays as it is now (a restart changes it: an older copy, e.g. the instant replay's serve
        // set-up, mustn't bring the old seats back)
        let seats = w.get_resource::<Pads>().map_or(p.seats, |now| now.seats);
        w.insert_resource(Pads { seats, ..p.clone() });
    }
    if let Some(t) = &s.tick {
        w.insert_resource(t.clone());
    }
    for (e, m) in &s.motions {
        if let Some(mut now) = w.get_mut::<Motion>(*e) {
            *now = *m;
        }
    }
    s.modules.iter().for_each(|put| put(w));
    put_back(w);
}

/// Each resource as bincode (`None`: the match hasn't it).
struct Enc<'a>(&'a World, Vec<Option<Vec<u8>>>);

impl Each for Enc<'_> {
    fn one<R: Wire>(&mut self) {
        self.1.push(self.0.get_resource::<R>().map(|r| bincode::serialize(r).unwrap()));
    }
}

/// `Enc`'s parts back into the world.
struct Dec<'a>(&'a mut World, std::vec::IntoIter<Option<Vec<u8>>>, Result<(), String>);

impl Each for Dec<'_> {
    fn one<R: Wire>(&mut self) {
        match self.1.next().flatten().map(|b| bincode::deserialize::<R>(&b)) {
            Some(Ok(mut r)) => {
                if let Some(l) = self.0.get_resource::<R>() {
                    r.local(l);
                }
                self.0.insert_resource(r)
            }
            Some(Err(e)) => self.2 = Err(format!("{}: {e}", std::any::type_name::<R>())),
            None => drop(self.0.remove_resource::<R>()),
        }
    }
}

/// The match state for another machine (B154b's resync): what `save` keeps, as bytes, the entities by `Figure` (the
/// players' motions; the umpire's, walkers' and creatures' stay as they are) and the devices' latches (`Pads`) left
/// out. An instant replay's pads still to play go along (only while one plays: else each tick brings its own), and the
/// state its serve set-up kept (the replay puts it back), encoded the same way.
pub fn encode(w: &mut World) -> Vec<u8> {
    let serve = super::instant_replay::serve(w).map(|s| {
        let now = save(w);
        restore(w, &s);
        let b = encode_now(w);
        restore(w, &now);
        b
    });
    bincode::serialize(&(encode_now(w), serve)).unwrap()
}

/// `encode`'s state into this match: the per-match constants (`Const`) stay this machine's own.
pub fn decode(w: &mut World, bytes: &[u8]) -> Result<(), String> {
    let (now, serve): (Vec<u8>, Option<Vec<u8>>) = bincode::deserialize(bytes).map_err(|e| e.to_string())?;
    let serve = match serve {
        Some(b) => {
            let here = save(w);
            decode_now(w, &b)?;
            let s = save(w);
            restore(w, &here);
            Some(Arc::new(s))
        }
        None => None,
    };
    decode_now(w, &now)?;
    super::instant_replay::set_serve(w, serve);
    Ok(())
}

fn encode_now(w: &mut World) -> Vec<u8> {
    mirror(w);
    let mut figures: Vec<_> = w.query::<(&Figure, &Motion)>().iter(w).map(|(f, m)| (f.0, *m)).collect();
    figures.sort_by_key(|f| f.0);
    let replay = super::instant_replay::playing(w).then(|| w.get_resource::<super::tick_input::Replay>()).flatten();
    let mut e = Enc(w, vec![
        w.get_resource::<Game>().map(|g| bincode::serialize(g).unwrap()),
        w.get_resource::<TickPads>().map(|t| bincode::serialize(t).unwrap()),
        Some(bincode::serialize(&figures).unwrap()),
        replay.map(|r| bincode::serialize(r).unwrap()),
    ]);
    modules(&mut e);
    bincode::serialize(&e.1).unwrap()
}

fn decode_now(w: &mut World, bytes: &[u8]) -> Result<(), String> {
    let parts: Vec<Option<Vec<u8>>> = bincode::deserialize(bytes).map_err(|e| e.to_string())?;
    let mut parts = parts.into_iter();
    let mut next = || parts.next().flatten().ok_or("a part missing");
    let mut g: Game = bincode::deserialize(&next()?).map_err(|e| format!("Game: {e}"))?;
    let tick: TickPads = bincode::deserialize(&next()?).map_err(|e| format!("TickPads: {e}"))?;
    let figures: Vec<(usize, Motion)> = bincode::deserialize(&next()?).map_err(|e| format!("motions: {e}"))?;
    let replay = parts.next().flatten();
    let local = w.get_resource::<Game>().ok_or("no match")?;
    g.serve_tables = local.serve_tables.clone();
    g.specials = local.specials.clone();
    g.smash_tables = local.smash_tables.clone();
    g.rally_tables = local.rally_tables.clone();
    g.rally_records = local.rally_records.clone();
    g.timing = local.timing.clone();
    g.serve_data = local.serve_data.clone();
    g.world = local.world.clone();
    g.carts.adopt(&local.carts, &mut g.world.make_mut().0);
    g.pelvis = local.pelvis.clone();
    g.data = local.data.clone();
    w.insert_resource(g);
    w.insert_resource(tick);
    for (f, mut m) in w.query::<(&Figure, &mut Motion)>().iter_mut(w) {
        if let Some((_, theirs)) = figures.iter().find(|t| t.0 == f.0) {
            *m = *theirs;
        }
    }
    let mut d = Dec(w, parts.collect::<Vec<_>>().into_iter(), Ok(()));
    modules(&mut d);
    d.2?;
    put_back(w);
    if let Some(r) = replay {
        w.insert_resource(bincode::deserialize::<super::tick_input::Replay>(&r).map_err(|e| format!("Replay: {e}"))?);
    }
    Ok(())
}

/// Save → 300 ticks → restore → the same 300 ticks: the same hash every tick, on the app's singles match driven by
/// a PCSX2 recording's 1P pads (`fixtures/round1.bin`; needs the ISO at the repository root, skipped without).
#[cfg(test)]
mod tests {
    use super::super::*;
    use super::{restore, save, state_hash};
    use crate::{Args, GameSpace};

    const ISO: &str = hst_data::fixture::ISO_PATH;
    const FIXTURE: &str = "fixtures/round1.bin";
    /// T138: the MB one test match app peaks at alone, and a test that runs two of them side by side (sizes from T135/T137's
    /// measurements: up to 390 MB for one world through a rally, about 400 MB for two).
    const APP_MB: u32 = 390;
    const TWO_APPS_MB: u32 = 400;

    fn app() -> App {
        // T135: a heavy turn too (`heavy_tests`): these tests peak at 300-390 MB alone, and taking none they overlapped
        // freely with each other and the match tests, taking the test binary to 1.2 GB
        // T137: one of these worlds played through a rally peaks at about 320 MB; three snapshot tests at once held 1 GB
        // T138: a dozen of these tests building theirs at once took the test binary past 1 GB. A test with two apps takes
        // its bigger turn first.
        crate::play::heavy_tests::take(APP_MB);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.init_asset::<crate::gs::GsMaterial>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(Pads { seats: Some([true, false, false, false]), autoplay: false, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        // the modules keeping their own tick state; only the setup and fixed schedules run (no window, no sound)
        app.add_plugins((cutaway::plugin, bodyhit::plugin, surprise::plugin, reaction_voices::plugin, match_stats::plugin, panel::plugin, popups::plugin, npcs::plugin, foot_fx::plugin, weather::plugin, heard::plugin));
        app.add_systems(PostStartup, setup);
        app.add_systems(FixedUpdate, (remember, effects::tick, tick_input::systems(), control, simulate, start_effects, age_balloons, motions, character::tick, played_out, held_ball).chain());
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        app.world_mut().run_schedule(PostStartup);
        app
    }

    /// B71: every tiebreak point plays court, crowd and racket sounds like any other point. B576: and its score show
    /// chimes as the new points flash in.
    #[test]
    fn tiebreak_points_sound() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let (mut app, sound) = match_app(true);
        app.world_mut().resource_mut::<Game>().humans[0] = true;
        let (mut last, mut plays, mut tiebreak_points, mut chimes) = (String::new(), 0, 0, 0);
        for _ in 0..60 * 60 * 25 {
            let before = sound.plays();
            run(&mut app, &[[tick_input::IDLE; 4]]);
            let mut g = app.world_mut().resource_mut::<Game>();
            if g.post.as_ref().and_then(|p| p.show()).is_some_and(|s| s.tiebreak_chime()) {
                assert!(sound.plays() > before, "tiebreak chime didn't play");
                chimes += 1;
            }
            // the first game goes to the other side so the one-game match reaches a tiebreak at 1-1
            if g.score.games == [1, 0] && g.phase == Phase::Serve {
                g.score.games = [0, 1];
            }
            let now = format!("{:?} {:?}", g.score.points, g.score.games);
            if now != last {
                if g.score.tiebreak && !last.is_empty() {
                    assert!(sound.plays() > plays, "tiebreak point {now} played no sound");
                    tiebreak_points += 1;
                }
                (last, plays) = (now, sound.plays());
                if g.score.match_over {
                    break;
                }
            }
        }
        assert!(tiebreak_points > 3, "reached the tiebreak ({tiebreak_points} points)");
        assert!(chimes > 3, "tiebreak shows chimed ({chimes} of {tiebreak_points} points)");
    }

    /// A singles match on the disc, 1P a person (`autoplay`: a bot too), its sound the test's.
    fn match_app(autoplay: bool) -> (App, crate::audio::Sound) {
        // T123: a heavy turn (`heavy_tests`): these match tests peak at 340-470 MB alone
        crate::play::heavy_tests::take(470);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.init_asset::<crate::gs::GsMaterial>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 1, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 1, pads: None });
        app.insert_resource(Pads { seats: Some([true, false, false, false]), autoplay, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_plugins((cutaway::plugin, bodyhit::plugin, surprise::plugin, reaction_voices::plugin, match_stats::plugin, panel::plugin, popups::plugin, npcs::plugin, foot_fx::plugin, weather::plugin, heard::plugin));
        app.add_systems(PostStartup, setup);
        app.add_systems(FixedUpdate, (remember, effects::tick, tick_input::systems(), control, simulate, start_effects, age_balloons, motions, character::tick, played_out, held_ball).chain());
        let mut iso = hst_data::fixture::iso().unwrap();
        let sound = crate::audio::Sound::test(&mut iso);
        app.insert_resource(crate::audio::court_bank(&mut iso, 1));
        app.insert_resource(crate::audio::GalleryBank(crate::audio::gallery_bank(&mut iso, 1, 0).map(std::sync::Arc::new)));
        app.insert_resource(sound.clone());
        app.add_systems(FixedUpdate, play_sounds.after(held_ball));
        app.add_plugins(instant_replay::plugin);
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        app.world_mut().run_schedule(PostStartup);
        (app, sound)
    }

    /// An online seat handed to a bot (its player gone, `recover`) plays on in the point it takes over: mid-rally
    /// with the ball coming at it, and in the serve, serving or receiving.
    #[test]
    fn a_bot_taking_over_plays_on() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        for case in ["rally", "receive", "serve"] {
            let (mut app, _) = match_app(true);
            let (mut person, mut back, mut returned, mut t) = (false, false, false, 0);
            for _ in 0..60 * 60 * 3 {
                run(&mut app, &[[tick_input::IDLE; 4]]);
                let (rally, serve, hitter, shots, server) = {
                    let g = app.world().resource::<Game>();
                    (g.phase == Phase::Rally, g.phase == Phase::Serve, g.last_hitter, g.shots, g.score.server)
                };
                let start = match case {
                    "rally" => rally && hitter == 0 && shots >= 2,
                    "receive" => serve && server == 1,
                    _ => serve && server == 0,
                };
                if !person && start {
                    app.world_mut().resource_mut::<Pads>().autoplay = false;
                    person = true;
                }
                t += person as u32;
                let hand = match case {
                    "rally" => hitter == 1,
                    _ => t == 30,
                };
                if person && !back && hand {
                    app.world_mut().resource_mut::<Pads>().autoplay = true;
                    (back, t) = (true, 0);
                } else if back && hitter == 0 && (case != "rally" || t > 0) {
                    returned = true;
                    break;
                }
                if person && !back && !rally && !serve {
                    // the point ended before the hand-over (1P's own side won it): give the seat back, another point
                    app.world_mut().resource_mut::<Pads>().autoplay = true;
                    (person, t) = (false, 0);
                    continue;
                }
                if back && !rally && !serve {
                    // the other side's error (a fault, say): 1P had nothing to play, another point
                    if app.world().resource::<Game>().post_winner == 0 {
                        (person, back, t) = (false, false, 0);
                        continue;
                    }
                    break;
                }
            }
            assert!(back, "{case}: 1P handed over");
            assert!(returned, "{case}: the bot played on");
        }
    }

    fn run(app: &mut App, pads: &[[hst_sim::replay::Pad; 4]]) -> Vec<u64> {
        pads.iter()
            .map(|p| {
                app.insert_resource(tick_input::Replay([*p].into()));
                app.world_mut().run_schedule(FixedUpdate);
                state_hash(app.world_mut())
            })
            .collect()
    }

    /// The drawing entities and materials of the landing markers and the call pop-ups.
    fn views(w: &bevy::prelude::World) -> Vec<(Entity, usize)> {
        let marks = w.resource::<effects::LandingMarks>().views().map(|v| (v.root, v.materials.len()));
        marks.into_iter().chain(w.resource::<popups::Calls>().views()).collect()
    }

    /// B556: a resync's state keeps this machine's own marker and call-model entities and materials (they went as
    /// the host's entities with none: no red or yellow landing marker after a resync).
    #[test]
    fn a_resync_keeps_the_local_marker_views() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = app();
        run(&mut app, &[[tick_input::IDLE; 4]; 30]);
        let before = views(app.world());
        assert!(before.iter().all(|&(_, m)| m > 0), "{before:?}");
        // the state as a machine sends it (its materials never go on the wire)
        let data = super::encode(app.world_mut());
        super::decode(app.world_mut(), &data).unwrap();
        assert_eq!(views(app.world()), before);
    }

    /// B960: the state hash (from the values) and the state text (the report's) see the same changes: over a
    /// match, the hash changes on exactly the ticks the text does, and a restore brings both back.
    #[test]
    fn state_hash_follows_the_text() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = app();
        let mut last = (state_hash(app.world_mut()), super::state_text(app.world_mut()));
        let (mut changed, mut same) = (0, 0);
        for t in 0..600 {
            let s = save(app.world_mut());
            run(&mut app, &[[tick_input::IDLE; 4]]);
            let now = (state_hash(app.world_mut()), super::state_text(app.world_mut()));
            assert_eq!(now.0 != last.0, now.1 != last.1, "tick {t}: the hash and the text disagree on a change");
            *if now.1 != last.1 { &mut changed } else { &mut same } += 1;
            restore(app.world_mut(), &s);
            assert_eq!((state_hash(app.world_mut()), super::state_text(app.world_mut())), last, "tick {t}: restore");
            run(&mut app, &[[tick_input::IDLE; 4]]);
            last = now;
        }
        assert!(changed > 500, "{changed} changes, {same} unchanged");
    }

    #[test]
    fn save_run_restore_rerun() {
        let (Ok(data), true) = (hst_data::fixture::read(FIXTURE), hst_data::fixture::has_iso()) else {
            return;
        };
        let pads: Vec<_> = hst_sim::replay::frames(&data).iter().take(1200).map(|f| [tick_input::recorded(f.pad(0)), tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]).collect();
        let mut app = app();
        // into the rally, then save, 300 ticks, restore, the same 300 again
        let mut at = 0;
        let mut last = None;
        for start in [300, 600, 900] {
            run(&mut app, &pads[at..start]);
            let s = save(app.world_mut());
            let before = state_hash(app.world_mut());
            let first = run(&mut app, &pads[start..start + 300]);
            restore(app.world_mut(), &s);
            assert_eq!(state_hash(app.world_mut()), before, "restore didn't bring the state back");
            let again = run(&mut app, &pads[start..start + 300]);
            assert_eq!(first, again, "re-running from the snapshot diverged");
            assert!(first.windows(2).any(|w| w[0] != w[1]), "the state never changed");
            at = start + 300;
            last = Some((s, first));
        }
        // other pads from the same snapshot: another match
        let (s, a) = last.unwrap();
        restore(app.world_mut(), &s);
        let b = run(&mut app, &[[tick_input::IDLE; 4]; 300]);
        assert_ne!(a, b, "the hash didn't see the input");
    }

    /// M2d: a rollback re-running the last 8 ticks every tick starts exactly the sounds a straight run starts, tick
    /// for tick, and ends in the same state.
    #[test]
    fn rerun_ticks_play_nothing_twice() {
        let (Ok(data), true) = (hst_data::fixture::read(FIXTURE), hst_data::fixture::has_iso()) else {
            return;
        };
        let pads: Vec<_> = hst_sim::replay::frames(&data).iter().take(900).map(|f| [tick_input::recorded(f.pad(0)), tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]).collect();
        // T137: two worlds at once peak at about 400 MB: the bigger turn first (`app` keeps the one held)
        crate::play::heavy_tests::take(TWO_APPS_MB);
        let sounding = || {
            let mut app = app();
            let mut iso = hst_data::fixture::iso().unwrap();
            let sound = crate::audio::Sound::test(&mut iso);
            // the test's court 0 has no sounds: court 1's
            app.insert_resource(crate::audio::court_bank(&mut iso, 1));
            app.insert_resource(crate::audio::GalleryBank(crate::audio::gallery_bank(&mut iso, 1, 0).map(std::sync::Arc::new)));
            app.insert_resource(sound.clone());
            app.add_systems(FixedUpdate, play_sounds.after(held_ball));
            (app, sound)
        };
        let (mut a, sa) = sounding();
        let (mut b, sb) = sounding();
        let mut want = Vec::new();
        for p in &pads {
            run(&mut a, &[*p]);
            want.push(sa.plays());
        }
        // into the point, then every tick: back to 8 ticks ago and those 8 again
        run(&mut b, &pads[..300]);
        let mut snaps = std::collections::VecDeque::new();
        for t in 300..pads.len() {
            snaps.push_back(save(b.world_mut()));
            run(&mut b, &pads[t..=t]);
            if snaps.len() == 8 {
                restore(b.world_mut(), &snaps.pop_front().unwrap());
                run(&mut b, &pads[t - 7..=t]);
            }
            assert_eq!(sb.plays(), want[t], "tick {t}: sounds started {} times, a straight run {}", sb.plays(), want[t]);
        }
        assert!(want[pads.len() - 1] - want[299] > 15, "too few sounds to tell");
        assert_eq!(state_hash(a.world_mut()), state_hash(b.world_mut()), "the re-runs ended somewhere else");
    }

    /// B744: two machines on the same pads, the second's cosmetics sent another way (other court and sound
    /// generators, flare rays and gallery) and rolling the last 8 ticks back every tick: the state hashes match tick for
    /// tick while the cosmetics differ, and the second machine's rollbacks re-run its own cosmetics alike.
    #[test]
    fn a_rollback_with_other_cosmetics_keeps_the_hash() {
        let (Ok(data), true) = (hst_data::fixture::read(FIXTURE), hst_data::fixture::has_iso()) else {
            return;
        };
        let pads: Vec<_> = hst_sim::replay::frames(&data).iter().take(1200).map(|f| [tick_input::recorded(f.pad(0)), tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]).collect();
        // T137: two worlds at once peak at about 400 MB alone: the bigger turn first (`app` keeps the one held)
        crate::play::heavy_tests::take(TWO_APPS_MB);
        let (mut a, mut b) = (app(), app());
        assert_eq!(run(&mut a, &pads[..300]), run(&mut b, &pads[..300]));
        {
            let mut g = b.world_mut().resource_mut::<Game>();
            (0..7).for_each(|_| _ = g.rng.court.next());
            (0..3).for_each(|_| _ = g.rng.sound.next());
            g.rng.flare.bright = [0.5; 24];
            g.gallery = hst_sim::sound::Gallery::default();
        }
        let cosmetics = |a: &mut App, b: &mut App| super::cosmetic_text(a.world_mut()) != super::cosmetic_text(b.world_mut());
        assert!(cosmetics(&mut a, &mut b), "the cosmetics didn't change");
        let (mut differed, mut snaps) = (0, std::collections::VecDeque::new());
        for t in 300..pads.len() {
            let want = run(&mut a, &pads[t..=t]);
            snaps.push_back(save(b.world_mut()));
            let straight = run(&mut b, &pads[t..=t]);
            let looks = super::cosmetic_text(b.world_mut());
            if snaps.len() == 8 {
                restore(b.world_mut(), &snaps.pop_front().unwrap());
                run(&mut b, &pads[t - 7..t]);
                assert_eq!(run(&mut b, &pads[t..=t]), straight, "tick {t}: the rollback re-ran another state");
                assert_eq!(super::cosmetic_text(b.world_mut()), looks, "tick {t}: the rollback re-ran other cosmetics");
            }
            assert_eq!(straight, want, "tick {t}: the cosmetics split the hash");
            differed += cosmetics(&mut a, &mut b) as u32;
        }
        assert!(differed > 100, "the cosmetics differed only {differed} ticks");
        assert!(a.world().resource::<Game>().shots > 0, "no rally played");
    }

    /// B132: a press's approach runs exactly its planned frames, the search frame doesn't move (as the original,
    /// `context/b132`: N runs, then the stroke state on a frame of its own), and a planned approach locks.
    #[test]
    fn approach_runs_its_frames_then_locks() {
        let (Ok(data), true) = (hst_data::fixture::read(FIXTURE), hst_data::fixture::has_iso()) else {
            return;
        };
        let frames = hst_sim::replay::frames(&data);
        let mut app = app();
        let (mut planned, mut runs, mut approaches) = (None::<u32>, 0, 0);
        for f in &frames {
            let before = app.world().resource::<Game>().players[0];
            run(&mut app, &[[tick_input::recorded(f.pad(0)), tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]]);
            let p = app.world().resource::<Game>().players[0];
            let moved = p.pos != before.pos;
            match (before.pending, p.pending) {
                (None, Some(n)) if p.approach.is_some() => (planned, runs) = (Some(n + 1), moved as u32),
                (Some(0), None) if planned.is_some() => {
                    assert!(!moved, "the search frame moved the player");
                    assert_eq!(Some(runs), planned, "the approach ran {runs} frames, planned {planned:?}");
                    assert!(p.contact.is_some(), "an approach to a reached ball didn't lock");
                    (planned, approaches) = (None, approaches + 1);
                }
                (Some(_), Some(_)) => runs += moved as u32,
                _ => {}
            }
        }
        assert!(approaches > 0, "round1.bin ran no approach");
        eprintln!("{approaches} approaches");
    }

    /// B59: a whiff ends the run, so the first run frame after it counts the run from 0 (no dash carried over),
    /// as the original (`context/b59`: run 30 → 0 after the whiff; every freed whiff in the recordings, human and
    /// CPU, runs off from 0).
    #[test]
    fn run_restarts_after_a_whiff() {
        let (Ok(data), true) = (hst_data::fixture::read(FIXTURE), hst_data::fixture::has_iso()) else {
            return;
        };
        let mut app = app();
        let mut freed = 0;
        for f in &hst_sim::replay::frames(&data) {
            let before = app.world().resource::<Game>().players.clone();
            run(&mut app, &[[tick_input::recorded(f.pad(0)), tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]]);
            for (b, p) in before.iter().zip(&app.world().resource::<Game>().players) {
                if b.whiff.is_some() && p.whiff.is_none() && p.body.running {
                    assert_eq!(p.body.run, 0, "a run after a whiff carried its count on");
                    freed += 1;
                }
            }
        }
        assert!(freed > 0, "round1.bin ran off no whiff");
        eprintln!("{freed} runs off a whiff");
    }

    /// B173: the human's serve touches the net and drops on its own half: the computer receiver gives the ball up
    /// (no path for it, and the net-touch message holds it) and stands still until the next serve, as the original,
    /// instead of running on to the stand spot and locking a contact. The human's pads are a fixed random walk; its
    /// first net-touched serve comes within the 40000 ticks (seed 6: the AI's own path record (P11n1) moved seed 7's
    /// match past its net-touched serves).
    #[test]
    fn receiver_gives_up_a_net_touched_serve() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = app();
        let mut r = 6u64;
        let mut next = move || {
            r ^= r << 13; r ^= r >> 7; r ^= r << 17;
            r
        };
        let (mut stick, mut held) = ((0x80, 0x80), None);
        for _ in 0..40000 {
            let n = next();
            if n % 30 == 0 {
                stick = ((next() % 256) as u8, (next() % 256) as u8);
            }
            if n % 5 == 0 {
                stick = (0x80, 0x80);
            }
            let buttons = match next() % 12 {
                0 | 1 => 0x2000,
                2 => 0x8000,
                _ => 0,
            };
            let pad = hst_sim::replay::Pad { buttons, lx: stick.0, ly: stick.1, ..tick_input::IDLE };
            run(&mut app, &[[pad, tick_input::IDLE, tick_input::IDLE, tick_input::IDLE]]);
            let g = app.world().resource::<Game>();
            let b = g.players[1];
            if held.is_none() && g.shots == 1 && g.last_hitter == 0 && g.flight.special_contacts > 0 {
                held = Some(b.pos);
            }
            let Some(at) = held else { continue };
            // a let's re-serve, or a fault that ended the game (the players placed at the change of ends)
            if g.shots == 0 || matches!(g.phase, Phase::ChangeEnds(_)) {
                return;
            }
            assert_eq!(b.pos, at, "the receiver chased a net-touched serve");
            assert!(b.contact.is_none() && b.pending.is_none() && b.swing.is_none(), "the receiver went for it");
        }
        panic!("no net-touched serve by the human");
    }

    /// The sounds due this tick, as `play_sounds` gets them.
    #[derive(Resource, Default)]
    struct Due(Vec<hst_sim::sound::Play>);

    /// B598: a rally ball sent into the net mesh sounds the net (court bank program 2 key 2, `hst-sim`'s
    /// `net_sounds_match_the_game`) on the tick it touches, and the mixer starts it.
    #[test]
    fn a_net_touch_sounds() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let (mut app, sound) = match_app(true);
        app.init_resource::<Due>().add_systems(FixedUpdate, (|g: Res<Game>, mut d: ResMut<Due>| d.0 = g.sounds.iter().map(|s| s.0).collect()).after(held_ball).before(play_sounds));
        let mut sent = None;
        for t in 0..3000 {
            let g = app.world().resource::<Game>();
            if sent.is_none() && g.phase == Phase::Rally && g.shots >= 1 && g.flight.bounces == 0 && g.flight.ball.pos[2].abs() > 3.0 {
                let side = g.flight.ball.pos[2].signum();
                let mut g = app.world_mut().resource_mut::<Game>();
                // half a metre up, 1.5 m short of the net, heading straight into it
                g.flight.ball.pos = [0.0, -0.5, 1.5 * side];
                g.flight.ball.vel = [0.0, 0.0, -0.25 * side];
                sent = Some(t);
            }
            let (touched, plays) = (app.world().resource::<Game>().flight.special_contacts, sound.plays());
            run(&mut app, &[[tick_input::IDLE; 4]]);
            let g = app.world().resource::<Game>();
            if sent.is_some() && g.flight.special_contacts > touched {
                assert_eq!(g.flight.landing.1.id, 2, "not the net mesh");
                let due = &app.world().resource::<Due>().0;
                assert!(due.iter().any(|p| (p.slot, p.program, p.key) == (0, 2, 2)), "no net sound due: {due:?}");
                assert!(sound.plays() > plays, "the mixer started nothing");
                return;
            }
            assert!(sent.is_none_or(|s| t < s + 30), "the ball never reached the net");
        }
        panic!("no rally to send into the net");
    }
}

/// B742 (the iPhone 1.7.3 desync at tick 13410): the host's and the guest's states differed only in `rand()` and the
/// generators it seeds at a new point (court, sound, the flare). Their shared generators matched, so `rand()` was
/// alike up to the new point and split at the clouds' draws, between the shared and the court generator's seeds. A
/// rollback over a game's first point had re-run the point with the sky's weather already updated, so it skipped the
/// draws. Here the snapshot puts `Sky::made` back, and the re-run draws as the first run did.
#[cfg(test)]
mod b742 {
    use super::{restore, save};
    use bevy::prelude::*;
    use hst_sim::rng::{Mt, Rand, Rngs};

    fn sky() {
        let mut weathers = [0; hst_sim::weather::GAMES];
        weathers[1] = 2;
        crate::stage::TEST_SKY.with(|s| *s.borrow_mut() = Some(crate::Sky { weathers, fixed: None, made: 0, count: 4, rain: 6, draws: None }));
    }

    #[test]
    fn a_rollback_over_a_weather_change_draws_the_clouds_again() {
        sky();
        let mut w = World::new();
        let then = save(&mut w);
        let fresh = Rngs::new(Rand::default(), Mt::new(7));
        let (mut first, mut again, mut plain) = (fresh.clone(), fresh.clone(), fresh.clone());
        crate::point_clouds(&mut first, 1);
        assert_eq!(crate::sky_made(), Some(2));
        // the clouds' draws came between the two seeds: a point without them seeds the court generator differently
        plain.new_point();
        assert_ne!(format!("{:?}", first.court), format!("{:?}", plain.court));
        restore(&mut w, &then);
        assert_eq!(crate::sky_made(), Some(0));
        crate::point_clouds(&mut again, 1);
        assert_eq!(format!("{first:?}"), format!("{again:?}"));
    }
}
