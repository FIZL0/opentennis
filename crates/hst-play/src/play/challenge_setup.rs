//! A Challenge match's own rules, passed as match flags by Challenge's launch: the fixed camera ("Camera - same side",
//! `--fixed-camera`, F19). Outside Challenge every one is off and a match plays as before.

use bevy::prelude::*;

use super::Game;

/// The Challenge flags of a match (`--fixed-camera`); the default, every rule off, outside Challenge.
#[derive(Resource, Default, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Flags {
    /// The match camera stays at the human's starting end for the whole match instead of turning with the human at
    /// a change of ends.
    pub fixed_camera: bool,
}

impl Flags {
    /// The flags among a match's command line `args` (the rest are ignored).
    pub fn from_args<S: AsRef<str>>(args: &[S]) -> Self {
        let mut f = Flags::default();
        for a in args {
            if a.as_ref() == "--fixed-camera" {
                f.fixed_camera = true;
            }
        }
        f
    }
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
    use hst_sim::score::Score;

    /// The camera stays put from the first game's end to the match's: in a later set too, at its first serve.
    #[test]
    fn challenge_setup_fixed_camera_through_sets() {
        assert!(!super::under_way(&Score::default()), "the first serve takes the human's end");
        assert!(super::under_way(&Score { games_played: 1, ..Score::default() }));
        assert!(super::under_way(&Score { sets: [0, 1], games_played: 0, ..Score::default() }), "the second set's first serve");
    }

    /// The flags from a match's command line.
    #[test]
    fn challenge_setup_flags_from_args() {
        assert_eq!(super::Flags::from_args(&["--play", "--fixed-camera"]), super::Flags { fixed_camera: true });
        assert_eq!(super::Flags::from_args(&["--play"]), super::Flags::default());
    }
}
