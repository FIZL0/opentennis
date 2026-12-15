//! F135a: on a touch screen, the player's card has a Favorite button for the character under its cursor, the star gold
//! once it is a favorite (outlined while not), with the word beside it where the footer is wide enough. A tap is what
//! △ does: the character in or out of the favorites.
//! B1161: the button sits in the card's footer, left of the Confirm button, not over the model in the thumbnail.

use super::super::ui_icons::UiIcon;
use super::touch_band::{LEAST_BUTTON, MIN_TAP};
use super::*;

/// Player `p`'s Favorite button at the right end of the footer room `[x, y, w, h]` (the menu `m` the cursor reads
/// from), when this machine's tap picks for the card and the favorites take it (a face shown, not Random, not ready).
/// The width it takes from the footer, gap included (0 when it isn't drawn).
pub(super) fn fav_button(d: &mut Draw, m: &Menu, p: usize, [x, y, w, h]: [f32; 4], mine: bool) -> f32 {
    // (the lobby's cards are its seats: a tap there is the seat's, △ its handicap)
    if !mine || !m.settings_pill_room() || m.screen == super::super::Screen::Lobby || m.players[p].ready || m.players[p].random || m.face_hidden(p) {
        return 0.0;
    }
    let Some(cell) = m.grid_cell(p) else { return 0.0 };
    let on = m.favorite(cell);
    // as tall as the Confirm button beside it: a thumb's, up into the grid's last row no further than the band
    let [_, ty, _, th] = m.card_columns(p).parts(p).top;
    let bottom = y + h;
    let ph = MIN_TAP.min(bottom - ty - th).max(LEAST_BUTTON).max(h);
    let (star, ts, pad) = (ph * 0.68, (13.0 * PY).max(11.0), 7.0 * PX);
    let word = "Favorite";
    let full = pad + star + 5.0 * PX + d.width(word, ts) + pad;
    // the word where the footer keeps room for its line beside it, else the star alone
    let pw = if full <= w * 0.5 { full } else { ph.max(MIN_TAP) };
    let r = [x + w - pw, bottom - ph, pw, ph];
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
    if pw > ph.max(MIN_TAP) {
        d.text(word, sx + star + 5.0 * PX, r[1] + (ph - ts) / 2.0, ts, if on { GOLD } else { WHITE });
    }
    // over the card's own tap (the Grid hit under it), a thumb's height up from the footer's bottom
    let tap = MIN_TAP.max(ph);
    d.hit([r[0], bottom - tap, pw, tap], pointer::press(|k| k.card = true));
    pw + 8.0 * PX
}

#[cfg(test)]
#[path = "fav_button_tests.rs"]
mod tests;
