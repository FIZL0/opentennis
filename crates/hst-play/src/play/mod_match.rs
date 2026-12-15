//! A standard mod (`crate::mods`) in a match slot: the donor's motions, trajectory tables, shot records, serve
//! and timing tables (the setup loads them by the donor's number), with the mod's own TParam.csv row (stats, aim,
//! reach and heights, smash window, power, timing stats, collision size), `ai_row` for the computer's
//! AIParam.csv row and second-toss pick, `hand`, and its voice bank (only its own takes, never the donor's: B181).

use std::sync::Arc;

use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::prelude::*;
use hst_data::iso::Iso;
use hst_sim::params::ShotParams;
use hst_sim::shot::{Bounds, Table};

use super::Game;
use crate::audio::SoundBank;
use crate::character::CharacterData;
use crate::mods::{self, MatchMod, Mod};

/// The mod's costume `outfit` (wrapping round its costume list).
pub(super) fn load(
    iso: &mut Iso,
    m: &Mod,
    outfit: usize,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    bindposes: &mut Assets<SkinnedMeshInverseBindposes>,
) -> Arc<CharacterData> {
    let mut d = if m.costumes.is_empty() {
        // an online mod whose looks this machine declined (M2i): its donor, hue-shifted (B641: never taken for a
        // stock character)
        let d = crate::preload::load_disc(iso, m.donor, outfit, meshes, materials, images, bindposes)
            .or_else(|_| crate::character::load_disc(iso, m.donor, 0, meshes, materials, images, bindposes))
            .unwrap_or_else(|e| panic!("mod {} stand-in: {e}", m.id));
        crate::mods_online::tint(&d, materials, images);
        d
    } else {
        crate::preload::load_mod(iso, m, outfit % m.costumes.len(), meshes, materials, images, bindposes).unwrap_or_else(|e| panic!("mod {}: {e}", m.id))
    };
    if let Some(sk) = &m.skeleton {
        // online: every peer poses the owner's skeleton for the game (contacts, toss, body hits), whatever it draws
        let mo = crate::character::disc_motions(iso, m.donor, sk, |_| None).unwrap_or_else(|e| panic!("mod {}: {e}", m.id));
        if d.visual.is_empty() {
            d.visual = std::mem::take(&mut d.motions);
        }
        (d.motions, d.paths, d.pelvis, d.arm, d.stance_ball, d.skeleton) = (mo.motions, mo.paths, mo.pelvis, mo.arm, mo.stance_ball, (**sk).clone());
        // B556: what it draws differs by peer, so the cameras frame it as the game plays it
        d.frame_gameplay = true;
        d.emote_ticks = m.emotes.iter().flatten().cloned().collect();
    }
    // B596: its emotes cycle over its own takes, the owner's count online (the same on every peer)
    d.voice_takes = mods::voice_takes(m).into_iter().collect();
    Arc::new(d)
}

/// Player `i`'s TParam.csv row: the mod's in its slot, else character `c`'s.
pub(super) fn row(iso: &mut Iso, mm: Option<&MatchMod>, i: usize, c: usize) -> Vec<String> {
    match mm.and_then(|m| m.get(i)) {
        Some(m) => mods::tparam(iso, m).unwrap_or_else(|e| panic!("mod {}: {e}", m.id)),
        None => super::tparam(iso, c),
    }
}

/// Player `i`, set up as the mod's donor, takes the mod's row, AI row, hand, voices and §6 `shots`.
pub(super) fn apply(g: &mut Game, i: usize, iso: &mut Iso, params: &ShotParams, m: &Mod, outfit: usize, voices: &mut [Option<Arc<SoundBank>>]) {
    shots(g, i, iso, params, m);
    power(g, i, m);
    let row = mods::tparam(iso, m).unwrap_or_else(|e| panic!("mod {}: {e}", m.id));
    let cells = |k: usize| -> Vec<f32> { row[k].split('/').map(|v| v.trim().parse().expect("TParam number")).collect() };
    let doubles = g.players.len() == 4;
    let p = &mut g.players[i];
    p.hand = m.hand;
    // a mod's §6 `run_speed` paces its run (1: the row's own speed)
    p.stats = super::stats_of(&row).paced(m.build.run);
    p.body.stamina = p.stats.stamina;
    // ponytail: the AI row's costume level is the slot's `--outfits` number, as a disc character's
    p.ai = super::ai_params(iso, m.ai_row, outfit, doubles);
    p.ai_second = super::ai_second_toss(iso, m.ai_row);
    g.aim_stats[i] = super::aim_of(&row);
    g.finish.power[i] = [13, 14].map(|k| row[k].parse().expect("TParam power"));
    let smash = cells(64);
    g.smash_heights[i] = [smash[0] / 100.0, smash[1] / 100.0];
    g.reaches[i] = super::reach_of(&g.reach, &row, m.hand);
    g.under_min[i] = hst_sim::player::ReachStats::from_tparam(&row.join(",")).under_min;
    g.timing[i].restat(&row);
    let n = g.players.len();
    g.swing_pace.resize(n, 1.0);
    g.swing_pace[i] = m.build.swing;
    // B181: a mod character speaks only its own takes; a program it has no wav for, or a mod with no voice, is silent
    // (never its donor's). A costume pack is its disc character and keeps that voice, as a disc-body mod its donor's (M11).
    if m.disc_voice().is_none() {
        voices[i] = mods::voice(m).map(Arc::new);
    }
}

/// §6 `shots`: each shot class another disc character's tables, records and timing variants (the setup loaded the
/// donor's).
fn shots(g: &mut Game, i: usize, iso: &mut Iso, params: &ShotParams, m: &Mod) {
    use hst_sim::params::record_of;
    let [serve, stroke, volley, smash] = m.build.shots.map(|c| c.map(usize::from).filter(|&c| c != m.donor));
    if let Some(c) = serve {
        g.serve_tables[i] = super::serve_tables(iso, params, c);
        g.specials[i] = super::serve_specials(iso, params, c);
    }
    for (class, c) in [(1, stroke), (2, volley)] {
        let Some(c) = c else { continue };
        let [strokes, volleys] = super::rally_tables(iso, c);
        g.rally_tables[i][class - 1] = if class == 1 { strokes } else { volleys };
        g.rally_records[i][class - 1] = std::array::from_fn(|k| params.record(class, k, record_of(c)).try_into().unwrap());
        g.timing[i].take(class, super::timing::load(iso, params, c));
    }
    if let Some(c) = smash {
        g.smash_tables[i] = super::character_tables(iso, c, "B", "smsh", "", 2);
        g.smash_spins[i] = std::array::from_fn(|k| hst_sim::params::spin(params.record(3, k, record_of(c))));
    }
}

/// How a generated table's cells get their launch spin: one record spin (serves, smashes), or a stroke's or volley's
/// record shaped by the hit (`params::rally_spin`).
#[derive(Clone, Copy)]
enum Spin {
    Fixed(f32),
    Rally([f32; 13], u8, i32),
}

impl Spin {
    /// The launch spin from `hit` to `target` with the record spin moved by `change` degrees (§6 `arc`).
    fn at(&self, hit: [f32; 3], target: [f32; 3], change: f32) -> f32 {
        match *self {
            Spin::Fixed(s) => moved(s, change),
            Spin::Rally(rec, class, kind) => hst_sim::params::rally_spin(&moved_record(rec, change), class as usize, kind as usize, hit, target).0,
        }
    }
}

/// Launch spin `s` (radians) moved by `change` degrees.
fn moved(s: f32, change: f32) -> f32 {
    if change == 0.0 { s } else { (hst_sim::ps2::F(s) + hst_sim::ps2::F(change) * hst_sim::lines::DEG).0 }
}

/// Shot record `rec` with its launch spin moved by `change` degrees.
fn moved_record(mut rec: [f32; 13], change: f32) -> [f32; 13] {
    if change != 0.0 {
        let s = &mut rec[hst_sim::params::field::SPIN];
        *s = (hst_sim::ps2::F(*s) + change).0;
    }
    rec
}

/// One table to generate: (character, table, power bits, arc bits) names it in the cache.
struct Job {
    key: (usize, String, u32, u32),
    table: Table,
    bounds: Bounds,
    spin: Spin,
}

/// Generated tables built so far this run, with their spin change (a second match with the same mod loads at once).
type Built = (Table, f32);
static GENERATED: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<(usize, String, u32, u32), Built>>> = std::sync::LazyLock::new(Default::default);

/// Every table generated so far this run, by its cache key, in build order (tests: none of a match's own while it
/// plays). A log of keys rather than a count, so a test can tell its own match's builds from those of matches other
/// tests set up at the same time.
static BUILT: std::sync::Mutex<Vec<(usize, String, u32, u32)>> = std::sync::Mutex::new(Vec::new());

/// `jobs`' tables and spin changes, from the cache or built side by side on threads (the build is pure, so any order
/// gives the same bits).
fn generate(jobs: Vec<Job>) -> Vec<Built> {
    let build = |j: &Job| {
        BUILT.lock().unwrap().push(j.key.clone());
        let (power, arc) = (f32::from_bits(j.key.2), f32::from_bits(j.key.3));
        let change = j.table.arc_spin(&j.bounds, power, arc, |hit, target, d| j.spin.at(hit, target, d));
        (j.table.shaped(&j.bounds, power, |hit, target| j.spin.at(hit, target, 0.0), |hit, target| j.spin.at(hit, target, change)), change)
    };
    let cached: Vec<Option<Built>> = {
        let c = GENERATED.lock().unwrap();
        jobs.iter().map(|j| c.get(&j.key).cloned()).collect()
    };
    let todo: Vec<&Job> = jobs.iter().zip(&cached).filter(|(_, c)| c.is_none()).map(|(j, _)| j).collect();
    #[cfg(not(target_arch = "wasm32"))]
    let built: Vec<Built> = std::thread::scope(|s| todo.iter().map(|j| s.spawn(|| build(j))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    #[cfg(target_arch = "wasm32")]
    let built: Vec<Built> = todo.iter().map(|j| build(j)).collect();
    let mut c = GENERATED.lock().unwrap();
    for (j, t) in todo.iter().zip(&built) {
        c.insert(j.key.clone(), t.clone());
    }
    let mut built = built.into_iter();
    cached.into_iter().map(|t| t.unwrap_or_else(|| built.next().unwrap())).collect()
}

/// §6 `shots` `power` and `arc`: every table a shaped class launches from, regenerated (`Table::shaped`), and its
/// launch spin moved by the table's change: serves (not the underhand), strokes and volleys (topspin, slice, flat
/// and their timing variants; lobs and drops stay the stock touch shots) and smashes. Stock characters never come
/// here.
fn power(g: &mut Game, i: usize, m: &Mod) {
    use hst_sim::shot::{class, kind};
    let (power, arc) = (m.build.power, m.build.arc);
    let shaped = |c: u8| power[c as usize] != 1.0 || arc[c as usize] != 1.0;
    if ![0, 1, 2, 3].into_iter().any(shaped) {
        return;
    }
    let from = |k: usize| m.build.shots[k].map_or(m.donor, usize::from);
    let radius = hst_sim::ball::Params::default().radius;
    let mut jobs = vec![];
    let mut job = |c: usize, name: String, table: &Table, bounds: Bounds, spin: Spin, class: u8| {
        let key = (c, name, power[class as usize].to_bits(), arc[class as usize].to_bits());
        jobs.push(Job { key, table: table.clone(), bounds, spin })
    };
    if shaped(class::SERVE) {
        let c = from(0);
        for (weak, set) in g.serve_tables[i].iter().enumerate() {
            for (k, (t, spin, _)) in set.iter().enumerate().filter(|&(k, _)| k as i32 != kind::UNDERHAND) {
                job(c, format!("serv{k}_{weak}"), t, Bounds::serve(false, radius), Spin::Fixed(*spin), class::SERVE);
            }
        }
        if let Some((t, spin, _)) = &g.specials[i].1 {
            job(c, "serv1_up1".into(), t, Bounds::serve(false, radius), Spin::Fixed(*spin), class::SERVE);
        }
    }
    const RALLY: [i32; 3] = [kind::TOPSPIN, kind::SLICE, kind::FLAT];
    let bounds = |class: u8, k: i32| if class == class::STROKE { Bounds::stroke(k, 0.0) } else { Bounds::volley(k, 0.0) };
    for class in [class::STROKE, class::VOLLEY] {
        if !shaped(class) {
            continue;
        }
        let n = class as usize - 1;
        for k in RALLY {
            let rec = g.rally_records[i][n][k as usize];
            job(from(class as usize), format!("{class}_{k}"), &g.rally_tables[i][n][k as usize], bounds(class, k), Spin::Rally(rec, class, k), class);
        }
        g.timing[i].regenerate(class as usize, |k, v, t, rec| {
            RALLY.contains(&(k as i32)).then(|| job(from(class as usize), format!("{class}_{k}_v{v}"), t, bounds(class, k as i32), Spin::Rally(*rec, class, k as i32), class));
            None
        });
    }
    if shaped(class::SMASH) {
        for (k, t) in g.smash_tables[i].iter().enumerate() {
            job(from(3), format!("smsh{k}"), t, Bounds::smash(k as i32), Spin::Fixed(g.smash_spins[i][k]), class::SMASH);
        }
    }
    let mut made = generate(jobs).into_iter();
    // back in the order they were queued
    if shaped(class::SERVE) {
        for set in g.serve_tables[i].iter_mut() {
            for (_, (t, spin, _)) in set.iter_mut().enumerate().filter(|&(k, _)| k as i32 != kind::UNDERHAND) {
                let change;
                (*t, change) = made.next().unwrap();
                *spin = moved(*spin, change);
            }
        }
        if let Some((t, spin, _)) = &mut g.specials[i].1 {
            let change;
            (*t, change) = made.next().unwrap();
            *spin = moved(*spin, change);
        }
    }
    for class in [class::STROKE, class::VOLLEY] {
        if !shaped(class) {
            continue;
        }
        let n = class as usize - 1;
        for k in RALLY {
            let change;
            (g.rally_tables[i][n][k as usize], change) = made.next().unwrap();
            let rec = &mut g.rally_records[i][n][k as usize];
            *rec = moved_record(*rec, change);
        }
        g.timing[i].regenerate(class as usize, |k, _, _, rec| {
            RALLY.contains(&(k as i32)).then(|| {
                let (t, change) = made.next().unwrap();
                *rec = moved_record(*rec, change);
                t
            })
        });
    }
    if shaped(class::SMASH) {
        for (k, t) in g.smash_tables[i].iter_mut().enumerate() {
            let change;
            (*t, change) = made.next().unwrap();
            g.smash_spins[i][k] = moved(g.smash_spins[i][k], change);
        }
    }
}

/// A bot singles match with a rerigged mod (local `fixtures/mods/test_pc00`, see the M1a journal) on court: the mod's
/// player gets its row, hand and AI and plays a rally (needs the ISO at the repository root; skipped without it).
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Args, GameSpace};
    use std::path::Path;

    const ISO: &str = hst_data::fixture::ISO_PATH;
    /// The converted mod (`fixtures/mods/test_pc00`, from another checkout when this one lacks it).
    fn mod_dir() -> std::path::PathBuf {
        hst_data::fixture::path("fixtures/mods/test_pc00")
    }

    #[test]
    fn bot_match_with_a_mod_plays_a_rally() {
        if !hst_data::fixture::has_iso() || !hst_data::fixture::exists("fixtures/mods/test_pc00") {
            return;
        }
        let m = mods::read(&mod_dir()).unwrap();
        let mut app = bot_match(&m, 1);
        use super::super::*;
        let mut iso = hst_data::fixture::iso().unwrap();
        let row = mods::tparam(&mut iso, &m).unwrap();
        {
            let g = app.world().resource::<Game>();
            let p = &g.players[1];
            assert_eq!((g.chars[1], p.hand, p.stats.speed), (0, -1.0, stats_of(&row).speed));
            assert_eq!(g.reaches[1].reach, loco::ReachStats::from_tparam(&row.join(",")).reach);
            assert_ne!(g.reaches[1].reach, character_reach(&g.reach, &mut iso, 0, -1.0).reach, "the override didn't reach the contact search");
            assert_eq!(g.data[1].joints.len(), mods::load(&mut iso, &m, 0, &mut Assets::<Mesh>::default(), &mut Assets::<StandardMaterial>::default(), &mut Assets::<Image>::default(), &mut Assets::<SkinnedMeshInverseBindposes>::default()).unwrap().joints.len());
        }
        rally(&mut app, &m);
    }

    /// M11: Bigger Chief (a disc-body mod of pc07, `scale` 2, `swing_speed` 2, `run_speed` 0.25) in a bot match: his
    /// body is pc07's twice as tall, his reach cells doubled but his hit heights pc07's, his run speed a quarter of
    /// pc07's, his swings paced at 2, and he plays (serves and returns balls).
    #[test]
    fn bigger_chief_plays() {
        if !hst_data::fixture::has_iso() {
            return hst_data::fixture::skip("no ISO");
        }
        let dir = std::env::temp_dir().join(format!("hst-bigger-chief-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"id":"hst_bigger_chief","name":"Bigger Chief","disc_body":true,"donor":7,"hand":"right","params":{"base":7,"override":{}},"ai_row":7,"face":"morph","scale":2,"swing_speed":2,"run_speed":0.25,"version":1}"#).unwrap();
        let m = mods::read(&dir).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        let mut app = bot_match(&m, 7);
        use super::super::*;
        let mut iso = hst_data::fixture::iso().unwrap();
        let chief = stats_of(&tparam(&mut iso, 7));
        {
            let g = app.world().resource::<Game>();
            let p = &g.players[1];
            assert_eq!((g.chars[1], p.stats.speed, p.stats.agility), (7, chief.speed / 4.0, chief.agility));
            assert_eq!(swing_pace(g, 1), 2.0);
            assert_eq!(swing_pace(g, 0), 1.0);
            let own = character_reach(&g.reach, &mut iso, 7, 1.0);
            assert!(g.reaches[1].reach > own.reach && g.reaches[1].smash_top == own.smash_top, "{:?} vs {own:?}", g.reaches[1]);
            assert_eq!(g.smash_heights[1], super::super::smash_heights(&mut iso, 7));
            let head = |c: &character::CharacterData| c.skeleton.names.iter().position(|n| n == "Bip01Head").map(|h| hst_sim::pose::model(&c.skeleton, &c.skeleton.rest)[h][3][1]).unwrap();
            let pc07 = character::load_disc_with(&mut iso, 7, 0, &mut Assets::<Mesh>::default(), &mut Assets::<StandardMaterial>::default(), &mut Assets::<Image>::default(), &mut Assets::<SkinnedMeshInverseBindposes>::default(), None).unwrap();
            assert!((head(&g.data[1]) - 2.0 * head(&pc07)).abs() < 1e-4, "head {} vs pc07's {}", head(&g.data[1]), head(&pc07));
        }
        for frame in 0..60 * 60 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            if g.last_hitter == 1 && g.shots >= 1 {
                return eprintln!("{}: hit a ball at frame {frame}", m.id);
            }
        }
        panic!("{}: never hit a ball in a minute", m.id);
    }

    /// A bot singles match, Carol against mod `m` (set up as disc character `char`), after its first update.
    /// §6 `shots`: a mod of pc01 hitting pc11's serve and pc10's volleys gets their tables and records; its strokes
    /// stay pc01's.
    #[test]
    fn shots_come_from_their_characters() {
        if !hst_data::fixture::has_iso() {
            return hst_data::fixture::skip("no ISO");
        }
        let dir = std::env::temp_dir().join(format!("hst-shots-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"id":"hst_shots","name":"Shots","disc_body":true,"donor":1,"hand":"right","params":{"base":1},"ai_row":1,"face":"morph","shots":{"serve":11,"volley":10},"version":1}"#).unwrap();
        let m = mods::read(&dir).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        let app = bot_match(&m, 1);
        use super::super::*;
        let mut iso = hst_data::fixture::iso().unwrap();
        let params = disc(&mut iso, None, 2).3;
        let spins = |t: &[Vec<(hst_sim::shot::Table, f32, f32)>; 2]| t.iter().flatten().map(|x| (x.1, x.2)).collect::<Vec<_>>();
        let rec = |class: usize, c: usize| -> [[f32; 13]; 5] { std::array::from_fn(|k| params.record(class, k, params::record_of(c)).try_into().unwrap()) };
        let g = app.world().resource::<Game>();
        assert_eq!(spins(&g.serve_tables[1]), spins(&serve_tables(&mut iso, &params, 11)));
        assert_ne!(spins(&g.serve_tables[1]), spins(&serve_tables(&mut iso, &params, 1)));
        assert_eq!((g.rally_records[1][0], g.rally_records[1][1]), (rec(1, 1), rec(2, 10)));
        assert_ne!(rec(2, 10), rec(2, 1));
    }

    fn bot_match(m: &Mod, char: usize) -> App {
        use super::super::*;
        // every player a bot
        crate::play::AUTOPLAY.store(true, std::sync::atomic::Ordering::Relaxed);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, char], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(MatchMod(vec![None, Some(m.clone())]));
        app.init_resource::<Pads>().init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.add_systems(FixedUpdate, (remember, control, simulate, motions, character::tick, played_out, held_ball).chain());
        app.update();
        app
    }

    /// The tables built since the log held `from` keys with `m`'s shaping (a power and arc pair of its own): another
    /// test's match building its tables at the same time doesn't count.
    fn built_for(m: &Mod, from: usize) -> Vec<String> {
        let own: Vec<(u32, u32)> = (0..4).filter(|&c| m.build.power[c] != 1.0 || m.build.arc[c] != 1.0).map(|c| (m.build.power[c].to_bits(), m.build.arc[c].to_bits())).collect();
        BUILT.lock().unwrap()[from..].iter().filter(|k| own.contains(&(k.2, k.3))).map(|k| format!("{} {}", k.0, k.1)).collect()
    }

    /// Plays until a rally of three shots or more in one point with the mod (player 1) striking one of them.
    fn rally(app: &mut App, m: &Mod) {
        let (mut best, mut mod_hit) = (0, false);
        for frame in 0..60 * 120 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            best = best.max(g.shots);
            mod_hit |= g.last_hitter == 1 && g.shots >= 2;
            if best >= 3 && mod_hit {
                eprintln!("{}: frame {frame}, a {best}-shot rally, the mod hit", m.id);
                return;
            }
        }
        panic!("{}: longest rally {best} shots, mod returned a ball: {mod_hit}", m.id);
    }

    /// M1g: the chair umpires, packaged by the mods repo (`tools/rerig/hst_umpires.py` -> `mods/hst-mods`), are all
    /// [`mods::dropped`] (B381's four, Robot Tennis since 2026-10-19): none is on the custom roster (`mods::list` of
    /// `mods/`, as the select builds it; skipped without the umpire mods).
    #[test]
    fn umpires_stay_off_the_roster() {
        let root = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../mods"));
        if !root.join("hst-mods/hst_umpire_03_robottennis").is_dir() {
            return eprintln!("no umpire mods under mods/hst-mods, skipped");
        }
        let ump: Vec<String> = mods::list(root).into_iter().map(|m| m.id).filter(|id| id.starts_with("hst_umpire_")).collect();
        assert!(ump.is_empty(), "umpires on the roster: {ump:?}");
    }

    /// B181: a mod player speaks only its own takes, never its donor's. Helghast ships no voice: no bank at all, so
    /// nothing it does in the match (shouts, serve, reactions, emotes) sounds; Wendy a full set and Chika (an umpire)
    /// six takes: their banks hold no donor disc bank, so a program they lack is silent (skipped without the ISO or
    /// `mods/hst-mods`).
    #[test]
    fn mod_voices_never_fall_back_to_the_donor() {
        const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../mods/hst-mods/");
        if !hst_data::fixture::has_iso() || !Path::new(ROOT).is_dir() {
            return eprintln!("no ISO or mods/hst-mods, skipped");
        }
        for id in ["getagrip_pc14_helghast", "getagrip_pc03_wendy", "hst_umpire_00_chika"] {
            let m = mods::read(&Path::new(ROOT).join(id)).unwrap();
            let app = bot_match(&m, m.donor);
            let banks = &app.world().resource::<crate::audio::VoiceBanks>().0;
            assert!(banks[0].is_some(), "{id}: the disc player keeps its voice");
            match (&banks[1], mods::voice(&m)) {
                (None, None) => {}
                (Some(b), Some(own)) => {
                    assert!(b.hd.is_empty() && b.bd.is_empty(), "{id}: donor disc bank attached");
                    assert_eq!(b.wav.keys().collect::<std::collections::BTreeSet<_>>(), own.wav.keys().collect(), "{id}");
                }
                (b, own) => panic!("{id}: bank {} but the mod's voice {}", b.is_some(), own.is_some()),
            }
        }
    }

    /// A packaged Get a Grip mod (`mods/hst-mods`, the mods repo's `out/mods`) in a match: the stats the game reads
    /// are its `params.override` cells (Get a Grip's stats ranked onto TParam), its AI row is `ai_row`.
    #[test]
    fn get_a_grip_stats_reach_the_match() {
        const GAG: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../mods/hst-mods/getagrip_pc03_wendy");
        if !hst_data::fixture::has_iso() || !Path::new(GAG).is_dir() {
            return eprintln!("no ISO or mods/hst-mods/getagrip_pc03_wendy, skipped");
        }
        let m = mods::read(Path::new(GAG)).unwrap();
        let o = |k: &str| m.overrides.iter().find(|(c, _)| c == k).unwrap_or_else(|| panic!("no {k} override")).1.parse::<i32>().unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![1, m.donor], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(MatchMod(vec![None, Some(m.clone())]));
        app.init_resource::<super::super::Pads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, super::super::setup);
        app.update();
        let mut iso = hst_data::fixture::iso().unwrap();
        let g = app.world().resource::<super::super::Game>();
        let p = &g.players[1];
        eprintln!("{}: speed {} agility {} stamina {}, power {:?}, aim {:?}, reach {}", m.id, p.stats.speed, p.stats.agility, p.stats.stamina, g.finish.power[1], g.aim_stats[1].con, g.reaches[1].reach);
        assert_eq!((p.stats.speed, p.stats.agility, p.stats.stamina), (o("SPE") as f32 / 10.0, o("Agili"), o("STA")));
        assert_eq!(g.finish.power[1], [o("Strk POW"), o("Voley POW")]);
        assert_eq!(g.aim_stats[1].con, [o("Strk CON"), o("Voley CON"), o("Serv CON")]);
        assert_eq!(g.reaches[1].reach, hst_sim::ps2::add(hst_sim::ps2::div(o("リーチ(cm)") as f32, 100.0), hst_sim::ps2::div(30.0, 100.0)));
        assert_eq!(p.ai, super::super::ai_params(&mut iso, m.ai_row, 0, false));
        assert_ne!(m.ai_row, m.donor, "Wendy's AI row should follow her play style, not her body donor");
    }

    /// Online (M2i): the mod with its looks and a stand-in from the same wire hand the game the same skeleton and
    /// motions, so a peer that declined the looks plays the same match.
    #[test]
    fn stand_in_simulates_like_the_mod() {
        if !hst_data::fixture::has_iso() || !hst_data::fixture::exists("fixtures/mods/test_pc00") {
            return;
        }
        let w = crate::mods_online::Wire::of(&mods::read(&mod_dir()).unwrap(), 0).unwrap();
        let mut iso = hst_data::fixture::iso().unwrap();
        let mut one = |m: &Mod| {
            load(&mut iso, m, 0, &mut Assets::default(), &mut Assets::default(), &mut Assets::default(), &mut Assets::default())
        };
        let (real, stand) = (one(&crate::mods_online::for_match(&w, Some(&mod_dir()))), one(&crate::mods_online::for_match(&w, None)));
        assert_eq!((&real.skeleton.names, &real.skeleton.parent), (&stand.skeleton.names, &stand.skeleton.parent));
        assert!(real.skeleton.rest == stand.skeleton.rest && real.pelvis == stand.pelvis);
        let mut ids: Vec<_> = real.motions.keys().copied().collect();
        ids.sort();
        assert_eq!(ids, { let mut s: Vec<_> = stand.motions.keys().copied().collect(); s.sort(); s });
        for id in ids {
            let (a, b) = (&real.motions[&id], &stand.motions[&id]);
            for k in 0..8 {
                let t = a.length * k as f32 / 7.0;
                assert!(a.locals(&real.skeleton, t) == b.locals(&stand.skeleton, t), "motion {id:#x} at {t}");
            }
        }
        assert!(!stand.visual.is_empty() && real.joints.len() != stand.joints.len(), "the stand-in draws the donor's own rig");
    }
    /// The published Bigger Chief (1.5× Big Chief, `stats` "S"): his row hits as hard as the roster's hardest
    /// hitter, his stamina is the override's, and with his hit heights pc07's his serves land in.
    #[test]
    fn bigger_chief_serves_in() {
        if !hst_data::fixture::has_iso() {
            return hst_data::fixture::skip("no ISO");
        }
        let dir = std::env::temp_dir().join(format!("hst-bigger-chief-s-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"id":"hst_bigger_chief","name":"Bigger Chief","disc_body":true,"donor":7,"hand":"right","params":{"base":7,"override":{"STA":"14"}},"ai_row":7,"face":"morph","scale":1.5,"run_speed":0.2,"stats":"S","version":7}"#).unwrap();
        let m = mods::read(&dir).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        let mut iso = hst_data::fixture::iso().unwrap();
        let row = mods::tparam(&mut iso, &m).unwrap();
        let pow = |r: &[String], c: usize| r[c].parse::<f32>().unwrap();
        let rows: Vec<Vec<String>> = (0..14).map(|c| super::super::tparam(&mut iso, c)).collect();
        for c in 12..15 {
            assert_eq!(pow(&row, c), rows.iter().map(|r| pow(r, c)).fold(0.0, f32::max), "POW {c}");
        }
        assert_eq!(row[41], "14");
        let mut app = bot_match(&m, 7);
        for _ in 0..60 * 120 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<super::super::Game>();
            let serving = g.shots == 1 && g.last_hitter == 1;
            if serving && g.flight.call == hst_sim::judge::Call::In {
                return;
            }
        }
        panic!("Bigger Chief never served in");
    }

    /// M151a: Bigger Chief as published (v8: serve `power` 1.4 from his own serve) in a bot match: his serve tables
    /// are pc07's regenerated (the underhand and the other player's stay stock), a 200 mph+ serve of his lands in, and
    /// no table is built while the match plays.
    #[test]
    fn powered_serve_lands_in() {
        if !hst_data::fixture::has_iso() {
            return hst_data::fixture::skip("no ISO");
        }
        let dir = std::env::temp_dir().join(format!("hst-powered-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"id":"hst_bigger_chief","name":"Bigger Chief","disc_body":true,"donor":7,"hand":"right","params":{"base":7,"override":{"STA":"14"}},"ai_row":7,"face":"morph","scale":1.5,"run_speed":0.2,"stats":"S","shots":{"serve":{"power":1.4},"stroke":9,"volley":10},"joke":true,"version":8}"#).unwrap();
        let m = mods::read(&dir).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        let mut app = bot_match(&m, 7);
        let built = BUILT.lock().unwrap().len();
        {
            use super::super::*;
            let mut iso = hst_data::fixture::iso().unwrap();
            let params = disc(&mut iso, None, 2).3;
            let stock = serve_tables(&mut iso, &params, 7);
            let g = app.world().resource::<Game>();
            let top = |t: &[Vec<(Table, f32, f32)>; 2]| t[0][0].0.top_speed();
            assert!(top(&g.serve_tables[1]) > 1.3 * top(&stock), "{} vs stock {}", top(&g.serve_tables[1]), top(&stock));
            assert!(g.serve_tables[1][0][3].0 == stock[0][3].0, "the underhand serve stays stock");
            assert!(g.serve_tables[0][0][0].0 == serve_tables(&mut iso, &params, 6)[0][0].0, "the stock player's tables stay stock");
        }
        // 200 mph in metres a frame (sound::kmh: × 216 km/h)
        let fast = 200.0 * 1.609344 / 216.0;
        let (mut serves, mut speed) = (vec![], 0.0f32);
        for _ in 0..60 * 240 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<super::super::Game>();
            if g.shots == 1 && g.last_hitter == 1 {
                if g.flight.contacts == 0 {
                    speed = speed.max(g.flight.ball.vel.iter().map(|v| v * v).sum::<f32>().sqrt());
                } else if speed > 0.0 {
                    serves.push((speed * 216.0 / 1.609344, g.flight.call));
                    if speed >= fast && g.flight.call == hst_sim::judge::Call::In {
                        // no per-hit cost: every table was built at the match's load
                        assert_eq!(built_for(&m, built), Vec::<String>::new(), "a table was built during play");
                        return eprintln!("serves (mph, call): {serves:?}");
                    }
                    speed = 0.0;
                }
            } else {
                speed = 0.0;
            }
        }
        panic!("no 200 mph serve landed in; serves (mph, call): {serves:?}");
    }

    /// M151b: Bigger Chief with presets, a "heavy" serve (power 1.1, arc 1.5) and "moonball" strokes from pc09 (power
    /// 0.8, arc 2): his serve spins and stroke records' spins move up (more topspin flies higher at the same
    /// landing), the other player's stay stock, and in a bot match his serves and strokes land in.
    #[test]
    fn preset_shots_land_in() {
        if !hst_data::fixture::has_iso() {
            return hst_data::fixture::skip("no ISO");
        }
        let dir = std::env::temp_dir().join(format!("hst-preset-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"id":"hst_preset_chief","name":"Preset Chief","disc_body":true,"donor":7,"hand":"right","params":{"base":7,"override":{}},"ai_row":7,"face":"morph","shots":{"serve":{"preset":"heavy"},"stroke":{"from":9,"preset":"moonball"}},"version":1}"#).unwrap();
        let m = mods::read(&dir).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!((m.build.power, m.build.arc), ([1.1, 0.8, 1.0, 1.0], [1.5, 2.0, 1.0, 1.0]));
        let start = std::time::Instant::now();
        let mut app = bot_match(&m, 7);
        eprintln!("match set up in {:?}", start.elapsed());
        let built = BUILT.lock().unwrap().len();
        {
            use super::super::*;
            let mut iso = hst_data::fixture::iso().unwrap();
            let params = disc(&mut iso, None, 2).3;
            let stock = serve_tables(&mut iso, &params, 7);
            let g = app.world().resource::<Game>();
            for k in [kind::TOPSPIN, kind::SLICE, kind::FLAT] {
                let (own, base) = (g.serve_tables[1][0][k as usize].1, stock[0][k as usize].1);
                assert!(own > base, "serve kind {k}: spin {own} vs stock {base}");
                let spin = |r: &[f32; 13]| r[hst_sim::params::field::SPIN];
                let stock_rec: [f32; 13] = params.record(1, k as usize, hst_sim::params::record_of(9)).try_into().unwrap();
                assert!(spin(&g.rally_records[1][0][k as usize]) > spin(&stock_rec), "stroke kind {k}");
            }
            assert!(g.serve_tables[1][0][3] .1 == stock[0][3].1, "the underhand serve stays stock");
            assert!(g.serve_tables[0][0][0].1 == serve_tables(&mut iso, &params, 6)[0][0].1, "the stock player's spins stay stock");
        }
        let (mut serves, mut strokes) = (vec![], vec![]);
        let mut seen = false;
        for _ in 0..60 * 240 {
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<super::super::Game>();
            if g.last_hitter == 1 && g.flight.contacts > 0 && !seen {
                seen = true;
                (if g.shots == 1 { &mut serves } else { &mut strokes }).push(g.flight.call);
            } else if g.flight.contacts == 0 {
                seen = false;
            }
            let ins = |v: &Vec<hst_sim::judge::Call>| v.iter().filter(|&&c| c == hst_sim::judge::Call::In).count();
            if ins(&serves) >= 2 && ins(&strokes) >= 3 {
                assert_eq!(built_for(&m, built), Vec::<String>::new(), "a table was built during play");
                return eprintln!("serves {serves:?}, rally shots {strokes:?}");
            }
        }
        panic!("too few in: serves {serves:?}, rally shots {strokes:?}");
    }
}
