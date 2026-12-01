//! The Clubhouse's back tab, top left, and the pads / disc / version header (F53: along the foot, right; the pills
//! have the top right).

use super::*;

/// B811: the tab's words: this screen is the Main Menu, and Back from it leads to the title screen.
pub(super) const TAB_WORDS: &str = "Title Screen";
/// Their size, and the pill's width round them: the back arrow before them and the room either side.
const TAB_SIZE: f32 = 22.0;
const TAB_ROOM: f32 = 46.0;

/// The tab, top left (the original's yellow Main Menu); Back for the pointer, as the other screens' title tabs. As
/// wide as its words need, never narrower than `rect`.
pub(super) fn tab(d: &mut Draw, rect: [f32; 4]) {
    d.anchor = Anchor::Centre;
    let [x, y, w, h] = rect;
    let w = w.max(d.width(TAB_WORDS, TAB_SIZE) + TAB_ROOM);
    d.pill_at([x, y, w, h], [INK, WHITE, [128.0, 110.0, 20.0]], 128.0);
    // the back arrow inside the pill, the words after it
    d.text("<", x + 12.0, y + 5.0, 24.0, INK);
    d.label(TAB_WORDS, x + w / 2.0 + 9.0, y + 6.0, TAB_SIZE, w - 38.0, INK);
    d.hit([x, y, w, h], pointer::press(|k| k.back = true));
}

/// The header, bottom right: pads and disc, the build's version under it (as the list menu's). F56: pinned to the
/// view's foot (over the legend strip) and right edge, on a tall or short view as on 4:3.
pub(super) fn header(d: &mut Draw, m: &Menu, pads: usize) {
    d.anchor = Anchor::Centre;
    let [_, _, right, foot] = m.grid.view;
    let head = format!(
        "{pads} pad{}  -  Disc: {}",
        if pads == 1 { "" } else { "s" },
        super::super::disc_text::serial()
    );
    let room = 640.0 + 2.0 * m.grid.extra - 16.0 - 180.0;
    let size = |d: &Draw, s: &str, size: f32| size * (room / d.width(s, size).max(1.0)).min(1.0);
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
