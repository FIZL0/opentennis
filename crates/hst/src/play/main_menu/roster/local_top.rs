//! B1116: the local select's top bar wears the shared title band and tab (`Draw::title_bar`), as the page before it
//! does (Match's Singles / Doubles, Gauntlet, Challenge, the Daily challenge, the Tournament), so a submenu change
//! keeps one bar: the band and tab stay put through the slide while the cards slide under them. Its pills (Settings,
//! the Mode button) sit under the band right of the tab, as the online lobby's (B911). The tab reads the Clubhouse
//! tile's name and wears its colour where the slide carries them over (`Slide::flow`), else the page before's own.

use super::super::look::{BAND, GAP};
use super::super::contest::Contest;
use super::super::{Draw, Menu, Screen, TITLES, title_bar};
use super::{MARGIN, PX, PY, pad_drop_local};

/// The Daily challenge page's band (`daily_challenge/draw.rs`).
const DAILY_BAND: [f32; 3] = [40.0, 96.0, 104.0];

/// The tab's words and the band's colour: the Clubhouse tile's that opened the flow, else the page the select came
/// from's own.
pub(in crate::play::main_menu) fn title(m: &Menu) -> (&'static str, [f32; 3]) {
    // the Clubhouse tile the flow left home by, as its first page's tab reads (B813) and the slide carries over
    if let Some(Some(t)) = super::super::clubhouse::opener_tile(m) {
        return (t.label, t.hue);
    }
    match m.contest {
        Some(Contest::Gauntlet) => TITLES[12],
        Some(Contest::Challenge) => TITLES[13],
        Some(Contest::Daily) => ("Daily Challenge", DAILY_BAND),
        None if m.tour.pick.is_some() => TITLES[11],
        None => TITLES[2],
    }
}

/// The local select's pill row under the band: as tall as its whole top bar was (60 mockup px), so its pills keep the
/// room they had over the cards (and their tap rings clear of the cards' buttons) at any size.
const ROW: f32 = 60.0;

/// How much taller the local select's top bar is than its old one: the shared band over the old pill row. 0 online
/// (`online::top_h` has it).
pub(in crate::play::main_menu) fn taller(m: &Menu) -> f32 {
    if m.online() { 0.0 } else { BAND }
}

/// The middle line of the pills' row under the band, on a view whose top is `t` (the touch pad's drop included).
pub(in crate::play::main_menu) fn row_mid(m: &Menu, t: f32) -> f32 {
    t + pad_drop_local(m) + BAND + ROW * PY / 2.0
}

/// The band and tab (the who's-playing chip with them, `title_bar::chipped`), dropped under the touch pad's shoulder
/// row on a phone on its side; returns where the row right of the tab (and chip) starts.
pub(in crate::play::main_menu) fn band(d: &mut Draw, m: &Menu) -> f32 {
    let [l, t, ..] = m.grid.view;
    let (words, rgb) = title(m);
    let from = d.hits.len();
    let tab = title_bar::dropped(band_drop(m), || d.title_bar(words, rgb));
    // B1141: the tab's Back arrow with it, under any pop-up (the Mode menu, the name picker): part of the bar, so it
    // stays while one is up
    if arrow(m) {
        title_bar::dropped(band_drop(m), || d.title_arrow());
    }
    d.anchor = super::super::Anchor::Centre;
    // the tab's slanted right side where the row's middle is (the band's units are the window's, its top the view's),
    // or where its chip is, past it
    let y = (row_mid(m, t) - t).min(title_bar::chip_y(band_drop(m)).unwrap_or(f32::MAX));
    let side = tab.sides(y).1 + GAP * PX;
    // the tab's Back stops where the row's pills start, so a finger in a pill's tap ring below or beside it gets the
    // pill (the Mode page has nothing beside its tab)
    let back = super::super::pointer::press(|k| k.back = true);
    for h in d.hits[from..].iter_mut().filter(|h| h.act == back && h.rect[0] < 0.0) {
        h.rect[2] = h.rect[2].min(side - h.rect[0]);
    }
    l + side
}

/// B1127: how far the select's band and tab drop under the touch pad's shoulder row: as far as the page before's
/// did, so the bar doesn't move in the slide: Match's page drops its band (B1116), a contest's page (Gauntlet, Challenge,
/// the Daily challenge, the Tournament) doesn't. The pills' row under it drops either way (`row_mid`), clear of the
/// shoulder row.
fn band_drop(m: &Menu) -> f32 {
    if m.contest.is_none() && m.tour.pick.is_none() { pad_drop_local(m) } else { 0.0 }
}

/// The Settings pill at `x` on the row (where it shows); where the next thing on the row starts.
pub(in crate::play::main_menu) fn settings(d: &mut Draw, m: &Menu, x: f32) -> f32 {
    use super::super::settings_pill as pill;
    // B1141: kept (dimmed, no tap) under the Mode menu, so the row doesn't shift while it's up
    let under = m.mode_local.is_some() && m.settings_pill_room();
    if !m.settings_pill_shows() && !under {
        return x;
    }
    let h = pill::select_h(m) * PY;
    let rect = [x, row_mid(m, m.grid.view[1]) - h / 2.0, pill::width(d, h), h];
    let hits = d.hits.len();
    pill::draw(d, rect);
    if under {
        d.hits.truncate(hits);
    }
    rect[0] + rect[2] + 12.0 * PX
}

/// The page's own words (Choose your player, Ready to play?, the contest's pick) on the row from `x` to `right`,
/// smaller where the room is short, left out where it's too short to read.
pub(in crate::play::main_menu) fn words(d: &mut Draw, m: &Menu, words: &str, x: f32, right: f32) {
    let size = 20.0 * PY * ((right - x) / d.width(words, 20.0 * PY).max(1.0)).min(1.0);
    if size < 11.0 * PY {
        return;
    }
    let mid = row_mid(m, m.grid.view[1]);
    d.outlined(|d| d.text(words, x, mid - size / 2.0, size, super::super::WHITE));
}

/// The row's right end: the view's right margin.
pub(in crate::play::main_menu) fn right(m: &Menu) -> f32 {
    m.grid.view[2] - MARGIN * PX
}

/// Whether the title tab shows its Back arrow (`Draw::title_arrow`) for the local select: the tab is its Back, as
/// Match's page's is (B1141: the Mode menu up over it too, as a pop-up leaves the bar alone). B1127: only where the page before showed it too (Match's page): a
/// contest's select (Gauntlet, Challenge, the Daily challenge, a Tournament match) keeps its page's tab without it,
/// so the arrow doesn't pop in mid-slide.
pub(in crate::play::main_menu) fn arrow(m: &Menu) -> bool {
    !m.online() && matches!(m.screen, Screen::Chars | Screen::Confirm) && m.contest.is_none() && m.tour.pick.is_none()
}

/// How far the title band is dropped under the touch pad's shoulder row on `m`'s page (Match's page and the local
/// select; 0 elsewhere the arrow shows).
pub(in crate::play::main_menu) fn drop(m: &Menu) -> f32 {
    match m.screen {
        Screen::Mode => m.pad_drop(),
        Screen::Chars | Screen::Confirm => band_drop(m),
        _ => 0.0,
    }
}
