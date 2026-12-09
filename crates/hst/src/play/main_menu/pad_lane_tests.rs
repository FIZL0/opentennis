//! B952: the online lobby on a phone on its side with the touch pad on: nothing of it under the pad.

use super::super::{Menu, Screen, safe_reach::touch_grid};
use bevy::math::Vec2;
use bevy::prelude::default;

/// Whether `a` (left, top, width, height) and box `b` (left, top, right, bottom) overlap.
fn meets(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[2] - 0.01 && a[0] + a[2] > b[0] + 0.01 && a[1] < b[3] - 0.01 && a[1] + a[3] > b[1] + 0.01
}

/// On iPhones on their side (notch and home bar insets, and the portrait-looking ones a phone reported, B952's
/// screenshot), a 19.5:9 window and 16:9 ones, at Menu Size 100 % to 125 %, host and guest: the lobby's title band
/// starts under the shoulder row, and every card, the strip, its cells, Start and the top bar's buttons are on the
/// window, under the shoulder row and clear of the face buttons and the stick, the cards at their least height.
#[test]
fn the_lobby_keeps_clear_of_the_touch_pad() {
    let phones = [
        (852.0, 393.0, [59.0, 0.0, 59.0, 21.0]),
        (852.0, 393.0, [0.0, 59.0, 0.0, 34.0]),
        (874.0, 402.0, [62.0, 0.0, 62.0, 21.0]),
        (874.0, 402.0, [0.0; 4]),
        (1280.0, 720.0, [0.0; 4]),
        (1280.0, 720.0, [48.0, 0.0, 48.0, 20.0]),
    ];
    for (w, h, safe) in phones {
        let size = Vec2::new(w, h);
        for k in [1.0, 1.18, 1.25] {
            for hosting in [true, false] {
                let mut m = Menu { screen: Screen::Lobby, grid: touch_grid(size, safe, k), ..default() };
                super::super::online::sample(&mut m);
                m.net.hosting = hosting;
                let t = super::scale(&mut m, k, |t| touch_grid(size, safe, t));
                assert!(t <= k, "{size} {safe:?} {k}: Menu Size grew to {t}");
                m.grid = touch_grid(size, safe, t);
                let at = format!("{size} {safe:?} Menu Size {k} (laid out at {t}) hosting {hosting}");
                let reach = m.grid.reach;
                let (row, face, stick, [wl, wt, wr, wb]) = (reach.row.unwrap(), reach.face.unwrap(), reach.stick.unwrap(), reach.window.unwrap());
                assert!(super::width(&reach).unwrap() >= super::LANE_MIN - 0.01, "{at}: lane {:?}", super::width(&reach));
                assert!(m.columns().whole, "{at}: cards under their least height");
                assert!(m.grid.view[1] + m.pad_drop() >= row - 0.01, "{at}: title band into the shoulder row (to {row})");
                let g = m.lobby_geo();
                let mut rects: Vec<(String, [f32; 4])> = g.plates.iter().enumerate().map(|(p, r)| (format!("card {}", p + 1), *r)).collect();
                rects.push(("strip".into(), g.strip));
                rects.extend(g.cells.iter().map(|r| ("cell".into(), *r)));
                rects.extend([("Start".into(), g.start), ("code".into(), g.code), ("copy".into(), g.copy), ("public".into(), g.public), ("mode".into(), g.mode)]);
                rects.extend(m.lobby_rects().into_iter().map(|r| ("item".into(), r)));
                for (what, r) in rects.into_iter().filter(|(_, r)| r[2] > 0.0 && r[3] > 0.0) {
                    assert!(r[0] >= wl - 0.01 && r[1] >= wt - 0.01 && r[0] + r[2] <= wr + 0.01 && r[1] + r[3] <= wb + 0.01, "{at}: {what} {r:?} off the window");
                    assert!(r[1] >= row - 0.01, "{at}: {what} {r:?} under the shoulder row (to {row})");
                    assert!(!meets(r, face), "{at}: {what} {r:?} under the face buttons {face:?}");
                    assert!(!meets(r, stick), "{at}: {what} {r:?} under the stick {stick:?}");
                }
            }
        }
    }
}

/// Off a touch screen (no pad in the grid's reach) the lobby keeps its Menu Size.
#[test]
fn no_pad_no_change() {
    let mut m = Menu { screen: Screen::Lobby, grid: super::super::Grid::fit_at(19.5 / 9.0, 1.2), ..default() };
    super::super::online::sample(&mut m);
    assert_eq!(super::scale(&mut m, 1.2, |t| super::super::Grid::fit_at(19.5 / 9.0, t)), 1.2);
}
