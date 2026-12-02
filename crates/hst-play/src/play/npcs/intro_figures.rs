//! The court's figures through the court intro (B853): the original runs their ordinary tick on every intro tick,
//! as during play, while the match itself is held. So the walkers keep playing the cheer the match's start gave them
//! (clapping while the intro's applause plays), court 5's creature crowd keeps waving and its stadium marks keep
//! jumping, and the gallery manager counts its ticks from the intro's start. The first serve then restarts all of it
//! as before (`point_news`).
//!
//! Each intro tick, in the match's order: the crowd's step, each walker's tick (its moves, then its animation; none
//! in the rain), then, after the gallery's cheer (`intro::sounds`), the marks' step and the manager's tick count
//! (none in the rain, with the gallery silent). Their draws come from the intro's own copy of the court generator,
//! the one the gallery's cheer uses, so the match's generators stay as the setup left them; with more than one
//! player the walkers' cheer draws nothing anyway.

use bevy::prelude::*;
use hst_sim::npc;

use super::{Game, Npcs, at, show};
use crate::character::{self, Motion};

/// One intro tick of the crowd and the walkers, before the gallery's cheer.
pub(in crate::play) fn tick(npcs: &mut Npcs, g: &Game, raining: bool, roll: &mut impl FnMut() -> u32) {
    npcs.crowd.iter_mut().for_each(|(c, _)| c.step());
    if raining {
        return;
    }
    let players = g.rules.players as u32;
    let mut spots: Vec<[f32; 4]> = npcs.walkers.iter().map(|(_, w, _)| w.wander.world[3]).collect();
    let near: Vec<[f32; 4]> = g.players.iter().map(|p| at(p.pos)).collect();
    let (b, v) = (g.flight.ball.pos, g.flight.ball.vel);
    for (_, w, _) in &mut npcs.walkers {
        // nothing to react to in the intro, so the side to turn to is never read
        let mut around = npc::Around { players: &near, ball: at(b), ball_vel: [v[0], v[1], v[2], 0.0], walkers: &mut spots, world: &g.world.0, side: 0.0 };
        w.step_around(players, false, npcs.tick, roll, &mut around);
    }
}

/// The gallery manager's rest of the intro tick, after its cheer: the marks' step, then its tick count.
pub(in crate::play) fn manager(npcs: &mut Npcs, roll: &mut impl FnMut() -> u32) {
    npcs.cheers.step(roll);
    npcs.tick += 1;
}

/// Draw each walker at its tick's frame and spot after the intro's generic motion tick (`character::tick`), which
/// would otherwise play its clip freely.
pub(in crate::play) fn show_walkers(npcs: Option<Res<Npcs>>, mut q: Query<&mut Motion>, mut turn: Query<&mut Transform, With<character::Rig>>) {
    for (e, w, _) in npcs.iter().flat_map(|n| &n.walkers) {
        if let Ok(mut m) = q.get_mut(*e) {
            show(&mut m, w.anim as usize, w.frame, w.looping);
        }
        if let Ok(mut t) = turn.get_mut(*e) {
            let scale = t.scale;
            t.set_if_neq(Transform::from_matrix(Mat4::from_cols_array_2d(&w.wander.world)).with_scale(scale));
        }
    }
}
