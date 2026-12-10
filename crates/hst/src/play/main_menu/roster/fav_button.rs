//! F135a: on a touch screen, the player's card has a Favorite button for the character under its cursor: a pill in
//! the thumbnail's top-right corner, the star gold once it is a favorite (outlined while not), with the word beside it
//! where the thumbnail is wide enough. A tap is what △ does: the character in or out of the favorites.

use super::super::ui_icons::UiIcon;
use super::*;

/// Player `p`'s Favorite button over the thumbnail `[x, y, w, h]` (the menu `m` the cursor reads from), when this
/// machine's tap picks for the card and the favorites take it (not Random, not ready).
pub(super) fn fav_button(d: &mut Draw, m: &Menu, p: usize, [x, y, w, h]: [f32; 4], mine: bool) {
    // (the lobby's cards are its seats: a tap there is the seat's, △ its handicap)
    if !mine || !m.settings_pill_room() || m.screen == super::super::Screen::Lobby || m.players[p].ready || m.players[p].random {
        return;
    }
    let Some(cell) = m.grid_cell(p) else { return };
    let on = m.favorite(cell);
    // a finger's size even where the phone's card is small: 28 menu units at least, while the thumbnail allows
    let ph = (30.0 * PY).max(28.0).min(h * 0.4);
    let (star, ts, pad) = (ph * 0.68, (13.0 * PY).max(11.0), 7.0 * PX);
    let word = "Favorite";
    let full = pad + star + 5.0 * PX + d.width(word, ts) + pad;
    let pw = if full <= w * 0.7 { full } else { ph };
    let r = [x + w - pw - 4.0 * PX, y + 4.0 * PY, pw, ph];
    look::outlined_pill(d, r, if on { hex(look::INK) } else { hex(look::GREY) }, 2.0);
    let sx = if pw == ph { r[0] + (pw - star) / 2.0 } else { r[0] + pad };
    let sy = r[1] + (ph - star) / 2.0;
    if on {
        d.ui_icon(UiIcon::Favorite, [sx, sy, star], GOLD, 128.0);
    } else {
        // outlined: the star in ink over a white one a hair bigger
        d.ui_icon(UiIcon::Favorite, [sx - 1.0, sy - 1.0, star + 2.0], WHITE, 128.0);
        d.ui_icon(UiIcon::Favorite, [sx + 1.0, sy + 1.0, star - 2.0], hex(look::GREY), 128.0);
    }
    if pw > ph {
        d.text(word, sx + star + 5.0 * PX, r[1] + (ph - ts) / 2.0, ts, if on { GOLD } else { WHITE });
    }
    // over the card's own tap (the Grid hit under it)
    d.hit([r[0] - 4.0 * PX, r[1] - 4.0 * PY, r[2] + 8.0 * PX, r[3] + 8.0 * PY], pointer::press(|k| k.card = true));
}
