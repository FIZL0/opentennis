//! B1080: a Tournament lobby with nobody on its seats yet (the photo: 1P "Press ✕ to join", 2P "Waiting for a
//! player") at a big Menu Size: the empty seats' boxes shrink so the court, umpire and Sets / Games rows fit, instead
//! of standing as tall as a card with its row of tiles and pushing the setup off the bottom.

use super::super::super::super::{Dev, Grid, Menu, Screen, fit_scale};
use super::super::scale::scale;
use bevy::prelude::default;

/// The cup's lobby with no players on a window `a` wide at Menu Size `k`; `held`: this machine's seat held open for
/// it ("Press ✕ to join"); `touch`: the touch pad's stick and face buttons either side (the photo's phone), placed as
/// the photo has them.
fn empty_cup(a: f32, k: f32, held: bool, touch: bool) -> Menu {
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::super::sample(&mut m);
    let r = m.net.room.as_mut().unwrap();
    (r.doubles, r.tour) = (false, true);
    r.seats = vec![None, None];
    r.ready.clear();
    r.picking.clear();
    r.live.clear();
    m.doubles = false;
    m.seats = [held.then_some(Dev::Open), None, None, None];
    m.grid = Grid::fit_at(a, scale(&m, a, fit_scale(Screen::Lobby, a, k)));
    if touch {
        let [l, t, r, b] = m.grid.view;
        let x = |f: f32| l + f * (r - l);
        (m.grid.reach.stick, m.grid.reach.face) = (Some([x(0.08), t, x(0.23), b]), Some([x(0.73), t, x(0.92), b]));
    }
    m
}

#[test]
fn b1080_empty_seats_shrink_so_the_setup_fits() {
    for a in [19.5 / 9.0, 16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0] {
        for k in [1.0, 1.2, 1.5, 2.0] {
            for (held, touch) in [(true, true), (false, true), (true, false), (false, false)] {
                let m = empty_cup(a, k, held, touch);
                assert_eq!(m.lobby_rows().extra, 0.0, "{a} {k} held {held} touch {touch}: the empty lobby scrolls");
                let [_, bottom] = m.lobby_area();
                let g = m.lobby_rects_geo();
                let low = g.iter().map(|r| r[1] + r[3]).fold(f32::MIN, f32::max);
                assert!(low <= bottom + 0.01, "{a} {k} held {held} touch {touch}: the setup runs to {low}, under the area's foot {bottom}");
            }
        }
    }
}

/// B1100: [`empty_cup`] with `n` seats: 2, or 4 for a doubles cup.
fn empty_seats(a: f32, k: f32, n: usize, held: bool) -> Menu {
    let mut m = empty_cup(a, k, held, false);
    let doubles = n == 4;
    let r = m.net.room.as_mut().unwrap();
    (r.doubles, r.seats) = (doubles, vec![None; n]);
    m.doubles = doubles;
    m
}

/// B1100: every seat of an empty cup's lobby (2 seats, or 4 for doubles) and what the B1080 sweep left out: the relay's
/// notice band over the cards and the touch pad on a phone or tablet on its side, a big Safe Area round it (the
/// device's insets and a margin of 20 % a side), the Menu Size as chosen up to 200 %. Where the shrunk empty boxes
/// still keep their number and words whole the area doesn't scroll; where they don't, it scrolls far enough that they
/// do, and the setup's lowest row comes up whole over the legend.
#[test]
fn b1100_an_empty_lobby_skips_the_scroll_only_where_its_setup_fits() {
    use super::super::super::super::safe_reach::touch_grid;
    use super::{EMPTY_MIN, PY, Rows};
    use bevy::math::Vec2;
    let phones = [
        (852.0, 393.0, [59.0, 0.0, 59.0, 21.0]),
        (852.0, 393.0, [0.0, 59.0, 0.0, 34.0]),
        (852.0, 393.0, [229.0, 79.0, 229.0, 100.0]),
        (1280.0, 720.0, [48.0, 0.0, 48.0, 20.0]),
        (1280.0, 720.0, [256.0, 144.0, 256.0, 144.0]),
    ];
    let (mut fails, mut scrolled, mut kept) = (Vec::new(), 0, 0);
    for (w, h, safe) in phones {
        for k in [1.0, 1.25, 1.5, 2.0] {
            for n in [2, 4] {
                for held in [true, false] {
                    let mut m = empty_seats(16.0 / 9.0, 1.0, n, held);
                    // (the relay's notice band: the code still going up)
                    (m.net.joinable, m.net.hosting) = (false, true);
                    m.grid = touch_grid(Vec2::new(w, h), safe, k);
                    let at = format!("{w}x{h} {safe:?} {k} seats {n} held {held}");
                    let rows = m.lobby_rows();
                    let least = |m: &Menu, r: Rows| (0..n).map(|p| m.columns_at(r).parts(p).card[3]).fold(f32::MAX, f32::min);
                    if rows.extra <= 0.0 {
                        kept += 1;
                        if least(&m, rows) < EMPTY_MIN * PY - 0.01 {
                            fails.push(format!("{at}: no scroll, the empty boxes shrink to {}", least(&m, rows)));
                        }
                        continue;
                    }
                    scrolled += 1;
                    // scrolled to the bottom
                    let r = Rows { off: rows.extra, ..rows };
                    if least(&m, r) < EMPTY_MIN * PY - 0.01 {
                        fails.push(format!("{at}: scrolled, the empty boxes still {}", least(&m, r)));
                    }
                    m.lobby_top = rows.extra;
                    let [_, bottom] = m.lobby_area();
                    let low = m.lobby_rects_geo().iter().map(|g| g[1] + g[3]).fold(f32::MIN, f32::max);
                    if low > bottom + 0.01 {
                        fails.push(format!("{at}: scrolled down, the setup runs to {low}, under the foot {bottom}"));
                    }
                }
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    assert!(scrolled > 0 && kept > 0, "{scrolled} scroll, {kept} don't: the sweep misses a side");
}

