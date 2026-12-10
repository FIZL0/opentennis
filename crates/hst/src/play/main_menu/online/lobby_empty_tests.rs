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
