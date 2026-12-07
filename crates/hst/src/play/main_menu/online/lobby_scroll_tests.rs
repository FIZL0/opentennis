use super::super::super::super::{Grid, Menu, Screen, fit_scale};
use super::super::scale::scale;
use bevy::prelude::default;

/// The lobby with the relay's notice band up (`HST_MENU=lobby-relay`: the code still going up), at the size it takes
/// on a window `a` wide at Menu Size `k`.
fn relay(a: f32, k: f32, doubles: bool) -> Menu {
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::super::sample(&mut m);
    m.net.joinable = false;
    m.net.hosting = true;
    let r = m.net.room.as_mut().unwrap();
    r.doubles = doubles;
    if !doubles {
        r.seats.truncate(2);
    }
    m.doubles = doubles;
    m.grid = Grid::fit_at(a, scale(&m, a, fit_scale(Screen::Lobby, a, k)));
    m
}

/// B975a (the brief's check: the relay notice band at Menu Size 150 % and 200 % on 16:9): the band over the cards
/// pushed them down until they lost their row of tiles; now they keep it.
#[test]
fn relay_band_keeps_a_row_of_tiles() {
    for a in [21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 1.0, 9.0 / 16.0] {
        for k in [1.0, 1.5, 2.0] {
            for doubles in [true, false] {
                let m = relay(a, k, doubles);
                assert!(super::super::super::draw::band_h(&m, 600.0) > 0.0, "no notice band");
                let c = m.columns();
                let cards: Vec<[f32; 4]> = (0..c.n).map(|p| c.parts(p).card).collect();
                assert!(c.whole, "{a} {k} doubles {doubles}: the cards lose their tiles ({cards:?})");
            }
        }
    }
}

/// The relay lobbies whose rows area scrolls (21:9 and 1:1 at 150 % and 200 %; 16:9 fits).
fn scrolling() -> Vec<(String, Menu)> {
    let mut out = Vec::new();
    for a in [21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 1.0, 9.0 / 16.0] {
        for k in [1.5, 2.0] {
            for doubles in [true, false] {
                let m = relay(a, k, doubles);
                if m.lobby_rows().extra > 0.0 {
                    out.push((format!("{a} {k} doubles {doubles}"), m));
                }
            }
        }
    }
    assert!(!out.is_empty(), "no relay lobby scrolls");
    out
}

/// Whether `item` sits in the rows area (the top bar's buttons don't).
fn in_area(item: super::super::Item) -> bool {
    use super::super::Item;
    !matches!(item, Item::Mode | Item::Button("Code" | "Copy Link" | "Public" | "Paste"))
}

/// The cursor on any card, setting or button under the top bar brings it whole into the rows area (the keys, the pad,
/// and the wheel and drags that step the cursor); on the top bar's buttons the area stays where it was.
#[test]
fn follows_the_cursor() {
    for (what, mut m) in scrolling() {
        let items = m.items();
        let mut moved = false;
        for (i, &item) in items.iter().enumerate().chain(items.iter().enumerate().rev()) {
            m.sel = i;
            let was = m.lobby_top;
            moved |= super::follow(&mut m);
            assert!(!super::follow(&mut m), "{what}: {item:?} still moving");
            let [top, bottom] = m.lobby_area();
            if !in_area(item) {
                assert_eq!(m.lobby_top, was, "{what}: {item:?} on the top bar scrolled the rows");
                continue;
            }
            let [_, y, _, h] = m.lobby_rects_geo()[i];
            assert!(y >= top - 0.01 && y + h <= bottom + 0.01, "{what}: {item:?} at {y}..{} out of {top}..{bottom}", y + h);
            assert!(m.columns().whole, "{what}: the cards lose their tiles");
        }
        assert!(moved, "{what}: never scrolled");
    }
}

/// Scrolled, nothing under the header or the legend takes a tap: every seat's, setting's and button's tap is cut to
/// the rows area, and a card scrolled away has none. The scroll bar is drawn.
#[test]
fn taps_cut_to_the_area() {
    use super::super::super::super::pointer::{Act, tests::hits};
    for (what, mut m) in scrolling() {
        let items = m.items();
        for i in [items.len() - 1, 0] {
            m.sel = i;
            super::follow(&mut m);
            let [top, bottom] = m.lobby_area();
            for h in hits(&m).0 {
                let Act::Row(j, _) = h.act else { continue };
                if !in_area(items[j]) {
                    continue;
                }
                let [_, y, _, hh] = h.rect;
                assert!(y >= top - 0.01 && y + hh <= bottom + 0.01, "{what}: {:?}'s tap at {y}..{} out of {top}..{bottom}", items[j], y + hh);
            }
        }
    }
}

/// Where the rows fit (no band, the size the window gives), nothing scrolls and nothing moves.
#[test]
fn fits_without_scrolling() {
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::super::sample(&mut m);
    m.grid = Grid::fit_at(16.0 / 9.0, scale(&m, 16.0 / 9.0, fit_scale(Screen::Lobby, 16.0 / 9.0, 2.0)));
    assert_eq!(m.lobby_rows(), super::Rows::default());
    m.sel = m.items().len() - 1;
    assert!(!super::follow(&mut m));
}

/// On the select beside it (this machine's players picking), the rows area keeps this machine's player's card on
/// view down to its tiles, whole.
#[test]
fn the_select_keeps_its_own_card() {
    for (what, mut m) in scrolling() {
        // (as `HST_MENU=chars-relay`: the host's player picking on the keyboard)
        m.screen = Screen::Chars;
        (m.net.me, m.seats[0]) = ("host".into(), Some(super::super::super::super::Dev::Keys));
        m.align();
        m.lobby_top = 1e6;
        super::follow(&mut m);
        let c = m.columns();
        assert!(c.whole, "{what}: the cards lose their tiles");
        let p = (0..c.n).find(|&p| !m.compact(p)).unwrap();
        let parts = c.parts(p);
        let [top, bottom] = m.lobby_area();
        assert!(parts.card[1] >= top - 0.01 && parts.grid[1] + parts.grid[3] <= bottom + 0.01, "{what}: {:?} / {:?} out of {top}..{bottom}", parts.card, parts.grid);
    }
}
