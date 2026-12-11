//! B1062: on a court mod, a replay shot's eye can end up where it can't see the play: behind or inside the court's
//! scenery (a TV studio's wall between the eye and the ball), or out past the court's scenery, where the view is
//! empty void. The shots' scripts were made for the disc courts, so on a court mod each drawn replay view is checked
//! against the court file's opaque triangles: the eye must stand within the scenery's ground plan and see the ball,
//! and at least one player, and (B1135) have the ball or a player in its frame. The match camera's own eyes always
//! pass, and the plan reaches out to them: the court is drawn for those (a TV studio's match camera stands back past
//! its open side). A shot that can't on its first frame (or for [`HIDDEN_FRAMES`] in a row later) gives way to the
//! next shot its list picks, and when no pick can see the play to the match camera. On a disc court there are no
//! triangles and nothing is checked: every pick is as before. The picks are the replay camera's own (not the match's
//! random draws), and a replay never feeds its views back to the match (B1028a).

use bevy::prelude::*;
use hst_sim::camera::{View, ASPECT};
use hst_sim::cutaway::Look;

use super::super::{Figure, Game};
use super::{ReplayCamera, ReplayFloor};
use crate::character::Motion;

/// Frames in a row a running shot may lose sight of the play (a pillar passing in front) before it gives way.
pub(in crate::play) const HIDDEN_FRAMES: u32 = 8;

/// Picks tried in one frame before the match camera takes over.
pub(in crate::play) const TRIES: usize = 4;

/// How far short of the ball (or a player's chest) the sight line stops, so the ground it lies on or a wall it
/// touches doesn't count (m).
const SHORT: f32 = 0.3;

/// How near an eye the match camera has used a replay eye counts as the match camera's own view (m).
const SAME_EYE: f32 = 0.5;

/// Match camera eyes kept at most.
const MATCH_EYES: usize = 64;

/// How high a player's chest is above their feet (m; game space: up is −y).
const CHEST: f32 = 1.0;

/// How a replay shot was picked, to pick again when it can't see the play.
#[derive(Clone, Copy, Debug)]
pub(super) enum Pick {
    /// A recorded shot's camera: the ball's class and the hitter's looks.
    Shot(u8, Look),
    /// The closing shot: the last hitter's and the one before's looks.
    End(Look, Look),
    /// A tracking shot.
    Tracking,
}

/// What a replay eye has to see past on this court: the court mod's opaque triangles (game space, up −y) and their
/// ground plan; empty on a disc court.
#[derive(Resource, Default)]
pub(in crate::play) struct ReplaySight {
    tris: Vec<[Vec3; 3]>,
    lo: Vec3,
    hi: Vec3,
    /// Frames in a row the shot showing hasn't seen the play.
    hidden: u32,
    /// The eyes the match camera has shown this court from: the court is drawn for those, so a replay eye there sees
    /// what the match did, and the ground plan reaches out to them (the match camera stands back past a studio's open
    /// side).
    match_eyes: Vec<Vec3>,
}

/// Why a replay view can't see the play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::play) enum Blind {
    /// The eye stands out past the court's scenery.
    Outside,
    /// Scenery stands between the eye and the ball.
    Ball,
    /// Scenery stands between the eye and every player.
    Players,
    /// B1135: the ball and every player are out of the shot's frame (it looks away from the play).
    Frame,
}

impl ReplaySight {
    pub(super) fn new(tris: Vec<[Vec3; 3]>) -> Self {
        let (lo, hi) = tris
            .iter()
            .flatten()
            .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| {
                (lo.min(*v), hi.max(*v))
            });
        ReplaySight {
            tris,
            lo,
            hi,
            hidden: 0,
            match_eyes: Vec::new(),
        }
    }

    /// The match camera showed the court from `eye`.
    pub(super) fn match_eye(&mut self, eye: Vec3) {
        if self.tris.is_empty()
            || self.match_eyes.len() >= MATCH_EYES
            || self.match_eyes.iter().any(|e| e.distance(eye) < SAME_EYE)
        {
            return;
        }
        self.match_eyes.push(eye);
        (self.lo, self.hi) = (self.lo.min(eye), self.hi.max(eye));
    }

    /// Why an eye at `eye` can't see the ball at `ball` and at least one of the players standing at `feet`; `None`
    /// when it can, or on a disc court.
    pub(super) fn blind(&self, eye: Vec3, ball: Vec3, feet: &[Vec3]) -> Option<Blind> {
        if self.tris.is_empty() || self.match_eyes.iter().any(|e| e.distance(eye) < SAME_EYE) {
            return None;
        }
        // the ground plan only: an open-air court's eye may stand higher than its tallest piece
        if eye.x < self.lo.x || eye.x > self.hi.x || eye.z < self.lo.z || eye.z > self.hi.z {
            return Some(Blind::Outside);
        }
        if self.blocked(eye, ball) {
            return Some(Blind::Ball);
        }
        if !feet.is_empty() && feet.iter().all(|f| self.blocked(eye, *f - Vec3::Y * CHEST)) {
            return Some(Blind::Players);
        }
        None
    }

    /// B1135: [`Self::blind`] for the eye of `view`, and blind also when the ball and every player's feet and chest
    /// are out of its frame (its horizontal half-angle, and the screen's 4:3 height, so a wider window only shows
    /// more). `None` on a disc court or from a match camera eye.
    pub(super) fn blind_view(&self, view: &View, ball: Vec3, feet: &[Vec3]) -> Option<Blind> {
        let eye = Vec3::from(view.eye);
        if let Some(why) = self.blind(eye, ball, feet) {
            return Some(why);
        }
        if self.tris.is_empty() || self.match_eyes.iter().any(|e| e.distance(eye) < SAME_EYE) {
            return None;
        }
        let across = view.fov.tan();
        let in_frame = |p: Vec3| {
            let [x, y, z] = view.local(p.to_array());
            z > 0.0 && x.abs() <= z * across && y.abs() <= z * across * ASPECT
        };
        let seen = in_frame(ball) || feet.iter().any(|f| in_frame(*f) || in_frame(*f - Vec3::Y * CHEST));
        (!seen).then_some(Blind::Frame)
    }

    /// B1066: a court mod's sight check (a disc court has nothing to check).
    pub(in crate::play) fn checks(&self) -> bool {
        !self.tris.is_empty()
    }

    /// B1066: why a post-point cut-away's eye at `eye` can't see the player it films, standing at `feet`: out past the
    /// court's scenery, or scenery between the eye and their chest; `None` when it can, or on a disc court.
    pub(in crate::play) fn cut_away_blind(&self, eye: Vec3, feet: Vec3) -> Option<Blind> {
        if self.tris.is_empty() || self.match_eyes.iter().any(|e| e.distance(eye) < SAME_EYE) {
            return None;
        }
        if eye.x < self.lo.x || eye.x > self.hi.x || eye.z < self.lo.z || eye.z > self.hi.z {
            return Some(Blind::Outside);
        }
        self.blocked(eye, feet - Vec3::Y * CHEST).then_some(Blind::Players)
    }

    /// Whether an opaque triangle crosses the line from `eye` to [`SHORT`] before `to`.
    fn blocked(&self, eye: Vec3, to: Vec3) -> bool {
        let d = to - eye;
        let len = d.length();
        if len <= SHORT {
            return false;
        }
        let end = eye + d * ((len - SHORT) / len);
        let (lo, hi) = (eye.min(end), eye.max(end));
        let d = end - eye;
        self.tris.iter().any(|t| {
            let (tlo, thi) = (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]));
            if tlo.cmpgt(hi).any() || thi.cmplt(lo).any() {
                return false;
            }
            // Möller–Trumbore, both faces
            let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
            let p = d.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-9 {
                return false;
            }
            let inv = 1.0 / det;
            let s = eye - t[0];
            let u = s.dot(p) * inv;
            if !(0.0..=1.0).contains(&u) {
                return false;
            }
            let q = s.cross(e1);
            let v = d.dot(q) * inv;
            if v < 0.0 || u + v > 1.0 {
                return false;
            }
            (0.0..=1.0).contains(&(e2.dot(q) * inv))
        })
    }
}

/// The replay sight's triangles, built again whenever a match (or its court mod) is set up.
pub(super) fn build(
    mut commands: Commands,
    court: Option<Res<crate::mods_court::MatchCourt>>,
    g: Option<Res<Game>>,
) {
    let Some(g) = g else { return };
    if !g.is_added() && !court.as_ref().is_some_and(|c| c.is_added()) {
        return;
    }
    let tris = court.map_or_else(Vec::new, |c| {
        crate::court_mod::opaque(&c.0, g.players.len() <= 2)
    });
    commands.insert_resource(ReplaySight::new(tris));
}

/// B1137: a court mod's `__clear` pieces keep clearing the eye's view while a replay runs
/// ([`crate::court_mod::ClearsInReplay`]): its tracking shot stands at the match camera's eye, behind a hall's end
/// wall the match sees through; every other eye behind one is already blind here.
pub(super) fn clears(mut commands: Commands, g: Option<Res<Game>>, mut held: Local<bool>) {
    let want = g.is_some_and(|g| g.instant.replaying);
    if want == *held {
        return;
    }
    *held = want;
    if want {
        commands.insert_resource(crate::court_mod::ClearsInReplay);
    } else {
        commands.remove_resource::<crate::court_mod::ClearsInReplay>();
    }
}

/// The pick again: the next shot its list gives.
fn again(rc: &mut ReplayCamera, pick: Pick, players: usize) -> u8 {
    match pick {
        Pick::Shot(ty, who) => rc.picks.shot(ty, who),
        Pick::End(a, b) => rc.picks.end(a, b),
        // (the pair's other shot: `ReplayCamera::tracking` would start the pair over)
        Pick::Tracking => rc.picks.tracking(rc.changes, players),
    }
}

/// `show`, and on a court mod a view that can't see the play swapped for the next pick that can, or the match
/// camera when none does.
pub(super) fn show(
    g: &mut Game,
    rc: &mut ReplayCamera,
    q: &Query<(&Figure, &Motion)>,
    ground: &ReplayFloor,
    sight: &mut ReplaySight,
    cut_away: bool,
) {
    let match_view = g.cam.view;
    // (a post-point cut-away's eye is no match camera's: it may stand in the scenery itself)
    if !cut_away {
        sight.match_eye(Vec3::from(match_view.eye));
    }
    for _ in 0..TRIES {
        let fresh = rc.shot.as_ref().is_some_and(|s| s.fov == 0.0);
        if fresh {
            sight.hidden = 0;
        }
        super::show(g, rc, q, ground);
        let Some(n) = rc.shot.as_ref().map(|s| s.number) else {
            return;
        };
        let p = g.flight.ball.pos;
        let feet: Vec<Vec3> = g
            .players
            .iter()
            .map(|p| Vec3::new(p.pos[0], p.pos[1], p.pos[2]))
            .collect();
        let Some(why) = sight.blind_view(&g.cam.view, Vec3::new(p[0], p[1], p[2]), &feet) else {
            sight.hidden = 0;
            return;
        };
        sight.hidden += 1;
        if !fresh && sight.hidden < HIDDEN_FRAMES {
            return;
        }
        let e = g.cam.view.eye;
        info!(
            "replay camera {n:#x} can't see the play on this court ({why:?}, eye {:.1} {:.1} {:.1})",
            e[0], e[1], e[2]
        );
        let Some(pick) = rc.pick else { break };
        let listed = rc.listed;
        let next = again(rc, pick, g.players.len());
        if next == n {
            break;
        }
        rc.start(next, listed);
        rc.pick = Some(pick);
    }
    // the match camera, cut to
    rc.shot = None;
    g.cam.view = match_view;
    g.prev_view = match_view;
}

#[cfg(test)]
#[path = "sight_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cutaway_sight_tests.rs"]
mod cutaway_tests;
