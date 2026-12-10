//! F135: on touch the menus work by taps alone: every page with a title tab shows a Back button pinned top-left, the
//! tab moved right to make room, and a tap on it does what ○ did there.

use super::super::super::controls::Bindings;
use super::super::super::widescreen::Anchor;
use super::super::{Dev, Grid, Menu, Screen, Tex, drawn, pointer};
use super::{BACK_BOX, Trap, lead, with_taps};

/// The pages with a title tab the brief names, each as a test can open it.
fn pages() -> Vec<(&'static str, Menu)> {
    let keys = [Some(Dev::Keys), None, None, None];
    let net = || super::super::online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
    let mut daily = Menu { screen: Screen::Online, seats: keys, net: net(), ..Menu::default() };
    daily.net.daily.open = true;
    let mut cont = Menu { seats: keys, ..Menu::default() };
    cont.saved.open = true;
    vec![
        ("Daily", daily),
        ("Gauntlet", Menu { screen: Screen::Gauntlet, seats: keys, ..Menu::default() }),
        ("Challenge", Menu { screen: Screen::Challenge, seats: keys, ..Menu::default() }),
        ("Tournament", Menu { screen: Screen::Tournament, seats: keys, ..Menu::default() }),
        ("Continue", cont),
        ("Settings", Menu { screen: Screen::Display, seats: keys, ..Menu::default() }),
        ("Mods", Menu { screen: Screen::Mods, seats: keys, ..Menu::default() }),
        ("Find a lobby", Menu { screen: Screen::Lobbies, seats: keys, net: net(), ..Menu::default() }),
        ("Mode", Menu { screen: Screen::Mode, seats: keys, ..Menu::default() }),
    ]
}

/// Where a page is: its screen and the pop-ups a Back closes.
fn place(m: &Menu) -> (Screen, bool, bool) {
    (m.screen, m.net.daily.open, m.saved.open)
}

fn back() -> pointer::Act {
    pointer::press(|k| k.back = true)
}

/// Whether `[x, y, w, h]` boxes `a` and `b` overlap.
fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

#[test]
fn every_page_has_a_back_button_top_left_that_goes_back() {
    let text = super::super::pointer::tests::text_with_mods(0);
    let [bx, by, bw, bh] = BACK_BOX;
    let middle = [bx + bw / 2.0, by + bh / 2.0];
    for aspect in [19.5 / 9.0, 4.0 / 3.0] {
        for (name, page) in pages() {
            let m = Menu { grid: Grid::fit(aspect), ..page };
            let d = with_taps(true, || drawn(&m, &text, &Bindings::default(), &[], 0, 0.0));
            // the button: its pill pinned to the window's left
            assert!(d.out.iter().any(|q| q.anchor == Anchor::Sides && q.dst == BACK_BOX), "{name} {aspect}: no Back button");
            // the topmost hit under its middle is Back (later hits are on top)
            let top = d.hits.iter().rev().find(|h| matches!(h.anchor, Anchor::Sides | Anchor::Span) && h.rect[0] <= middle[0] && middle[0] <= h.rect[0] + h.rect[2] && h.rect[1] <= middle[1] && middle[1] <= h.rect[1] + h.rect[3]);
            assert_eq!(top.map(|h| h.act), Some(back()), "{name} {aspect}: a tap on Back isn't Back");
            // nothing else to tap under it (at 4:3 the page's own units are the window's)
            if aspect == 4.0 / 3.0 {
                for h in d.hits.iter().filter(|h| h.act != back() && h.rect[2] < 600.0 && h.rect[3] < 400.0) {
                    assert!(!overlap(h.rect, BACK_BOX), "{name}: {:?} under the Back button", h);
                }
            }
            // and a tap on it goes back, as ○ did
            let mut tapped = m.clone();
            tapped.point(Dev::Keys, back(), true);
            let mut circle = m.clone();
            let mut k = super::super::Press::default();
            k.back = true;
            circle.step(Dev::Keys, k);
            assert_ne!(place(&tapped), place(&m), "{name} {aspect}: Back went nowhere");
            assert_eq!(place(&tapped), place(&circle), "{name} {aspect}: Back isn't ○");
        }
    }
}

#[test]
fn the_title_tab_makes_room_and_only_on_touch() {
    let text = super::super::pointer::tests::text_with_mods(0);
    let m = Menu { screen: Screen::Gauntlet, seats: [Some(Dev::Keys), None, None, None], grid: Grid::fit(4.0 / 3.0), ..Menu::default() };
    // the tab's left slant clear of the button's right end down its height
    let tab = with_taps(true, || Trap::tab(120.0));
    let [bx, by, bw, bh] = BACK_BOX;
    for y in [by, by + bh / 2.0, (by + bh).min(tab.foot)] {
        assert!(tab.sides(y).0 >= bx + bw + 2.0, "the tab over the Back button at {y}");
    }
    // a controller's page: no button, the tab where it was
    let d = with_taps(false, || drawn(&m, &text, &Bindings::default(), &[], 0, 0.0));
    assert!(!d.out.iter().any(|q| q.dst == BACK_BOX && q.tex == Tex::Solid));
    assert_eq!(with_taps(false, lead), 0.0);
    assert!(with_taps(true, lead) > 0.0);
}

/// The court and umpire pickers cover the screen's Back: on touch their header has its own, the title moved past
/// it, and a tap on it is ○ (the picker shut, the old choice back).
#[test]
fn the_pickers_have_their_own_back() {
    let text = super::super::pointer::tests::text_with_mods(0);
    for aspect in [19.5 / 9.0, 4.0 / 3.0] {
        for (name, sel, was) in [("Court select", 1, 8), ("Umpire select", 4, 2)] {
            let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], grid: Grid::fit(aspect), ..Menu::default() };
            (m.sel, m.court, m.umpire) = (sel, 8, 2);
            m.picking = Some(was);
            let d = with_taps(true, || drawn(&m, &text, &Bindings::default(), &[], 0, 0.0));
            let off = with_taps(false, || drawn(&m, &text, &Bindings::default(), &[], 0, 0.0));
            let backs = |d: &super::super::Draw| d.hits.iter().filter(|h| h.act == back() && h.rect[2] < 200.0).map(|h| h.rect).collect::<Vec<_>>();
            let mine: Vec<[f32; 4]> = backs(&d).into_iter().filter(|r| !backs(&off).contains(r)).collect();
            assert_eq!(mine.len(), 1, "{name} {aspect}: the panel's Back");
            let [x, y, w, h] = mine[0];
            let middle = [x + w / 2.0, y + h / 2.0];
            let top = d.hits.iter().rev().find(|h| h.rect[0] <= middle[0] && middle[0] <= h.rect[0] + h.rect[2] && h.rect[1] <= middle[1] && middle[1] <= h.rect[1] + h.rect[3]);
            assert_eq!(top.map(|h| h.act), Some(back()), "{name} {aspect}: something over the panel's Back");
            let mut tapped = m.clone();
            tapped.point(Dev::Keys, back(), true);
            assert_eq!(tapped.picking, None, "{name} {aspect}: Back left the picker open");
            assert_eq!(tapped.screen, Screen::Confirm, "{name} {aspect}");
        }
    }
}
