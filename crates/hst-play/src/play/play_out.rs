//! F8: a computer-only match played out in full, unseen (the tournament's Skip to result). The same match code a shown
//! match ticks (control, the sim, the motions, the characters' rigs, the instant replay's bookkeeping), in an app of
//! its own with no window, every seat a bot; the front-end ticks it a slice at a time ([`PlayOut::run_for`]) so the
//! menu keeps drawing, and reads who won once the match is over.
//!
//! Its sim generators start from the seed it's given, as a fresh match's do; nothing here touches another match's.

use super::{Game, Pads, character, instant_replay, tick_input};
use crate::{Args, GameSpace};
use bevy::prelude::*;

/// What a played-out match needs: the disc, the two characters and costumes (singles, match order), the court, the
/// length, and a seed for its generators.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub iso: String,
    pub chars: [usize; 2],
    pub outfits: [usize; 2],
    /// The court, 0-based (the menu's).
    pub court: usize,
    pub umpire: u8,
    /// Sets to win, games to win a set.
    pub sets: i32,
    pub games: i32,
    pub seed: u32,
}

/// The finished match: the winning side (0 the first character's) and each side's sets and games by set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub winner: usize,
    pub sets: [i32; 2],
    pub games: [[i32; 5]; 2],
}

/// A match being played out. Not `Send` (a Bevy app): kept on the thread that made it.
pub struct PlayOut {
    app: App,
    ticks: u64,
}

/// Ticks before a match is given up on as stuck (a 3-set match of 6 games runs about 60 × 60 × 40 ticks).
const MAX_TICKS: u64 = 60 * 60 * 180;

impl PlayOut {
    pub fn new(s: &Setup) -> Self {
        Self::with_partners(s, None)
    }

    /// F61: a doubles match played out: `partners` are the two sides' second characters and costumes (`s.chars` has
    /// their first ones); `None`: singles, as [`PlayOut::new`].
    pub fn with_partners(s: &Setup, partners: Option<[(usize, usize); 2]>) -> Self {
        // match order: the sides' first players, then their partners
        let (chars, outfits) = match partners {
            Some([a, b]) => (vec![s.chars[0], s.chars[1], a.0, b.0], vec![s.outfits[0], s.outfits[1], a.1, b.1]),
            None => (s.chars.to_vec(), s.outfits.to_vec()),
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.insert_resource(Args {
            iso: s.iso.clone(),
            archives: vec![],
            shot: None,
            shot_at: 0.5,
            radius: None,
            ball: false,
            court: s.court + 1,
            stage: Some(s.court as u32 + 1),
            play: true,
            singles: partners.is_none(),
            chars,
            outfits,
            viewer: None,
            sound: None,
            music: false,
            umpire: s.umpire,
            sets: s.sets,
            games: s.games,
            pads: None,
        });
        let seed = hst_sim::rng::Seed::after(s.seed % 65536);
        app.insert_resource(super::MatchRng(hst_sim::rng::Rngs::new(seed.rand, hst_sim::weather::Mt::new(seed.shared))));
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: true, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, super::setup);
        app.init_resource::<instant_replay::Recorder>();
        app.add_systems(
            FixedUpdate,
            (super::remember, tick_input::systems(), super::control, super::simulate, super::motions, character::tick, super::played_out, super::held_ball, instant_replay::run).chain(),
        );
        app.update();
        PlayOut { app, ticks: 0 }
    }

    /// Ticks the match for about `secs` of wall time (at least one tick); its outcome once it's over.
    pub fn run_for(&mut self, secs: f32) -> Option<Outcome> {
        let start = web_time::Instant::now();
        loop {
            if let Some(o) = self.outcome() {
                return Some(o);
            }
            self.app.world_mut().run_schedule(FixedUpdate);
            self.ticks += 1;
            if start.elapsed().as_secs_f32() >= secs {
                return self.outcome();
            }
        }
    }

    /// Played to the end in one go (tests).
    pub fn run(&mut self) -> Option<Outcome> {
        while self.ticks < MAX_TICKS {
            if let Some(o) = self.run_for(1.0) {
                return Some(o);
            }
        }
        None
    }

    /// Ticked past [`MAX_TICKS`] with no end: given up on.
    pub fn stuck(&self) -> bool {
        self.ticks >= MAX_TICKS
    }

    fn outcome(&self) -> Option<Outcome> {
        let s = &self.app.world().get_resource::<Game>()?.score;
        s.match_over.then(|| Outcome {
            winner: (s.sets[1] > s.sets[0]) as usize,
            sets: s.sets,
            games: s.set_games.map(|g| std::array::from_fn(|i| g.get(i).copied().unwrap_or(0))),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bot match of one 2-game set plays to the end and names a winner with the sets to show for it.
    #[test]
    fn a_skipped_match_plays_to_a_winner() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let s = Setup { iso: hst_data::fixture::ISO_PATH.into(), chars: [6, 1], outfits: [0, 0], court: 0, umpire: 4, sets: 1, games: 2, seed: 7 };
        let o = PlayOut::new(&s).run().expect("the match ended");
        assert_eq!(o.sets[o.winner], 1);
        assert_eq!(o.sets[1 - o.winner], 0);
        assert_eq!(o.games[o.winner][0], 2);
    }

    /// F61: a doubles bot match of one 1-game set (a doubles tournament's unseen match) plays to a winner too.
    #[test]
    fn a_skipped_doubles_match_plays_to_a_winner() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let s = Setup { iso: hst_data::fixture::ISO_PATH.into(), chars: [6, 1], outfits: [0, 0], court: 0, umpire: 4, sets: 1, games: 1, seed: 7 };
        let o = PlayOut::with_partners(&s, Some([(3, 0), (9, 0)])).run().expect("the match ended");
        assert_eq!((o.sets[o.winner], o.sets[1 - o.winner]), (1, 0));
    }
}
