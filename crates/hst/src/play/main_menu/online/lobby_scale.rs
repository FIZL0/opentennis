//! B975: the online lobby's and online select's Menu Size from the window alone. Before, the lobby kept the chosen
//! size whatever it held, so on a big Menu Size its foot broke into four rows and squeezed the seats' cards to
//! nothing, while the select beside it came down a size (`fit_scale`): going between them, or changing a setting
//! that moved the lobby between them, rescaled the whole screen. Now both take the largest size up to the chosen one
//! at which the lobby lays out whole with every seat count and card mix it can have, so nothing in the room changes
//! the size.

use super::super::super::{Grid, Menu, Screen, confirm, frame, roster};
use roster::{MARGIN, PX, PY};

/// F154b: the height the lobby's cards keep over their least (mockup px): the touch pad's narrower lane can break the
/// foot under them into more rows, and an empty lobby must still not scroll then (B1080).
const SPARE: f32 = 16.0;

/// Whether the online lobby lays out whole at Menu Size `k` on a view `aspect` wide: under its top bar, over its
/// foot (the lobby's cells and Start, `frame::foot`), every seat's card keeps a row of tiles (`Columns::whole`) for 1
/// to 4 seats and any mix of full and compact cards, with [`SPARE`] left. Only the window decides it (no notice band,
/// no touch pad).
pub(in crate::play::main_menu) fn fits(aspect: f32, k: f32) -> bool {
    let [l, t, r, b] = Grid::fit_at(aspect, k).view;
    let top = t + super::super::draw::TALLER * PY;
    let [_, y, _, h] = frame::foot([l + MARGIN * PX, top, r - MARGIN * PX, b], false).stage;
    (1..=4usize).all(|n| (0..1u8 << n).all(|mask| roster::columns_mixed([l, top, r, y + h - SPARE * PY], n, std::array::from_fn(|p| mask >> p & 1 == 1)).whole))
}

/// The smallest Menu Size the fit comes down to on a view `aspect` wide: the size that fills the screen (as
/// `fit_scale`'s floor).
fn floor(aspect: f32) -> f32 {
    let (s, v) = hst_base::widescreen::menu_shares(aspect, 1.0);
    1.0 / s.max(v)
}

/// Whether `m`'s page takes the lobby's size: the online lobby and the online select (one screen, M121).
pub(in crate::play::main_menu) fn uses(m: &Menu) -> bool {
    m.online() && matches!(m.screen, Screen::Lobby | Screen::Chars)
}

/// The Menu Size for `m`'s page from size `k` (`fit_scale`'s) on a view `aspect` wide: on the lobby's pages a step
/// smaller at a time until the lobby and the select both lay out whole ([`fits`], `confirm::cards_fit`), no smaller
/// than the size that fills the screen; `k` elsewhere. The same steps `fit_scale` takes the select down by, so the
/// lobby and the select land on one size.
pub(in crate::play::main_menu) fn scale(m: &Menu, aspect: f32, k: f32) -> f32 {
    if !uses(m) {
        return k;
    }
    let whole = floor(aspect);
    let mut t = k;
    // B1147: the select's cards on its confirm too, as the local select's size (`roster::fit`)
    while t > whole && !(fits(aspect, t) && confirm::cards_fit(aspect, t, false) && confirm::cards_fit(aspect, t, true)) {
        t = (t - 0.05).max(whole);
    }
    t
}

#[cfg(test)]
#[path = "lobby_scale_tests.rs"]
mod tests;
