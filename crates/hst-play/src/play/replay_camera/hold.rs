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

/// At the replay's first drawn tick `t`: the unmarked own replay opens on its first shot; any other replay brings on at
/// once the shot that would replace the one showing within half a second. `replay_pace` plans that tick in the tick the
/// replay starts, before this step first sees the replay; a first drawn tick already past is taken at once.
pub(super) fn first_drawn(rc: &mut ReplayCamera, pace: &Pace, t: i32) {
    if rc.drawn || pace.first_drawn().is_none_or(|t0| t < t0) {
        return;
    }
    rc.drawn = true;
    if pace.half_speed() {
        let n = rc.picks.first_shot();
        rc.start(n, false);
        (rc.opened, rc.closed, rc.hand_over, rc.hand_to) = (true, true, t + cutaway::FIRST_SHOT_HOLD, n + 1);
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

/// B1057: the game's own replay of a point with no marked shot picks nothing before its first drawn tick, so its unseen
/// fast-forward leaves the lists' counters as they were (the original's serve list skipped no shot over two such
/// replays among 27: context/b1016/log.txt).
pub(super) fn unseen_unmarked(rc: &ReplayCamera, pace: &Pace) -> bool {
    pace.half_speed() && !rc.drawn
}

/// The unmarked own replay's first shot hands over to the one numbered after it.
pub(super) fn hand_over(rc: &mut ReplayCamera, t: i32) {
    if rc.hand_over != 0 && t >= rc.hand_over {
        rc.hand_over = 0;
        rc.start(rc.hand_to, false);
    }
}

/// The drawn replay's frames the shot showing has been on screen, counted on from tick `t`.
pub(super) fn count(rc: &mut ReplayCamera, pace: &Pace, t: i32) {
    if rc.drawn && rc.shot.is_some() {
        rc.drawn_frames += pace.frames(t);
    }
}

/// At the end of a listed shot's window (tick `t`, not the last shot's): it stays on while it has been drawn under half
/// a second, or while the tracking shot that would follow it would show under half a second before the next pick.
pub(super) fn keeps(rc: &ReplayCamera, pace: &Pace, t: i32) -> bool {
    if !rc.drawn {
        return false;
    }
    let pick = rc.recs.get(rc.next).filter(|r| rc.pick_at > t && rc.pick_starts(r)).map(|_| rc.pick_at);
    rc.drawn_frames < MIN_HOLD || pick.is_some_and(|p| (t..p).map(|k| pace.frames(k)).sum::<u32>() < MIN_HOLD)
}
