//! B1093: every name plate the score boards can show this match, laid out under the match's loading screen, so the
//! name tags make their pictures there and not at the first point's board.

use bevy::prelude::*;
use hst_sim::flow::ShowState;
use hst_sim::score::Event;

use super::super::name_tags::{self, Plate, Rehearsal};
use super::super::{Game, Pads};
use super::{label_room, layout, Quad, Tex, View};

/// Lays out each board (point, tiebreak point, game, set) at every step of its show, from both ends, and keeps the
/// distinct plate sets for [`name_tags`] to make while the loading screen is up.
pub(in crate::play) fn rehearse(
    g: Res<Game>,
    pads: Res<Pads>,
    names: Option<Res<name_tags::Names>>,
    loading: Query<(), With<crate::mode::Loading>>,
    mut rehearsal: ResMut<Rehearsal>,
    mut done: Local<bool>,
) {
    if loading.is_empty() {
        *done = false;
        return;
    }
    if *done || g.players.len() < 2 {
        return;
    }
    *done = true;
    let n = g.players.len();
    let slots: Vec<usize> = (0..n).map(|i| pads.slot_of(i, n).unwrap_or(4)).collect();
    rehearsal.0 = boards(n, &slots, names.as_deref(), &g.score, g.rules.sets, [g.board.game_rise, g.board.game_drop]);
}

/// The distinct plate sets of every board's show for `n` players on `slots`.
pub(super) fn boards(n: usize, slots: &[usize], names: Option<&name_tags::Names>, score: &hst_sim::score::Score, sets_to_win: i32, [rise, drop]: [i32; 2]) -> Vec<Vec<Plate>> {
    let mut out: Vec<Vec<Plate>> = Vec::new();
    for event in [Event::Point, Event::TiebreakPoint, Event::Game, Event::Set] {
        for swapped in [false, true] {
            for stage in 0..4u8 {
                for t in -1..16 {
                    for fading_out in [false, true] {
                        let show = ShowState { event, stage, t, n: t.max(0), fading_out };
                        let view = View {
                            players: n,
                            slots: std::array::from_fn(|i| slots.get(i).copied().unwrap_or(4)),
                            ranks: [None; 4],
                            pill: [[128; 3]; 4],
                            rank_rgb: [[128; 3]; 4],
                            points: score.points,
                            scorer: 0,
                            deuce: score.deuce,
                            advantage: score.advantage,
                            deuce_count: score.deuce_count,
                            swapped,
                            show,
                            set_games: score.set_games,
                            set: score.set,
                            sets: score.sets,
                            sets_to_win,
                            match_over: false,
                            rise: rise.max(1),
                            drop: drop.max(1),
                            fin: None,
                        };
                        let mut quads = layout(&view);
                        let label = |q: &Quad| matches!(q.tex, Tex::Slot).then(|| (q.src[0] / 40.0) as usize);
                        let plates = name_tags::take(&mut quads, names, slots, label_room(Some(event)), label, |q| (q.dst, q.src, q.rgb, q.alpha));
                        if !plates.is_empty() && !out.contains(&plates) {
                            out.push(plates);
                        }
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "rehearse_tests.rs"]
mod tests;
