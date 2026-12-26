//! Menu tests: layout.
use super::*;

/// B368: the select's player columns at any aspect, 1 to 4 of them: side by side in the view, apart, over the
/// legend strip; each part of a column inside its card, in order down it; tiles square on screen, filling the grid's
/// width, at least a row on view; at 16:9 18 / 8 / 5 / 5 a row (M128: at least 5).
#[test]
fn select_fits_the_window() {
    use super::super::super::super::widescreen::{share, vplace, vshare};
    let inside = |r: [f32; 4], c: [f32; 4]| r[0] >= c[0] - 1e-3 && r[1] >= c[1] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3;
    for a in [0.4, 9.0 / 16.0, 1.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let (ex, ey) = ((640.0 / share(a) - 640.0) / 2.0, (448.0 / vshare(a) - 448.0) / 2.0);
        let legend = vplace(436.0, 12.0, a, Anchor::Span).0;
        let g = Grid::fit(a);
        for n in 1..=4 {
            let c = roster::columns(g.view, n);
            assert!(c.rows >= 1 && c.cols >= 1, "{a} {n} {c:?}");
            assert!(((c.tile[0] / roster::PX) - (c.tile[1] / roster::PY)).abs() < 1e-3, "{a} {n}: square tiles");
            for p in 0..n {
                let at = c.parts(p);
                let card = at.card;
                assert!(card[0] >= -ex && card[0] + card[2] <= 640.0 + ex + 1e-3 && card[1] >= -ey, "{a} {n} {card:?}");
                let (t, h) = vplace(card[1], card[3], a, Anchor::Centre);
                assert!(t + h <= legend + 1e-3, "{a} {n} {card:?}");
                let rows = [at.head, at.top, at.grid, at.foot];
                // M128: the thumbnail, then the words, pills, style and grades beside it, in the top
                for r in [at.preview, at.info, at.pills, at.stats] {
                    assert!(inside(r, at.top) && r[2] > 0.0, "{a} {n} {p}: {r:?} in {:?}", at.top);
                }
                assert!(at.preview[0] + at.preview[2] < at.info[0] && inside(at.pills, at.info), "{a} {n} {p}");
                for (i, r) in rows.iter().enumerate() {
                    assert!(inside(*r, card) && r[3] > 0.0, "{a} {n} {p} part {i} {r:?} in {card:?}");
                    if i > 0 {
                        assert!(rows[i - 1][1] + rows[i - 1][3] <= r[1] + 1e-3, "{a} {n} {p} part {i} overlaps");
                    }
                }
                assert!(inside(at.bar, card) && at.grid[0] + at.grid[2] < at.bar[0], "{a} {n} {p}");
                // B382: every heading and tile on view inside the grid, a full row across its width
                let secs = vec![tabs::Section { id: 2, name: "A".into(), cells: vec![None; 3] }, tabs::Section { id: 3, name: "B".into(), cells: vec![None; 60] }];
                let lines = tabs::lines(&secs, c.cols);
                let v = roster::View { end: c.fit(&lines, 0), secs, lines, top: 0 };
                let (heads, tiles) = c.laid(p, &v);
                assert!(!tiles.is_empty() && !heads.is_empty(), "{a} {n} {p}");
                for r in heads.iter().map(|h| h.1).chain(tiles.iter().map(|t| t.2)) {
                    assert!(inside(r, at.grid), "{a} {n} {p}: {r:?} in {:?}", at.grid);
                }
                let right = tiles.iter().filter(|t| t.0 >= 3).nth(c.cols - 1).map(|t| t.2);
                if let Some(right) = right {
                    assert!((right[0] + right[2] - (at.grid[0] + at.grid[2])).abs() < 1e-2, "{a} {n}: the tiles fill the width");
                }
                if p > 0 {
                    let prev = c.parts(p - 1).card;
                    // side by side, or (two to a row, roster::STACK) the next row down
                    assert!(prev[0] + prev[2] < card[0] || prev[1] + prev[3] < card[1], "{a} {n} {p}: apart");
                }
            }
        }
        if (a - 16.0 / 9.0).abs() < 1e-3 {
            assert_eq!((1..=4).map(|n| roster::columns(g.view, n).cols).collect::<Vec<_>>(), [18, 8, 5, 5]);
        }
    }
}

/// B306: the roster scrolls only as far as keeps the shown player's tile in view; B368: each column on its own, the
/// wheel / a drag moving one column's view and no cursor.
#[test]
fn roster_scrolls_to_the_cursor() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, mods: (0..100).map(fake_mod).map(|m| crate::mods::Mod { costumes: vec!["a".into()], ..m }).collect(), seats: [Some(Dev::Keys), Some(pad), None, None], grid: Grid::fit(4.0 / 3.0), ..default() };
    // B382: both on the first mod, its section's heading the top line on view
    for p in 0..2 {
        m.put(p, Some(Who::Mod(0)));
        m.follow(p);
    }
    let c = m.columns();
    let v = m.view(0);
    let r = v.lines.iter().position(|&l| l == tabs::Line::Head(1)).unwrap();
    let t = v.top;
    assert!(t <= r && r + 1 < v.end && m.scroll[1] == t, "{v:?}");
    assert!(v.end < v.lines.len());
    let down = |m: &mut Menu| {
        m.step(Dev::Keys, press(|p| &mut p.down));
    };
    for _ in r + 2..v.end {
        down(&mut m);
    }
    assert_eq!(m.scroll, [t, t, 0, 0], "still on the first view");
    down(&mut m);
    // one line, or two where the first is a heading, lower than the row of tiles coming on view
    let t1 = m.scroll[0];
    let most = if matches!(v.lines[t], tabs::Line::Tiles(..)) { t + 1 } else { t + 2 };
    assert!((t + 1..=most).contains(&t1) && m.scroll[1] == t, "1P's column only: {:?}", m.scroll);
    let start = c.laid(0, &m.view(0)).1[0].0;
    let acts = hits_chars(&m);
    assert!(acts.contains(&pointer::Act::Cell(0, start)) && !acts.contains(&pointer::Act::Cell(0, start - 1)));
    assert!(acts.contains(&pointer::Act::Section(1, 1)), "2P's heading still on view");
    m.step(Dev::Keys, press(|p| &mut p.up));
    assert_eq!(m.scroll[0], t1, "moving back up inside the view doesn't scroll");
    // 2P's column scrolled by the wheel: its own view moves, its pick and 1P's don't
    let (was, mine) = (m.cell(1), m.scroll[0]);
    assert_eq!(m.point(pad, pointer::Act::Scroll(1, 3), false), [Sound(0)]);
    assert_eq!((m.scroll[1], m.cell(1), m.scroll[0]), (t + 3, was, mine));
    assert_eq!(m.point(Dev::Keys, pointer::Act::Scroll(1, 1), false), [], "1P's device doesn't scroll 2P's column");
    assert!(m.scroll_by(1, -100) && m.scroll[1] == 0 && !m.scroll_by(1, -1), "not past the top");
    let last = c.last_top(&v.lines);
    m.scroll_by(1, 1000);
    assert_eq!(m.scroll[1], last, "not past the bottom");
    assert_eq!(m.view(1).end, v.lines.len());
    // a tap on a tile there picks it
    let (k, cell, _) = c.laid(1, &m.view(1)).1[1];
    m.point(pad, pointer::Act::Cell(1, k), false);
    assert_eq!(m.cell(1), cell);
}

/// The local select's columns end above its strip at any aspect, the same while the match starts (`Playing`, the
/// confirm screen under the zoom-out) as on the select and confirm screens: no roster rows run under the strip.
#[test]
fn local_rosters_stop_above_the_strip() {
    for a in [0.4, 9.0 / 16.0, 1.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], grid: Grid::fit(a), ..default() };
        let strip = m.lobby_foot().strip[1];
        let confirm: Vec<_> = (0..m.players()).map(|p| m.columns().parts(p).card).collect();
        for screen in [Screen::Chars, Screen::Playing] {
            m.screen = screen;
            let c = m.columns();
            for (p, card) in confirm.iter().enumerate() {
                let at = c.parts(p);
                assert_eq!(at.card, *card, "{a} {screen:?} {p}");
                assert!(at.card[1] + at.card[3] <= strip + 1e-3 && at.grid[1] + at.grid[3] <= strip + 1e-3, "{a} {screen:?} {p}");
            }
        }
    }
}

/// B295: the lobby and confirm screens at any aspect: the seats column and side card in the view, apart, over the
/// legend strip; every button on the side card, none overlapping (B370: the lobby's items in the view, apart).
#[test]
fn lobby_and_confirm_fit_the_window() {
    use super::super::super::super::widescreen::{share, vplace, vshare};
    let inside = |r: [f32; 4], c: [f32; 4]| r[0] >= c[0] - 1e-3 && r[1] >= c[1] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3;
    let overlap = |a: [f32; 4], b: [f32; 4]| a[0] < b[0] + b[2] - 1e-3 && b[0] < a[0] + a[2] - 1e-3 && a[1] < b[1] + b[3] - 1e-3 && b[1] < a[1] + a[3] - 1e-3;
    for a in [0.4, 9.0 / 16.0, 0.99, 1.0, 4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 4.0] {
        let g = Grid::fit(a);
        let (ex, ey) = ((640.0 / share(a) - 640.0) / 2.0, (448.0 / vshare(a) - 448.0) / 2.0);
        let legend = vplace(436.0, 12.0, a, Anchor::Span).0;
        let mut m = Menu { screen: Screen::Confirm, grid: g, ..default() };
        // B397: the confirm screen's rows in the view, over the legend strip, apart
        let rows = confirm::rects(&m);
        for &r in &rows {
            assert!(r[0] >= -ex && r[0] + r[2] <= 640.0 + ex + 1e-3 && r[1] >= -ey && r[2] > 0.0, "{a} {r:?}");
            let (t, h) = vplace(r[1], r[3], a, Anchor::Centre);
            assert!(t + h <= legend + 1e-3, "{a} {r:?}");
        }
        assert!((0..5).all(|i| (0..i).all(|j| !overlap(rows[i], rows[j]))), "{a} {rows:?}");
        // the lobby, hosting with a computer player on 4P, and as a guest
        m.screen = Screen::Lobby;
        online::sample(&mut m);
        m.net.room.as_mut().unwrap().seats[3] = Some(crate::net::Seat { peer: crate::net::CPU.into(), pick: crate::net::Pick::disc(9, 4) });
        for hosting in [true, false] {
            m.net.hosting = hosting;
            let rects = m.lobby_rects();
            // M121: the lobby spans the view like the select it holds
            let [l, t, r, b] = g.view;
            assert!(rects.iter().all(|&x| inside(x, [l, t, r - l, b - t])), "{a} {hosting} {rects:?}");
            for i in 0..rects.len() {
                for j in 0..i {
                    // B396: a seat's ✕ sits on its own card
                    // B449: a seat's X sits on its own plate
                    assert!(!overlap(rects[i], rects[j]) || inside(rects[i], rects[j]) || inside(rects[j], rects[i]), "{a} {hosting} {i} {j} {rects:?}");
                }
            }
        }
    }
}

/// B296: the busiest select (four humans, a hundred mods, every aspect) draws within the menu's quad pool.
#[test]
fn select_fits_the_pool() {
    let t = pointer::tests::text_with_mods(100);
    for a in [4.0, 21.0 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 16.0, 0.4] {
        let mut m = Menu { screen: Screen::Chars, doubles: true, mods: (0..100).map(|i| crate::mods::Mod { name: "Longer Name".into(), source: format!("Game {}", i % 7), ..fake_mod(i % 14) }).collect(), seats: [Some(Dev::Keys); 4], grid: Grid::fit(a), ..default() };
        m.players[3].ready = true;
        let n = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0).out.len();
        assert!(n < POOL * 9 / 10, "{a}: {n} quads");
        // B577: and with every seat's name picker open on its letter grid
        m.names.open = std::array::from_fn(|_| Some(names::Picker::Typing("ABCDEF".into(), 0)));
        let n = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0).out.len();
        assert!(n < POOL * 9 / 10, "{a} naming: {n} quads");
    }
}
