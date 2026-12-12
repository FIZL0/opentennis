//! B1147: the Menu Size the character select is drawn at, and the pages that open it with it. The select (and its
//! Ready-to-play confirm, the same page) gives up size until its cards fit (B616); the page it slides from under the
//! same title band (Match's Singles / Doubles, Gauntlet, Challenge, the Tournament: `slide::submenu`) takes that size
//! too, so the band and tab keep one size across the slide. On an iPhone on its side the Auto size (140%) is more than
//! the select fits (130% on an iPhone 15 Pro), so the bar used to shrink when Singles was picked.

use super::super::{Screen, confirm};

/// Whether `screen` is drawn at the select's size: the select, its confirm, or a page that opens it. B1148: the
/// Online screen too (the Daily challenge's page, whose Play opens the select); the online lobby and the online select
/// keep their own size (`online::lobby_scale`).
pub(in crate::play::main_menu) fn shares_select(screen: Screen) -> bool {
    matches!(screen, Screen::Chars | Screen::Confirm | Screen::Mode | Screen::Gauntlet | Screen::Challenge | Screen::Tournament | Screen::Online)
}

/// The largest Menu Size up to `k`, in steps of 5%, no smaller than `whole` (the 640×448 screen filling the view),
/// at which the select's cards keep their least height over the strip both while picking and on the confirm.
pub(in crate::play::main_menu) fn select_scale(aspect: f32, k: f32, whole: f32) -> f32 {
    let fits = |t: f32| confirm::cards_fit(aspect, t, false) && confirm::cards_fit(aspect, t, true);
    let mut t = k;
    while t > whole && !fits(t) {
        t = (t - 0.05).max(whole);
    }
    t
}
