//! B1029b: how long replay shots hold once the replay is drawn, as the original's do (black-box over PINE, journal
//! 2026-12-09-b1029-replay-camera-choice). Our skip to the replay's first drawn tick is instant where the original's
//! fast-forward is seen, so a shot that would come on for a frame or two after it gives way to the next one there.
//! The game's own replay of a point with no marked shot opens on the fast-forwarded replay's first shot, which hands
//! over to the shot numbered after it and holds to the end: no other shot is picked and no closing shot follows.

use super::{Rec, ReplayCamera};
use crate::play::replay_pace::Pace;
use hst_sim::cutaway;

/// The fewest frames a replay shot stays on screen once the replay is drawn (half a second).
const MIN_HOLD: u32 = 30;

impl ReplayCamera {
    /// Whether the pick for record `r` starts a shot: the serve's or a marked shot's; a fixed tracking shot (0xe..0x10)
    /// on screen holds off all but a winning shot's.
    pub(super) fn pick_starts(&self, r: &Rec) -> bool {
        let tracking_fixed = self.shot.as_ref().is_some_and(|s| (0xe..=0x10).contains(&s.number));
        (r.ty == 0 || r.kind != 0) && (!tracking_fixed || matches!(r.kind, 3 | 6))
    }
}

/// At the replay's first drawn tick `t`: the unmarked own replay opens on its first shot; any other replay brings on
/// at once the shot that would replace the one showing within half a second.
pub(super) fn first_drawn(rc: &mut ReplayCamera, pace: &Pace, t: i32) {
    if rc.drawn || pace.first_drawn().is_none_or(|t0| t < t0) {
        return;
    }
    rc.drawn = true;
    if pace.half_speed() {
        let n = rc.picks.first_shot();
        rc.start(n, false);
        (rc.opened, rc.closed, rc.hand_over) = (true, true, t + cutaway::FIRST_SHOT_HOLD);
        return;
    }
    let pick = rc.recs.get(rc.next).filter(|r| rc.pick_at > t && rc.pick_starts(r)).map(|_| rc.pick_at);
    let window = (rc.listed && !rc.closed && rc.window > t).then_some(rc.window);
    let Some(change) = pick.into_iter().chain(window).min() else { return };
    let frames: u32 = (t..change).map(|k| pace.frames(k)).sum();
    if frames < MIN_HOLD {
        if pick == Some(change) {
            rc.pick_at = t;
        } else {
            rc.window = t;
        }
    }
}

/// The unmarked own replay's first shot hands over to the one numbered after it.
pub(super) fn hand_over(rc: &mut ReplayCamera, t: i32) {
    if rc.hand_over != 0
        && t >= rc.hand_over
        && let Some(n) = rc.shot.as_ref().map(|s| s.number + 1)
    {
        rc.hand_over = 0;
        rc.start(n, false);
    }
}
