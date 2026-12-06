//! B952: the online lobby on a touch screen on its side keeps its cards, strip and Start in the lane between the
//! touch pad's stick and its face buttons (`Menu::lobby_sides`), as the Clubhouse keeps its tiles. A phone's lane is
//! narrow, so the lobby's Menu Size comes down until the lane is wide enough for it (`LANE_MIN`): everything a little
//! smaller, nothing under the pad.

use super::{Grid, Menu, Screen, safe_reach::Reach};

/// How wide the lobby's lane must be, in menu units: about a 4:3 window's columns (four cards and the strip at full
/// size; B936b's lobby lays out whole there).
pub(super) const LANE_MIN: f32 = 600.0;
/// The smallest Menu Size the lane takes the lobby down to (a very narrow lane stays cramped, its words still read).
const FLOOR: f32 = 0.6;

/// The lane's width (menu units) on `reach`: from the stick's right edge to the face buttons' left, 4 units clear of
/// each; `None` unless a touch pad on a screen on its side has them.
pub(super) fn width(reach: &Reach) -> Option<f32> {
    match (reach.stick, reach.face) {
        (Some(stick), Some(face)) if reach.row.is_some() && reach.pad_top.is_none() => Some(face[0] - stick[2] - 8.0),
        _ => None,
    }
}

/// Whether `m`'s page lays its columns out in the lane: the online lobby and the online select.
pub(super) fn uses_lane(m: &Menu) -> bool {
    m.online() && matches!(m.screen, Screen::Lobby | Screen::Chars)
}

/// The Menu Size for `m`'s page at size `k`, `grid_at(t)` its grid at size `t` (`safe_reach::of_window`'s reach):
/// `k`, or on a page in the lane of a touch screen on its side a step smaller at a time until the lane is `LANE_MIN`
/// wide and the cards keep their least height (`roster::Columns::whole`, as `fit_scale` brings the select down), no
/// smaller than `FLOOR`. `m.grid` is as it was after.
pub(super) fn scale(m: &mut Menu, k: f32, grid_at: impl Fn(f32) -> Grid) -> f32 {
    if !uses_lane(m) {
        return k;
    }
    let was = m.grid;
    let floor = FLOOR.min(k);
    let mut t = k;
    loop {
        m.grid = grid_at(t);
        let Some(lane) = width(&m.grid.reach) else {
            t = k;
            break;
        };
        if t <= floor || (lane >= LANE_MIN && m.columns().whole) {
            break;
        }
        t = (t - 0.05).max(floor);
    }
    m.grid = was;
    t
}

#[cfg(test)]
#[path = "pad_lane_tests.rs"]
mod tests;
