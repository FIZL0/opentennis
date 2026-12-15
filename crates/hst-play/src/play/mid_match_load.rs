//! B1093: arms the mid-match load guard (`hst_base::mid_match_load`) while a match is on screen: its loading screen
//! is down. A switch to another mode, or the loading screen going up again, disarms it. B1093a: so does the match
//! being decided: what follows match point (the ceremony's voice and music read off the frame, the still the screen
//! holds while the ceremony is built behind it, the result screen) is the end screens' cover, not play.

use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(crate::mid_match_load::plugin).add_systems(First, arm);
}

fn arm(game: Option<Res<super::Game>>, loading: Query<(), With<crate::mode::Loading>>) {
    // B1093a1: the score starts over the moment match point is played; the result table, kept from then until the
    // next match, says it was decided
    crate::mid_match_load::arm(guarded(game.map(|g| g.score.match_over || g.match_stats.result.is_some()), loading.is_empty()));
}

/// Whether the guard is on: a match (`over`: whether it has been decided) on screen with no loading screen up, and
/// not yet decided.
fn guarded(over: Option<bool>, no_loading: bool) -> bool {
    over == Some(false) && no_loading
}

#[cfg(test)]
#[path = "mid_match_load_tests.rs"]
mod tests;
