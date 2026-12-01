//! A Challenge match's own rules, passed as match flags by Challenge's launch: the fixed camera ("Camera - same side",
//! `--fixed-camera`, F19) and each computer player's setup word (`--setup-words`, F18: its AI row, forced level and
//! opening doubles formation, read through `hst_sim::ai::Choice`). Outside Challenge every one is off and a match
//! plays as before.

use bevy::prelude::*;

use super::Game;

/// The Challenge flags of a match (`--fixed-camera`, `--setup-words`); the default, every rule off, outside Challenge.
#[derive(Resource, Default, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Flags {
    /// The match camera stays at the human's starting end for the whole match instead of turning with the human at
    /// a change of ends.
    pub fixed_camera: bool,
    /// Each match slot's setup word (`--setup-words w0,w1,w2,w3`, an empty entry for none): the AI row in the low byte,
    /// the forced level in the second, the opening doubles formation in the third. A slot with none plays its
    /// costume's row and opens in formation 0.
    pub words: [Option<u32>; 4],
    /// F40: each match slot's CPU override (`--cpu-overrides`, `cpu_override`): its own stats and skill level.
    #[serde(default)]
    pub cpus: [super::cpu_override::Override; 4],
}

impl Flags {
    /// The flags among a match's command line `args` (the rest are ignored).
    pub fn from_args<S: AsRef<str>>(args: &[S]) -> Self {
        let mut f = Flags::default();
        let mut a = args.iter().map(AsRef::as_ref);
        while let Some(x) = a.next() {
            match x {
                "--fixed-camera" => f.fixed_camera = true,
                "--setup-words" => {
                    let list = a.next().unwrap_or_default();
                    f.words = std::array::from_fn(|i| list.split(',').nth(i).and_then(|w| w.trim().parse().ok()));
                }
                "--cpu-overrides" => f.cpus = super::cpu_override::parse(a.next().unwrap_or_default()),
                _ => {}
            }
        }
        f
    }
}

/// The `--setup-words` value for setup words `words` by match slot.
pub fn words_flag(words: &[Option<u32>; 4]) -> String {
    words.map(|w| w.map_or(String::new(), |w| w.to_string())).join(",")
}

/// Player `i` (character `c`) with a setup word plays the AI row the word chooses instead of its costume's.
pub(super) fn apply(g: &mut Game, iso: &mut hst_data::iso::Iso, i: usize, c: usize) {
    let Some(word) = g.challenge.words.get(i).copied().flatten() else { return };
    let row = hst_sim::ai::Choice::new(word, c as u8, g.players.len() == 4).row;
    g.players[i].ai = super::ai_table(iso)[row];
}

/// The opening doubles formation player `i`'s setup word asks for (`hst_sim::position::Team::pick`'s setup byte); 0
/// without one.
pub(super) fn formation(g: &Game, i: usize) -> u8 {
    let doubles = g.players.len() == 4;
    g.challenge.words.get(i).copied().flatten().map_or(0, |w| hst_sim::ai::Choice::new(w, g.chars[i] as u8, doubles).strategy)
}

/// Whether the match camera keeps the end it took at the match's first serve instead of following the human to the
/// new end: with the fixed camera, from the first change of ends on (no game is over before it).
pub(super) fn keeps_end(g: &Game) -> bool {
    g.challenge.fixed_camera && under_way(&g.score)
}

/// Whether a game of the match is over: the set's game count, or a set already played (the count starts again with
/// each set).
fn under_way(s: &hst_sim::score::Score) -> bool {
    s.games_played > 0 || s.sets.iter().sum::<i32>() > 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use hst_sim::score::Score;

    /// The camera stays put from the first game's end to the match's: in a later set too, at its first serve.
    #[test]
    fn challenge_setup_fixed_camera_through_sets() {
        assert!(!super::under_way(&Score::default()), "the first serve takes the human's end");
        assert!(super::under_way(&Score { games_played: 1, ..Score::default() }));
        assert!(super::under_way(&Score { sets: [0, 1], games_played: 0, ..Score::default() }), "the second set's first serve");
    }

    /// F18: a doubles match of computer players with setup words: match slot 3 plays the weak row its word names
    /// (Kaito one block down, as a Challenge match lost twice) instead of its costume's, and slot 1's opening
    /// formation byte reaches the first point's pick (its partner, slot 3, takes the same) whenever the pick doesn't
    /// stagger, where without words the pair opens staggered (formation 0) either way (skipped without the ISO).
    #[test]
    fn challenge_setup_words_reach_the_match() {
        let Some(plain) = start(Flags::default()) else { return };
        // slot 1 (character 1) keeps its costume's row and asks for formation 2; slot 3 (character 3) its weak row
        let own = hst_sim::ai::menu_row(1, 0) as u32;
        let weak = 3 + 4 * 14;
        let words = Flags { words: [None, Some(own | 2 << 16), None, Some(weak)], ..Flags::default() };
        let g = start(words).unwrap();
        let table = {
            let mut iso = hst_data::iso::Iso::open(hst_data::fixture::ISO_PATH).unwrap();
            super::super::ai_table(&mut iso)
        };
        let rows = hst_sim::ai::DOUBLES_ROWS;
        assert_eq!(g.players[3].ai, table[weak as usize + rows], "slot 3 plays its weak row");
        assert_ne!(g.players[3].ai, plain.players[3].ai, "the weak row differs from the costume's");
        assert_eq!(g.players[1].ai, plain.players[1].ai, "slot 1 keeps its costume's row");
        // the first point's pick, over placement draws both ways of its one-in-five stagger: slot 1 opens in its
        // word's formation (its partner, slot 3, takes the same) wherever the pick doesn't stagger; without words, 0
        let rows = (g.players[1].ai.formation, g.players[3].ai.formation);
        let (mut g, mut plain) = (g, plain);
        let mut asked = 0;
        for k in 0..64 {
            // r15 % 100 = k + 8: stagger below 20
            let draw = (k + 8) << 16;
            let want = hst_sim::position::Team::pick((false, false), rows, 2, draw);
            super::super::doubles_ai::formations(&mut g, &[draw; 4]);
            super::super::doubles_ai::formations(&mut plain, &[draw; 4]);
            assert_eq!((g.players[1].formation, g.players[3].formation), (want, want), "draw {draw}");
            assert_eq!(plain.players[1].formation, hst_sim::position::Team::pick((false, false), rows, 0, draw), "draw {draw}");
            asked += usize::from(want == 2);
        }
        assert!(asked > 0, "no draw left the formation to the word");
        // the human side has no words: unchanged
        assert_eq!(g.players[0].ai, plain.players[0].ai);
    }

    /// A doubles match of four computer players (characters 6, 1, 2, 3) with the Challenge flags `f`, as set up.
    fn start(f: Flags) -> Option<Game> {
        use crate::play::*;
        use crate::{Args, GameSpace};
        if !hst_data::fixture::has_iso() {
            return None;
        }
        AUTOPLAY.store(true, std::sync::atomic::Ordering::Relaxed);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args { iso: hst_data::fixture::ISO_PATH.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: false, chars: vec![6, 1, 2, 3], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 4, pads: None });
        app.insert_resource(f);
        app.init_resource::<Pads>().init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.update();
        Some(app.world().resource::<Game>().clone())
    }

    /// The flags from a match's command line.
    #[test]
    fn challenge_setup_flags_from_args() {
        assert_eq!(super::Flags::from_args(&["--play", "--fixed-camera"]), super::Flags { fixed_camera: true, ..Default::default() });
        let f = super::Flags::from_args(&["--setup-words", ",65581,,54", "--play"]);
        assert_eq!(f.words, [None, Some(0x1002d), None, Some(54)]);
        assert_eq!(super::words_flag(&f.words), ",65581,,54");
        assert_eq!(super::Flags::from_args(&["--play"]), super::Flags::default());
    }
}
