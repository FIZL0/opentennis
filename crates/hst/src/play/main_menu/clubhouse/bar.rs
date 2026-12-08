//! The Clubhouse's pads / disc / version header (F53: along the foot, right; the pills have the top right; B815: no
//! back tab top left).

use super::*;

/// The header, bottom right: pads and disc, the build's version under it (as the list menu's). F56: pinned to the
/// view's foot (over the legend strip) and right edge, on a tall or short view as on 4:3.
pub(super) fn header(d: &mut Draw, m: &Menu, pads: usize) {
    d.anchor = Anchor::Centre;
    let [view_left, _, view_right, foot] = m.grid.view;
    // B924: on a touch screen on its side it ends left of the on-screen pad's face buttons, not under ✕
    // B980: only while the pad is up (a controller hides it: the corner as on desktop)
    let touch = super::layout::touch_laid(m);
    let right = m.grid.reach.face_left.filter(|_| touch && m.grid.reach.pad_top.is_none()).map_or(view_right, |f| view_right.min(f + 4.0));
    let head = format!(
        "{pads} pad{}  -  Disc: {}",
        if pads == 1 { "" } else { "s" },
        super::super::disc_text::serial()
    );
    let room = if right < view_right {
        // B924: the whole way from the view's left edge to there
        right - view_left - 32.0
    } else {
        640.0 + 2.0 * m.grid.extra - 16.0 - 180.0
    };
    let size = |d: &Draw, s: &str, size: f32| size * (room / d.width(s, size).max(1.0)).min(1.0);
    // B924: upright, over the touch pad (it fills the screen's foot)
    let foot = m.grid.reach.pad_top.filter(|_| touch).map_or(foot, |top| foot.min(top - 4.0));
    let (x, [head_y, version_y]) = (right - 16.0, header_rows(foot));
    let hs = size(d, &head, 14.0);
    let w = d.width(&head, hs);
    d.outlined(|d| d.text(&head, x - w, head_y, hs, WHITE));
    let version = super::super::home::version();
    let vs = size(d, &version, 10.0);
    let w = d.width(&version, vs);
    d.outlined(|d| d.text(&version, x - w, version_y, vs, WHITE));
    d.anchor = Anchor::Centre;
}

/// F56: the header's two lines' tops on a view whose foot is `foot`: the version's foot clear of it, the pads and disc
/// line over the version, both inside the room the layout keeps along the foot (`layout::FOOT_ROOM`).
pub(super) fn header_rows(foot: f32) -> [f32; 2] {
    [foot - 30.0, foot - 14.0]
}
