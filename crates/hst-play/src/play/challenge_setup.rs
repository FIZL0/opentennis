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
    g.challenge.fixed_camera && g.score.games_played > 0
}
