//! B1032: the Gauntlet's stage and photo fill the whole window out to its edges (a phone's notch and rounded corners,
//! the Safe Area margin, a wide window), copied there past the view; the pages stay inside the view.

use super::super::Anchor;
use super::super::safe_reach::{past_view, touch_grid};
use super::super::{Grid, Text};
use super::*;

#[test]
fn gauntlet_backdrop_fills_the_window() {
    let text = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    // a notched phone on its side, the same with its notch the other way, a 21:9 window with a Safe Area margin
    let windows: [(Vec2, [f32; 4]); 3] = [(Vec2::new(874.0, 402.0), [62.0, 0.0, 62.0, 21.0]), (Vec2::new(852.0, 393.0), [59.0, 0.0, 0.0, 21.0]), (Vec2::new(2520.0, 1080.0), [60.0, 30.0, 60.0, 30.0])];
    for (size, safe) in windows {
        for page in ["gauntlet-setup", "gauntlet-ladder", "gauntlet-ladder-doubles"] {
            let mut m = Menu { grid: touch_grid(size, safe, 1.0), ..Menu::default() };
            step::sample(&mut m, page);
            let [wl, wt, wr, wb] = m.grid.reach.window.expect("a window");
            let at = format!("{size} {safe:?} {page}");
            let [l, t, r, b] = m.grid.view;
            assert!(wl < l - 1.0 || wt < t - 1.0 || wr > r + 1.0 || wb > b + 17.0, "{at}: the window reaches past the view {:?}", [wl, wt, wr, wb]);
            let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
            layout(&mut d, &m, 0.0);
            let photo = d.out.iter().find(|q| matches!(q.tex, Tex::Backdrop(_))).unwrap_or_else(|| panic!("{at}: no photo"));
            let [x, y, w, h] = photo.dst;
            let on = |a: f32, b: f32| (a - b).abs() < 0.01;
            assert!(on(x, wl) && on(y, wt) && on(x + w, wr) && on(y + h, wb), "{at}: photo {:?} short of the window {:?}", photo.dst, [wl, wt, wr, wb]);
            assert!(past_view(photo.dst, m.grid.view, m.grid.reach.window), "{at}: the photo isn't copied out past the view");
            // without a window (the tests' grids) it covers the view as before
            let mut plain = Menu { grid: Grid::fit(size.x / size.y), ..Menu::default() };
            step::sample(&mut plain, page);
            let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
            layout(&mut d, &plain, 0.0);
            let [l, t, r, b] = plain.grid.view;
            let photo = d.out.iter().find(|q| matches!(q.tex, Tex::Backdrop(_))).expect("a photo");
            assert_eq!(photo.dst, [l, t, r - l, b - t], "{at}: no window, the view");
        }
    }
}
