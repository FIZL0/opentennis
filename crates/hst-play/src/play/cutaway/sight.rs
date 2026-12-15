//! B1066: on a court mod, a post-point cut-away's camera can stand where it can't see the player it films: out past
//! the court's scenery, behind a set piece, or inside one of the court's people (the layout court's walkers stand
//! where the mod may have put a stage; a replay's own cut-away, B996, shows them, as nothing is hidden while a replay
//! runs, B995). The shots' scripts were made for the disc courts, so on a court mod each cut-away view is checked as
//! a replay view is (B1062's [`ReplaySight`]: the eye within the scenery's ground plan, the line to the player's chest
//! clear of its opaque triangles), and while the hiding by the eye stands down, against the court's people too: one
//! that would be hidden in a live cut-away for coming right up in front of the lens (`net_hide::in_front`, B887)
//! blinds it. A shot that can't see on its first frame (or for `HIDDEN_FRAMES` in a row later) gives way to the next
//! shot its list picks, and when no pick can see the player the match camera stays until the next point. On a disc
//! court nothing is checked: every pick is as before. The picks are the cut-away lists' own (never the match's
//! random draws).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use hst_sim::camera::View;
use hst_sim::cutaway::{PickInput, Shot};

use super::super::npcs::Npcs;
use super::super::replay_camera::sight::{Blind, HIDDEN_FRAMES, ReplaySight, TRIES};
use super::{Director, Figure, Game, Motion};

/// What a cut-away's view is checked against.
#[derive(SystemParam)]
pub(in crate::play) struct Seen<'w, 's> {
    sight: Option<Res<'w, ReplaySight>>,
    npcs: Option<Res<'w, Npcs>>,
    /// The match's hiding by the eye stands down (a replay, the intro).
    off: Option<Res<'w, crate::cull::Off>>,
    children: Query<'w, 's, &'static Children>,
    at: Query<'w, 's, &'static GlobalTransform>,
}

/// Why a cut-away can't see its player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Why {
    Scenery(Blind),
    /// One of the court's people stands right in front of the lens.
    Person,
}

impl Seen<'_, '_> {
    /// Why `view` can't see the player standing at `feet`; `None` when it can, or with nothing to check.
    fn blind(&self, sight: &ReplaySight, view: &View, feet: Vec3) -> Option<Why> {
        if let Some(b) = sight.cut_away_blind(Vec3::from(view.eye), feet) {
            return Some(Why::Scenery(b));
        }
        let npcs = self.npcs.as_deref().filter(|_| self.off.is_some())?;
        // each person's box: their rig's joints in game space, as B887 boxes them
        npcs.people()
            .any(|rig| {
                let (lo, hi) = self
                    .children
                    .iter_descendants(rig)
                    .filter_map(|e| self.at.get(e).ok())
                    .map(|t| t.translation() * Vec3::new(1.0, -1.0, -1.0))
                    .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)));
                lo.cmple(hi).all() && super::super::net_hide::in_front(view, lo, hi)
            })
            .then_some(Why::Person)
    }
}

/// How the cut-away on screen was picked, to pick again.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Repick {
    team: bool,
    game_end: bool,
    lost: bool,
    low: bool,
    replays: i32,
    character: i32,
    /// The shown player is a mod's (no close-up, `super::pick`).
    own: bool,
}

impl Repick {
    pub(super) fn new(i: &PickInput, own: bool) -> Self {
        Repick { team: i.team, game_end: i.game_end, lost: i.lost, low: i.low, replays: i.replays, character: i.character, own }
    }

    fn input(&self) -> PickInput {
        PickInput { team: self.team, game_end: self.game_end, lost: self.lost, low: self.low, replays: self.replays, character: self.character }
    }
}

/// `super::show`, and on a court mod a view that can't see its player swapped for the next pick that can, or the
/// match camera (the view this tick held before) when none does.
pub(super) fn show(g: &mut Game, d: &mut Director, q: &Query<(&Figure, &Motion)>, seen: &Seen) {
    let Some(sight) = seen.sight.as_deref().filter(|s| s.checks()) else {
        return super::show(g, d, q);
    };
    let match_view = g.cam.view;
    for _ in 0..TRIES {
        let fresh = d.shot.as_ref().is_some_and(|s| s.0.fov == 0.0);
        if fresh {
            d.hidden = 0;
        }
        super::show(g, d, q);
        let Some((n, shown)) = d.shot.as_ref().map(|s| (s.0.number, s.2)) else { return };
        let p = &g.players[shown];
        let Some(why) = seen.blind(sight, &g.cam.view, Vec3::new(p.pos[0], p.pos[1], p.pos[2])) else {
            d.hidden = 0;
            return;
        };
        d.hidden += 1;
        if !fresh && d.hidden < HIDDEN_FRAMES {
            return;
        }
        let e = g.cam.view.eye;
        info!("cut-away shot {n:#x} can't see player {shown} on this court ({why:?}, eye {:.1} {:.1} {:.1})", e[0], e[1], e[2]);
        let Some(r) = d.repick else { break };
        let next = super::pick(&d.lists, &mut d.counters, &r.input(), r.own);
        if next == n {
            break;
        }
        info!("cut-away shot {next:#x} on player {shown} instead");
        if let Some(s) = d.shot.as_mut() {
            s.0 = Shot::new(&d.shots, next, d.mirror);
        }
    }
    // the match camera, cut to, until the next point
    d.shot = None;
    d.given_up = true;
    g.cam.view = match_view;
    g.prev_view = match_view;
}
