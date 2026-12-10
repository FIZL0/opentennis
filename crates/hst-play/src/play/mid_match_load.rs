//! B1093: arms the mid-match load guard (`hst_base::mid_match_load`) while a match is on screen: its loading screen
//! is down. A switch to another mode, or the loading screen going up again, disarms it.

use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(crate::mid_match_load::plugin).add_systems(First, arm);
}

fn arm(game: Option<Res<super::Game>>, loading: Query<(), With<crate::mode::Loading>>) {
    crate::mid_match_load::arm(game.is_some() && loading.is_empty());
}
