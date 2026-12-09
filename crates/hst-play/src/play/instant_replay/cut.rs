//! B1052: the instant replay's sound cut. A few ticks after the replay's set-up the original keys off every sound the
//! match has sounding (crowd, court, emotes, umpire), on a fast release, and drops the sounds still to key on:
//! 5 ticks on for a replay □ (or △) asked for, 15 for the game's own (PCSX2 slot 4, B1034's probe).

use super::super::Game;
use bevy::prelude::*;

/// Ticks from the set-up of a replay □ or △ asked for to its cut.
const ASKED: i32 = 5;
/// Ticks from the set-up of the game's own replay to its cut.
const OWN: i32 = 15;

/// The replay tick (`Instant::ticks`) the cut is due on, while it waits. Sound side, outside the snapshot.
#[derive(Resource, Default)]
pub(super) struct Due(Option<i32>);

/// A replay was just set up: its cut is due `ASKED` or `OWN` ticks on.
pub(super) fn schedule(w: &mut World) {
    let i = &w.resource::<Game>().instant;
    let at = i.ticks + if i.start == super::Start::Highlight { OWN } else { ASKED };
    w.insert_resource(Due(Some(at)));
}

/// End of each tick: the cut once its tick has come; a live set-up before it (no replay playing) drops it.
pub(super) fn run(w: &mut World) {
    let Some(at) = w.get_resource::<Due>().and_then(|d| d.0) else { return };
    let i = &w.resource::<Game>().instant;
    let (replaying, now) = (i.replaying, i.ticks);
    if replaying && now < at {
        return;
    }
    w.resource_mut::<Due>().0 = None;
    if replaying {
        super::super::reaction_voices::cut(w);
    }
}
