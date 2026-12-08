//! B1007: the Settings pill in the top bar of the character select (left of the Mode pill) and of the online lobby
//! (left of Copy link) on a touch screen: a tap opens the Settings pages as the legend's Settings key (O, a pad's R3)
//! does (`over.rs`). The touch pad has no R3, so on a phone it is the only way there from these screens.

use super::frame;
use super::pointer::{self, OK};
use super::roster::PX;
use super::{Dev, Draw, Menu, Press, WHITE};

/// The pill's press: the Settings key.
pub(super) const TAP: Press = Press { ok: false, settings: true, ..OK };

/// The pill's words.
const WORDS: &str = "Settings";

impl Menu {
    /// Whether the pill shows: played by touch (the touch pad in the menus' reach, or a touch page), and the Settings
    /// key would open the pages here for the device a tap is (1P's, `pointer::device`).
    pub(super) fn settings_pill_shows(&self) -> bool {
        let touch = self.grid.reach.row.is_some() || self.grid.reach.pad_top.is_some() || super::step_sys::touch_page();
        let dev = match self.lead() {
            Some(Dev::Pad(e)) => Dev::Pad(e),
            _ => Dev::Keys,
        };
        touch && self.settings_here(dev)
    }
}

/// The words' height on a pill `h` tall.
fn size(h: f32) -> f32 {
    h * 0.5
}

/// How wide the pill is at height `h`.
pub(super) fn width(d: &Draw, h: f32) -> f32 {
    d.width(WORDS, size(h)) + 28.0 * PX
}

/// The pill at `rect` (left, top, width, height), and its tap.
pub(super) fn draw(d: &mut Draw, rect: [f32; 4]) {
    let [x, y, w, h] = rect;
    frame::ringed(d, rect, h / 2.0, 2.0 * PX, WHITE, Some(frame::BUTTON));
    let s = size(h);
    d.label(WORDS, x + w / 2.0, y + (h - s) / 2.0, s, w - 12.0 * PX, WHITE);
    d.hit(rect, pointer::Act::Press(TAP));
}

/// The pill's place left of `right` (its right edge) in a top bar row at `y`, `h` tall, if it fits right of `left`.
pub(super) fn place(d: &Draw, left: f32, right: f32, y: f32, h: f32) -> Option<[f32; 4]> {
    let w = width(d, h);
    let x = right - 8.0 * PX - w;
    (x >= left).then_some([x, y, w, h])
}

/// The height of the select's top bar pills (the Mode pill's).
pub(super) const SELECT_H: f32 = 30.0;

#[cfg(test)]
mod tests;
