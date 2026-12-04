//! B816c: the tiles' order on home: Match top left, Continue the last tile (bottom right), the rest as before; the
//! cursor starts on Match (back from Continue's page lands on it: `tests_back`), and each tile's pointer box is its own.

use super::*;

fn text() -> Text {
    Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() }
}

fn saves(rematch: bool) -> Menu {
    let mut m = Menu { p1: Some(Dev::Keys), ..super::super::continue_screen::tests::with_saves(2) };
    m.rematch = rematch;
    m
}

fn tile_rows(m: &Menu) -> Vec<Row> {
    // F77: Find a lobby and Join by code are a line of their own under the rest (`switch::tests`)
    shown(&m.main_rows()).into_iter().map(|(_, r)| r).filter(|r| !matches!(r, Row::Update | Row::ModUpdates | Row::FindLobby | Row::JoinCode)).collect()
}

#[test]
fn match_first_continue_last() {
    use Row::*;
    assert_eq!(tile_rows(&saves(false)), [Local, Tournament, Challenge, Gauntlet, Daily, Continue]);
    // B821: a match played this session adds no Rematch tile (it's Continue's first card)
    assert_eq!(tile_rows(&saves(true)), [Local, Tournament, Challenge, Gauntlet, Daily, Continue]);
    assert_eq!(tile_rows(&Menu::default()), [Local, Tournament, Challenge, Gauntlet, Daily]);
    // arriving home (from the title screen): the first row, Match
    assert_eq!(saves(true).main_rows()[0], Local);
}

/// At 16:9 and 4:3: Match's tile is top left, Continue's the bottom one of the mode tiles (F77: over Find a lobby and
/// Join by code's line) reaching the right edge (bottom right with
/// six tiles), and a tap in the middle of each tile picks that tile's row.
#[test]
fn match_top_left_continue_bottom_right() {
    let text = text();
    for aspect in [16.0 / 9.0, 4.0 / 3.0] {
        for rematch in [false, true] {
            let mut m = saves(rematch);
            m.grid = super::super::Grid::fit_at(aspect, 1.0);
            let rows = m.main_rows();
            let lay = lay(m.grid.view, &rows);
            let rects = lay.rects(&rows);
            let at = |r: Row| rects[rows.iter().position(|&x| x == r).unwrap()];
            let (mt, ct) = (at(Row::Local), at(Row::Continue));
            let mode_tiles = &lay.tiles[..lay.tiles.len() - 2];
            for t in mode_tiles {
                assert!(mt[0] <= t[0] + 0.01 && mt[1] <= t[1] + 0.01, "{aspect}: Match {mt:?} not top left of {t:?}");
                assert!(ct[1] + 0.01 >= t[1] && ct[0] + ct[2] + 0.01 >= t[0] + t[2], "{aspect}: Continue {ct:?} not bottom right of {t:?}");
            }
            assert!(ct[0] > mt[0] + 1.0, "{aspect}: six tiles, Continue in the right column");
            let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
            tiles(&mut d, &m, &text, &rows, 0, &lay, 0.0);
            for r in [Row::Local, Row::Continue] {
                let [x, y, w, h] = at(r);
                let (cx, cy) = (x + w / 2.0, y + h / 2.0);
                let hit = d.hits.iter().rev().find(|h| {
                    let [hx, hy, hw, hh] = h.rect;
                    cx >= hx && cx <= hx + hw && cy >= hy && cy <= hy + hh
                });
                let want = rows.iter().position(|&x| x == r).unwrap();
                assert!(matches!(hit.map(|h| h.act), Some(pointer::Act::Row(i, _)) if i == want), "{aspect} {r:?}");
            }
        }
    }
}
