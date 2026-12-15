//! B1008: pills for the presses only a pad button (or the touch pad's labelled buttons) reached: a desktop mouse
//! clicks them, a finger taps them. Each says what its button says in the screen's key legend and sends that press,
//! so a pill is only up while its button does something there. A row of them sits right-aligned in the screen's top
//! band (Gauntlet, Challenge, Tournament standings, Continue) or in a panel's header (the umpire picker).

use super::legend::Act as L;
use super::look::{self, INK, c};
use super::{Draw, Press, WHITE, pointer};

/// The press a legend act's button sends, for the acts a pill stands in for (△, □, Select, Start).
pub(super) fn press_of(a: L) -> Option<Press> {
    let mut k = Press::default();
    match a {
        L::Card => k.card = true,
        L::Page => k.page = true,
        L::Hand => k.hand = true,
        L::Name | L::Go => k.name = true,
        _ => return None,
    }
    Some(k)
}

/// The entries of a screen's legend whose act is one of `acts`, as pills: their words and what a tap on one sends.
pub(super) fn from_legend<S: AsRef<str>>(legend: &[(L, S)], acts: &[L]) -> Vec<(String, pointer::Act)> {
    legend
        .iter()
        .filter(|(a, _)| acts.contains(a))
        .filter_map(|(a, w)| press_of(*a).map(|k| (w.as_ref().to_string(), pointer::Act::Press(k))))
        .collect()
}

/// A pill's width for `words` at `size` (B1072: with its button's key before them, `act` the press it sends).
pub(super) fn width(d: &Draw, words: &str, size: f32, act: pointer::Act) -> f32 {
    d.width(words, size) + size * 1.6 + look::key_room(look::tap_glyph(act), size)
}

/// One pill `r` with `words` at `size`: white in a dark rim, as the Controllers screen's header pill; a tap is `act`.
/// B1072: its button's key (the device last used's) before the words.
pub(super) fn pill(d: &mut Draw, r: [f32; 4], words: &str, size: f32, act: pointer::Act) {
    d.pill_at(r, [c(INK), WHITE, WHITE], 128.0);
    look::keyed_words(d, r, look::tap_glyph(act), words, size, c(INK));
    d.hit(r, act);
}

/// `pills` side by side, the last ending at `right`, tops at `y`, `h` tall, words at `size`; those that would start
/// left of `left` are left out (the first ones). Returns where the leftmost drawn starts (`right` with none).
pub(super) fn row(d: &mut Draw, pills: &[(String, pointer::Act)], [left, right, y, h]: [f32; 4], size: f32) -> f32 {
    let gap = size * 0.6;
    let mut x = right;
    for (words, act) in pills.iter().rev() {
        let w = width(d, words, size, *act);
        if x - w < left {
            break;
        }
        x -= w;
        pill(d, [x, y, w, h], words, size, *act);
        x -= gap;
    }
    if x < right { x + gap } else { right }
}

/// The pills in a framed screen's top band (Gauntlet, Challenge, Tournament, Continue): at the top right of view
/// `[l, t, r, _]` (the window's edges, so they hang from its top as the band does at any aspect), clear of the title
/// tab; their words smaller (down to 3/4) where they'd not all fit.
pub(super) fn band(d: &mut Draw, view: [f32; 4], pills: &[(String, pointer::Act)]) {
    let [l, t, r, _] = view;
    let (left, right, size) = (l + TAB, r - 16.0, 13.0);
    let need: f32 = pills.iter().map(|(w, a)| width(d, w, size, *a) + size * 0.6).sum();
    let size = size * ((right - left) / need.max(1.0)).clamp(0.75, 1.0);
    row(d, pills, [left, right, t + 8.0, 22.0], size);
}

/// Room left of a framed screen's top band pills for its title tab (the widest, Tournament's, ends near 220).
const TAB: f32 = 240.0;

#[cfg(test)]
#[path = "pad_pills_tests.rs"]
mod tests;
