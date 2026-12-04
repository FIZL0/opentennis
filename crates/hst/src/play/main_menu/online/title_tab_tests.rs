use super::super::pointer::tests::text_with_mods;
use super::super::{Anchor, Bindings, Grid, Quad, Tex, drawn, title_bar};
use super::*;

/// The shared top bar's band (`Draw::title_bar`) and title tab (what hangs from above the window's top) among `quads`.
fn top_bar(quads: &[Quad]) -> (bool, bool) {
    let band = quads.iter().any(|q| q.anchor == Anchor::Span && q.tex == Tex::Solid && q.dst == [0.0, 0.0, 640.0, title_bar::BAND_FILL]);
    let tab = quads.iter().any(|q| q.anchor == Anchor::Span && q.tex == Tex::Solid && q.dst[1] < 0.0 && q.dst[3] < 448.0 && q.angle == 0.0);
    (band, tab)
}

/// B911: every online page wears the shared top bar (the band and the title tab the other menu pages use), so the
/// Clubhouse's zoom morphs its tile into that tab and back: the lobby, its select, Find a lobby and Join by code, at
/// any aspect.
#[test]
fn online_pages_have_the_shared_top_bar() {
    let t = text_with_mods(0);
    for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0] {
        for (name, screen) in [("lobby", Screen::Lobby), ("select", Screen::Chars), ("find", Screen::Lobbies), ("code", Screen::Code)] {
            let mut m = Menu { screen, grid: Grid::fit(aspect), ..Default::default() };
            if matches!(screen, Screen::Lobby | Screen::Chars) {
                sample(&mut m);
                m.seats[0] = Some(super::super::Dev::Keys);
            }
            let d = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0);
            assert_eq!(top_bar(&d.out), (true, true), "{aspect} {name}: (band, tab)");
            // the zoom finds it, so it has a tab to morph the tile into (and back out of)
            assert!(super::super::slide::tab_of(&d.out).is_some(), "{aspect} {name}: no tab for the zoom");
        }
    }
}

/// B911: the lobby's title tab, whatever it reads online (its own title, the tile's name a Clubhouse tile opened it
/// with), ends before the top bar's first button, host or guest, at any aspect; the relay's notice band sits under
/// the top bar and the columns under that.
#[test]
fn the_lobby_tab_clears_its_buttons() {
    let t = text_with_mods(0);
    for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0] {
        for host in [true, false] {
            for label in [None, Some("Find a lobby"), Some("Join by code"), Some("Tournament"), Some("Match")] {
                let mut m = Menu { screen: Screen::Lobby, grid: Grid::fit(aspect), ..Default::default() };
                sample(&mut m);
                m.net.hosting = host;
                m.net.joinable = false;
                let d = title_bar::labelled(label, || drawn(&m, &t, &Bindings::default(), &[], 0, 0.0));
                let [l, top, r, _] = m.grid.view;
                let words = label.unwrap_or(LOBBY_TITLE);
                let [code, ..] = m.lobby_bar();
                let tab = title_bar::Trap::tab(d.width(words, title_bar::SIZE));
                let right = l + tab.sides(code[1] - top).1;
                assert!(right < m.lobby_title_right(), "{aspect} host {host} {words}: tab to {right}, buttons from {}", m.lobby_title_right());
                assert!(code[1] - top >= title_bar::BAND_FILL + title_bar::EDGE, "{aspect}: buttons {code:?} into the band");
                let band = band_h(&m, r - l - 2.0 * super::super::roster::MARGIN * super::super::roster::PX);
                assert_eq!(band > 0.0, host, "{aspect}: the relay's band shows while the host's lobby isn't joinable");
                let cols = m.columns();
                let card = cols.parts(0).card;
                assert!(card[1] >= code[1] + code[3] + band - 0.01, "{aspect}: columns {card:?} over the relay's band");
            }
        }
    }
}
