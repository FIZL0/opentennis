//! The Clubhouse's top bar: the back tab, top left, and the pads / disc / version header, top right.

use super::*;

/// The tab, top left (the original's yellow Main Menu); Back for the pointer, as the other screens' title tabs.
pub(super) fn tab(d: &mut Draw, rect: [f32; 4]) {
    d.anchor = Anchor::Centre;
    let [x, y, w, h] = rect;
    d.pill_at(rect, [INK, WHITE, [128.0, 110.0, 20.0]], 128.0);
    // the back arrow inside the pill, the words after it
    d.text("<", x + 12.0, y + 5.0, 24.0, INK);
    d.label("Main Menu", x + w / 2.0 + 9.0, y + 6.0, 22.0, w - 38.0, INK);
    d.hit([x, y, w, h], pointer::press(|k| k.back = true));
}

/// The header's right: pads and disc, the build's version under it (as the list menu's).
pub(super) fn header(d: &mut Draw, m: &Menu, pads: usize) {
    d.anchor = Anchor::Sides;
    let head = format!(
        "{pads} pad{}  -  Disc: {}",
        if pads == 1 { "" } else { "s" },
        super::super::disc_text::serial()
    );
    let room = 640.0 + 2.0 * m.grid.extra - 16.0 - 180.0;
    let size = |d: &Draw, s: &str, size: f32| size * (room / d.width(s, size).max(1.0)).min(1.0);
    let hs = size(d, &head, 14.0);
    let w = d.width(&head, hs);
    d.outlined(|d| d.text(&head, 624.0 - w, 16.0, hs, WHITE));
    let version = super::super::home::version();
    let vs = size(d, &version, 10.0);
    let w = d.width(&version, vs);
    d.outlined(|d| d.text(&version, 624.0 - w, 34.0, vs, WHITE));
    d.anchor = Anchor::Centre;
}
