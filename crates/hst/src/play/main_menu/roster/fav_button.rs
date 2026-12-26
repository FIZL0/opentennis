//! F135a: on a touch screen, the player's card has a Favorite button for the character under its cursor, the star gold
//! once it is a favorite (outlined while not). A tap is what △ does: the character in or out of the favorites.
//! F154c: the star alone, the last of the card's controls (`touch_controls`), not in the footer.

use super::super::ui_icons::UiIcon;
use super::*;

/// The Favorite button drawn in `b`, `on` once the character is one.
pub(super) fn star_button(d: &mut Draw, b @ [x, y, w, h]: [f32; 4], on: bool) {
    look::outlined_pill(d, b, if on { hex(look::INK) } else { hex(look::GREY) }, 2.0);
    let star = (h * 0.72).min(w);
    let (sx, sy) = (x + (w - star) / 2.0, y + (h - star) / 2.0);
    if on {
        d.ui_icon(UiIcon::Favorite, [sx, sy, star], GOLD, 128.0);
    } else {
        // outlined: the star in the pill's grey over a white one a hair bigger
        d.ui_icon(UiIcon::Favorite, [sx - 1.0, sy - 1.0, star + 2.0], WHITE, 128.0);
        d.ui_icon(UiIcon::Favorite, [sx + 1.0, sy + 1.0, star - 2.0], hex(look::GREY), 128.0);
    }
}

#[cfg(test)]
#[path = "fav_button_tests.rs"]
mod tests;
