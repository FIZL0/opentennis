//! K23 (B40g1's Set Handicap, now grades): each player in the match can play with a handicap
//! ([`hst_base::grades::Handicap`]): a grade, F through A or S, in any of the select's five categories (Serve, Stroke,
//! Volley, Impact, Footwork), the rest their own, and the sweet-spot assist (every hit of theirs a sweet one, as the
//! Sweet spot rule gives everyone). `--handicap` takes one word a match slot (`-----+`, `FB-2S`, the old `0`/`1`/`2`
//! weights as Footwork down); online the host's pick reaches every peer (`net::Cmd::Grades`). The grades go through
//! the Everyone's stats rule's path (`offbeat::stats::regrade`): the categories graded take the stock grade's cells
//! of TParam.csv, a category at the player's own grade keeps theirs, so no handicap plays exactly as the original. A
//! player whose Footwork is lowered wears weights on the calves for the whole match (one weight for one or two grades
//! down, two for three or more): the first on the right calf, the second on the left. They are only a look; the run is
//! the Footwork grade's.

use std::sync::Arc;

use bevy::prelude::*;
use crate::grades::{CHARACTERS, Handicap, disc_grades, grades_of, power_gain};
use hst_data::iso::Iso;
use hst_data::xb::Archive;

use super::{Game, mod_match, tparam};
use crate::character::{self, CharacterData, Rig};

/// `--handicap` by match slot: each player's [`Handicap`] (none by default).
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub struct Handicaps(pub [Handicap; 4]);

impl Handicaps {
    /// `--handicap w,w,…`: a [`Handicap::parse`] word a match slot; a word it can't read is none.
    pub fn parse(s: &str) -> Self {
        let mut out = [Handicap::default(); 4];
        for (o, v) in out.iter_mut().zip(s.split(',')) {
            *o = Handicap::parse(v).unwrap_or_default();
        }
        Handicaps(out)
    }

    /// The flag's value for the old weights' `levels` (0, 1 or 2 by match slot), or None with nobody handicapped.
    pub fn flag(levels: &[u8]) -> Option<String> {
        levels.iter().any(|&h| h > 0).then(|| levels.iter().map(u8::to_string).collect::<Vec<_>>().join(","))
    }

    /// The flag's value for seats' (old weights, grades) by match order: a seat's grades where set, else its weights;
    /// only weights set give the old weights' flag ([`Handicaps::flag`]). None with nobody handicapped.
    pub fn seats(seats: &[(u8, Handicap)]) -> Option<String> {
        if seats.iter().all(|(_, h)| h.is_none()) {
            return Self::flag(&seats.iter().map(|&(w, _)| w).collect::<Vec<_>>());
        }
        Self::words(&seats.iter().map(|&(w, h)| if h.is_none() { Handicap::from_weights(w) } else { h }).collect::<Vec<_>>())
    }

    /// The flag's value for `handicaps` (match order), or None with nobody handicapped.
    pub fn words(handicaps: &[Handicap]) -> Option<String> {
        handicaps.iter().any(|h| !h.is_none()).then(|| handicaps.iter().map(Handicap::word).collect::<Vec<_>>().join(","))
    }
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(PostStartup, grade.after(super::setup).after(super::offbeat::start));
}

/// Player `i`'s handicap for the match, at setup (before their weights are hung): the weights its Footwork gives and
/// the assist, kept on the body for the match (and through every point's new body, `reset_positions`). Their stats
/// are graded once every player is set up ([`grade`]).
pub(super) fn apply(g: &mut Game, iso: &mut Iso, mm: Option<&crate::mods::MatchMod>, i: usize, h: Option<&Handicaps>) {
    let h = h.map_or_else(Handicap::default, |h| h.0[i]);
    let own = if h.is_none() { [0; 5] } else { own_grades(iso, mm, i, g.chars[i] as usize).unwrap_or([0; 5]) };
    g.players[i].body.handicap = hst_sim::player::Handicap { weights: h.weights(own), assist: h.assist };
}

/// The grades player `i` (disc character `c`, a mod in its slot of `mm`) plays at by their own row, as their select
/// card shows them: a stock character's from the select screen, a mod's read from its row (its shots' power from
/// whoever's it hits, and what its own shot tables fly faster).
fn own_grades(iso: &mut Iso, mm: Option<&crate::mods::MatchMod>, i: usize, c: usize) -> Option<[u8; 5]> {
    let grades = disc_grades(iso)?;
    let Some(m) = mm.and_then(|m| m.get(i)) else { return grades.get(c).copied() };
    let rows: Vec<Vec<String>> = (0..CHARACTERS).map(|k| tparam(iso, k)).collect();
    let row = mod_match::row(iso, mm, i, c);
    let power = [0, 1, 2].map(|k| &rows[m.build.shots[k].map_or(m.donor, usize::from)][..]);
    Some(grades_of(&row, power, power_gain(iso, m), &rows, &grades))
}

/// Once every player is set up and the match's rules applied: each handicapped player's row graded in the categories
/// their handicap sets (`offbeat::stats::regrade`).
pub(super) fn grade(game: Option<ResMut<Game>>, handicaps: Option<Res<Handicaps>>, args: Res<crate::Args>, mm: Option<Res<crate::mods::MatchMod>>) {
    let (Some(mut g), Some(h)) = (game, handicaps) else { return };
    if h.0.iter().all(Handicap::is_none) {
        return;
    }
    let Ok(mut iso) = Iso::open(&args.iso) else { return };
    for i in 0..g.players.len() {
        if h.0[i].is_none() {
            continue;
        }
        let Some(own) = own_grades(&mut iso, mm.as_deref(), i, g.chars[i] as usize) else { continue };
        // over Everyone's stats a grade set to their own puts their own back; else it leaves the row as it is
        let set = if g.offbeat.stats > 0 { h.0[i].chosen(own) } else { h.0[i].grades(own) };
        super::offbeat::regrade(&mut g, &mut iso, mm.as_deref(), i, set);
    }
}

/// Player `i`'s weights on the calves for the match (0, 1 or 2).
pub fn weights(g: &Game, i: usize) -> u8 {
    g.players[i].body.handicap.weights
}

/// Player `i`'s sweet-spot assist: every hit of theirs a sweet one.
pub fn assist(g: &Game, i: usize) -> bool {
    g.players[i].body.handicap.assist
}

/// The weight model a character wears (`AZUMA/C_EFF/EFFCT.XB0`, `chara_eff/weight/`): JJ, Big Chief and Kent in his
/// costumes 5–9 have their own, everyone else the default.
fn model(character: usize, costume: usize) -> &'static str {
    match (character, costume) {
        (5, _) => "weight_pc05",
        (7, _) => "weight_pc07",
        (9, 5..) => "weight_pc09_c",
        _ => "weight",
    }
}

/// Where a weight sits on its calf: the offset back along the bone's own axes for a body drawn as modelled, the
/// offset for a mirrored (left-handed) body, and the model's uniform scale.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    normal: [f32; 3],
    mirrored: [f32; 3],
    scale: f32,
}

/// The placement for a character (menu order) in a costume: every character's own, and Kent's in costumes 5–9.
fn place(character: usize, costume: usize) -> Place {
    let p = |x: f32, mx: f32, scale: f32| Place { normal: [x, 0.0, 0.0], mirrored: [mx, 0.0, 0.0], scale };
    match character {
        5 => p(0.0, -0.15, 1.0),
        7 => p(0.14, -0.25, 1.3),
        9 if costume >= 5 => p(0.275, -0.385, 1.0),
        9 => p(0.2, -0.35, 1.15),
        11 => Place { normal: [0.25, 0.0, -0.015], mirrored: [-0.4, 0.0, -0.015], scale: 1.0 },
        13 => p(0.02, -0.18, 1.0),
        3 | 10 | 12 => p(0.2, -0.35, 1.0),
        _ => p(0.15, -0.3, 1.0),
    }
}

/// The calf joints the weights hang from (slot 0, slot 1) and each one's placement on it. A mirrored body swaps the
/// calves and turns the weight round the bone's x axis (the original's, which leaves the weight on the leg the
/// mirrored body shows there, unmirrored); the offset then runs along that turned axis.
fn hangs(character: usize, costume: usize, mirrored: bool) -> [(&'static str, Transform); 2] {
    let p = place(character, costume);
    let [a, b] = if mirrored { ["Bip01LCalf", "Bip01RCalf"] } else { ["Bip01RCalf", "Bip01LCalf"] };
    let t = if mirrored {
        let [x, y, z] = p.mirrored;
        Transform { translation: Vec3::new(x, -y, -z), scale: Vec3::new(-p.scale, p.scale, p.scale), ..default() }
    } else {
        let [x, y, z] = p.normal;
        Transform { translation: -Vec3::new(x, y, z), scale: Vec3::splat(p.scale), ..default() }
    };
    [(a, t), (b, t)]
}

/// Hang player's weights (`handicap.weights` of them, 0..2) on the rig `root` just spawned for `data`: disc character (a mod's
/// donor) `character` in `costume`, `mirrored` as the match draws it. Each is a child of its calf joint, so it shows
/// whenever the body does and is lit as the body is (`character::WornGs`). A rig without the calf bone wears none.
#[allow(clippy::too_many_arguments)]
pub(super) fn wear(
    commands: &mut Commands,
    iso: &mut Iso,
    root: Entity,
    data: &Arc<CharacterData>,
    (character, costume, handicap, mirrored): (usize, usize, hst_sim::player::Handicap, bool),
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let level = handicap.weights;
    if level == 0 {
        return;
    }
    let parts = iso.read("AZUMA/C_EFF/EFFCT.XB0").map_err(|e| e.to_string()).and_then(|bytes| {
        let arc = Archive::parse(&bytes).map_err(|e| e.0)?;
        character::worn(&arc, model(character, costume), meshes, materials, images)
    });
    let parts = match parts {
        Ok(p) => p,
        Err(e) => {
            warn!("handicap weights: {e}");
            return;
        }
    };
    let hangs: Vec<(usize, Transform)> = hangs(character, costume, mirrored)
        .into_iter()
        .take(level.min(2) as usize)
        .filter_map(|(bone, t)| Some((data.joint(bone)?, t)))
        .collect();
    // the joints from each calf up carry a visibility, so the weight inherits the rig's (as the racket's chain does)
    let chains: Vec<Vec<usize>> = hangs
        .iter()
        .map(|&(j, _)| std::iter::successors(Some(j), |&k| data.joints[k].parent).collect())
        .collect();
    commands.queue(move |w: &mut World| {
        let Some(joints) = w.get::<Rig>(root).map(|r| r.joints.clone()) else { return };
        for ((j, t), chain) in hangs.into_iter().zip(chains) {
            for k in chain {
                if let Ok(mut e) = w.get_entity_mut(joints[k])
                    && !e.contains::<Visibility>()
                {
                    e.insert(Visibility::default());
                }
            }
            let weight = w.spawn((t, Visibility::default())).id();
            for (mesh, material, gs) in &parts {
                let part = w.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), gs.clone(), Transform::default(), crate::cull::Cullable)).id();
                w.entity_mut(weight).add_child(part);
            }
            w.entity_mut(joints[j]).add_child(weight);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grades::graded_some;

    #[test]
    fn handicap_flag_reads_words_and_old_weights() {
        let w = Handicap::from_weights;
        assert_eq!(Handicaps::parse("0,1,2"), Handicaps([w(0), w(1), w(2), w(0)]));
        assert_eq!(Handicaps::parse("3,x,2,1"), Handicaps([w(0), w(0), w(2), w(1)]), "anything else is none");
        let fb = Handicap::parse("F---B+").unwrap();
        assert_eq!(Handicaps::parse("F---B+, -----"), Handicaps([fb, w(0), w(0), w(0)]));
        assert_eq!(Handicaps::flag(&[0, 0]), None);
        assert_eq!(Handicaps::flag(&[0, 2, 1, 0]).as_deref(), Some("0,2,1,0"));
        assert_eq!(Handicaps::words(&[w(0), w(0)]), None);
        let words = Handicaps::words(&[w(0), fb, w(2)]).unwrap();
        assert_eq!(words, "0,F---B+,----3");
        assert_eq!(Handicaps::parse(&words), Handicaps([w(0), fb, w(2), w(0)]));
    }

    /// A doubles match of computer players (Ashley, Will, Carol, Yuki) with `h`, set up and graded.
    fn set_up(h: Handicaps) -> App {
        use super::super::*;
        use crate::{Args, GameSpace};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        let iso = hst_data::fixture::ISO_PATH.into();
        app.insert_resource(Args { iso, archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: false, chars: vec![6, 1, 2, 3], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: false, ..default() });
        app.insert_resource(h);
        app.init_resource::<super::super::tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup).add_systems(PostStartup, grade);
        app.update();
        app
    }

    /// K23: a handicapped player plays by the stock grade row in the categories it sets (Serve F and Footwork A here:
    /// run, stamina, aim, power, timing and serve as `graded_some` gives them) with the assist and no weights; a player
    /// with no handicap, or one set to their own grades, is exactly the character; the old two weights lower
    /// Footwork three grades and hang two weights.
    #[test]
    fn handicap_grades_a_player_like_the_stock_row() {
        use crate::grades::Grade;
        let Ok(mut iso) = hst_data::fixture::iso() else { return hst_data::fixture::skip("no ISO") };
        let grades = disc_grades(&mut iso).unwrap();
        let rows: Vec<Vec<String>> = (0..CHARACTERS).map(|c| tparam(&mut iso, c)).collect();
        let carol = grades[2];
        let at_own = Handicap { grades: carol.map(Grade::At), assist: false };
        let h = Handicaps([Handicap::parse("F---A+").unwrap(), Handicap::default(), at_own, Handicap::from_weights(2)]);
        let (plain, graded) = (set_up(Handicaps::default()), set_up(h));
        let (a, g) = (plain.world().resource::<Game>(), graded.world().resource::<Game>());
        let player = |g: &Game, i: usize| format!("{:?}", (&g.players[i], &g.aim_stats[i], &g.reaches[i].grades, g.finish.power[i], &g.serve_data[i]));
        // the categories set take the stock grade row's cells, the rest stay Ashley's
        let ashley = grades[6];
        let want = graded_some(&rows[6], &rows, &grades, h.0[0].grades(ashley));
        assert_eq!(h.0[0].grades(ashley)[1..4], [None; 3]);
        assert_eq!(g.players[0].stats, super::super::stats_of(&want));
        // Footwork A is JJ's (the one A mover), Serve F the F servers' mean
        assert_eq!(want[40..44], rows[5][40..44], "Footwork A: JJ's cells");
        let f: Vec<usize> = (0..CHARACTERS).filter(|&c| grades[c][0] == 0).collect();
        let serve: f64 = f.iter().map(|&c| rows[c][12].parse::<f64>().unwrap()).sum::<f64>() / f.len() as f64;
        assert_eq!(want[12].parse::<f64>().unwrap(), serve.round(), "Serve F: the F servers' mean Serv POW");
        assert_eq!(g.finish.power[0], [13, 14].map(|k| want[k].parse::<i32>().unwrap()));
        assert_eq!(format!("{:?}", g.aim_stats[0]), format!("{:?}", super::super::aim_of(&want)));
        assert_ne!(g.players[0].stats, a.players[0].stats, "Footwork A runs as A");
        assert_eq!((weights(g, 0), assist(g, 0)), (0, true));
        assert_eq!(player(g, 1), player(a, 1), "no handicap: Will as he is");
        assert_eq!(player(g, 2), player(a, 2), "Carol at her own grades: as she is");
        assert_eq!(weights(g, 3), if grades[3][4] >= 3 { 2 } else { 1 });
        assert!(!assist(g, 3));
        let yuki = graded_some(&rows[3], &rows, &grades, Handicap::from_weights(2).grades(grades[3]));
        assert_eq!(g.players[3].stats, super::super::stats_of(&yuki), "Footwork three down");
    }

    /// The models and placements by character and costume (the spec's table).
    #[test]
    fn models_and_rows() {
        assert_eq!([model(5, 0), model(7, 9), model(9, 4), model(9, 5), model(0, 7)], ["weight_pc05", "weight_pc07", "weight", "weight_pc09_c", "weight"]);
        for c in [0, 1, 2, 4, 6, 8] {
            assert_eq!(place(c, 0), place(c, 7));
            assert_eq!(place(c, 0), Place { normal: [0.15, 0.0, 0.0], mirrored: [-0.3, 0.0, 0.0], scale: 1.0 });
        }
        assert_eq!(place(9, 4).scale, 1.15);
        assert_eq!(place(9, 5), Place { normal: [0.275, 0.0, 0.0], mirrored: [-0.385, 0.0, 0.0], scale: 1.0 });
        assert_eq!(place(11, 6).mirrored, [-0.4, 0.0, -0.015]);
    }

    /// A mirrored body's weight covers the same stretch of its calf as an unmirrored one's (the default model runs
    /// 0.15 m back along −x from its origin): the mirrored offset along the turned axis lands it where the normal one
    /// does, on the other calf.
    #[test]
    fn a_mirrored_weight_sits_where_the_normal_one_does() {
        let span = |t: Transform| {
            let (a, b) = (t.transform_point(Vec3::ZERO), t.transform_point(Vec3::new(-0.15, 0.0, 0.0)));
            (a.min(b), a.max(b))
        };
        for c in [0, 1, 2, 3, 4, 5, 6, 8, 10, 11, 12] {
            let [(r, n), (l, _)] = hangs(c, 0, false);
            let [(m, t), _] = hangs(c, 0, true);
            assert_eq!((r, l, m), ("Bip01RCalf", "Bip01LCalf", "Bip01LCalf"));
            let ((a, b), (x, y)) = (span(n), span(t));
            assert!(a.abs_diff_eq(x, 1e-6) && b.abs_diff_eq(y, 1e-6), "{c}: {:?} vs {:?}", (a, b), (x, y));
        }
    }
}
