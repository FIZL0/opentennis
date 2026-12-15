//! B1092: a replay shot eases onto its role frames' new players. At a hit, the last hitter, the one before them and
//! the coming record's subject change player. A shot that reads them would snap from one player to the other there:
//! the moving tracking camera 0x8 turns toward the last hitter. Within one shot, the view now eases from the view on
//! the old players' frames to the view on the new ones, over [`EASE_FRAMES`] drawn frames, so slow motion eases as
//! smoothly as full speed. A new shot is a cut and starts on the frames as they are.

use bevy::math::Vec3;
use hst_sim::camera::View;

/// Drawn frames the view takes to ease onto the new players (0.4 s at 60 fps).
pub(super) const EASE_FRAMES: u32 = 24;

/// Who a shot's changing role frames show: the last hitter, the one before them, and the coming record (its index).
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Roles {
    pub(super) last: usize,
    pub(super) before: usize,
    pub(super) coming: usize,
}

/// The easing of a shot's view onto its role frames' new players.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct RoleEase {
    /// The frames the tick being shown stays on screen (1 at full speed, more in slow motion).
    pub(super) frames: u32,
    /// Who the frames showed last tick; while easing, what it eases from and the drawn frames since the change.
    now: Option<Roles>,
    from: Option<From>,
    done: u32,
    /// The view drawn last tick.
    shown: Option<View>,
}

/// What the view eases from: the view on the players the frames showed before the change, or (a change while easing)
/// the view drawn then, held.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub(super) enum From {
    Roles(Roles),
    View(View),
}

impl RoleEase {
    /// This tick's roles are `roles`: while easing, who the view eases from and how far onto the new view it is
    /// (0 to 1, eased in and out). `cut`: the shot has just started, nothing to ease from. `holds`: the shot keeps
    /// its first frame's references, so a change of player can't move it.
    pub(super) fn step(&mut self, cut: bool, holds: bool, roles: Roles) -> Option<(From, f32)> {
        if cut || holds || self.now.is_none() {
            (self.now, self.from, self.done) = (Some(roles), None, 0);
            return None;
        }
        if self.now != Some(roles) {
            // a change while easing eases on from the view drawn last
            self.from = match (self.from, self.shown) {
                (Some(_), Some(v)) => Some(From::View(v)),
                _ => self.now.map(From::Roles),
            };
            self.done = 0;
            self.now = Some(roles);
        }
        let from = self.from?;
        self.done += self.frames.max(1);
        if self.done >= EASE_FRAMES {
            self.from = None;
            return None;
        }
        let t = self.done as f32 / EASE_FRAMES as f32;
        Some((from, t * t * (3.0 - 2.0 * t)))
    }

    /// The view drawn this tick (what a change while easing eases on from).
    pub(super) fn drawn(&mut self, view: View) {
        self.shown = Some(view);
    }
}

/// View `a` moved `t` of the way to `b`: the eye in a straight line, the axes turned (kept square), the field of view
/// in between. Axes too far apart to turn between (a half turn) go straight to `b`'s.
pub(super) fn blend(a: &View, b: &View, t: f32) -> View {
    let v = |r: [f32; 3]| Vec3::from_array(r);
    let lerp = |i: usize| v(a.rot[i]).lerp(v(b.rot[i]), t);
    let f = lerp(2);
    if f.length() < 0.1 {
        return *b;
    }
    let f = f.normalize();
    let d = lerp(1);
    let d = (d - f * d.dot(f)).normalize();
    let r = lerp(0);
    let r = (r - f * r.dot(f) - d * r.dot(d)).normalize();
    View { rot: [r.to_array(), d.to_array(), f.to_array()], eye: v(a.eye).lerp(v(b.eye), t).to_array(), fov: a.fov + (b.fov - a.fov) * t }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R0: Roles = Roles { last: 0, before: 1, coming: 2 };
    const R1: Roles = Roles { last: 1, before: 0, coming: 3 };

    /// A change of player eases over `EASE_FRAMES` drawn frames (fewer ticks when each tick stays longer on screen);
    /// a cut, or a shot that holds its frames, doesn't ease.
    #[test]
    fn a_new_player_eases_in_and_a_cut_snaps() {
        let mut e = RoleEase { frames: 1, ..Default::default() };
        assert_eq!(e.step(true, false, R0), None);
        let ts: Vec<f32> = (0..EASE_FRAMES).map_while(|_| e.step(false, false, R1)).map(|(from, t)| {
            assert_eq!(from, From::Roles(R0));
            t
        }).collect();
        assert_eq!(ts.len() as u32, EASE_FRAMES - 1);
        assert!(ts.windows(2).all(|w| w[1] > w[0] && w[1] - w[0] < 0.07), "{ts:?}");
        assert_eq!(e.step(false, false, R1), None);
        let mut e = RoleEase { frames: 4, ..Default::default() };
        e.step(false, false, R0);
        assert_eq!((0..EASE_FRAMES).map_while(|_| e.step(false, false, R1)).count() as u32, EASE_FRAMES / 4 - 1);
        let mut e = RoleEase { frames: 1, ..Default::default() };
        e.step(false, false, R0);
        assert_eq!(e.step(true, false, R1), None);
        assert_eq!(e.step(false, true, R0), None);
        // a change while easing eases on from the view drawn last
        let mut e = RoleEase { frames: 1, ..Default::default() };
        e.step(false, false, R0);
        e.step(false, false, R1);
        let v = View { rot: [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]], eye: [1.0, 2.0, 3.0], fov: 0.5 };
        e.drawn(v);
        let r2 = Roles { last: 0, before: 1, coming: 4 };
        assert_eq!(e.step(false, false, r2).map(|(f, _)| f), Some(From::View(v)));
    }

    /// Halfway between two views a quarter turn apart, the axes are square and the eye is midway.
    #[test]
    fn a_blended_view_stays_square() {
        let a = View { rot: [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]], eye: [0.0; 3], fov: 0.5 };
        let b = View { rot: [[0.0, 0.0, -1.0], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]], eye: [10.0, 0.0, 0.0], fov: 0.7 };
        let m = blend(&a, &b, 0.5);
        let v = |r: [f32; 3]| Vec3::from_array(r);
        let [r, d, f] = m.rot.map(v);
        assert!(r.dot(d).abs() < 1e-5 && r.dot(f).abs() < 1e-5 && d.dot(f).abs() < 1e-5);
        assert!((f.length() - 1.0).abs() < 1e-5 && (f.x - f.z).abs() < 1e-5);
        let [ar, ad, af] = a.rot.map(v);
        assert!((r.cross(d).dot(f) - ar.cross(ad).dot(af)).abs() < 1e-4, "the views' handedness");
        assert_eq!((m.eye[0], m.fov), (5.0, 0.6));
    }
}
