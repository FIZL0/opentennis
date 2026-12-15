//! B1049: Challenge's and the Daily Challenge's orbit stage and photo fill the whole window out to its edges (a phone's
//! notch and rounded corners, the Safe Area margin, a wide window), copied there past the view; the pages stay inside
//! the view.

use super::super::safe_reach::{past_view, touch_grid};
use super::super::{Anchor, Draw, Grid, Tex, Text};
use bevy::prelude::{Vec2, default};
use super::*;

type Layout = fn(&mut Draw, &Menu, f32);

fn photo(m: &Menu, layout: Layout) -> [f32; 4] {
    let text = Text { msg: Vec::new(), glyphs: default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    layout(&mut d, m, 0.0);
    d.out.iter().find(|q| matches!(q.tex, Tex::Backdrop(_))).expect("a photo").dst
}

#[test]
fn challenge_backdrops_fill_the_window() {
    // a notched phone on its side, the same with its notch the other way, a 21:9 window with a Safe Area margin
    let windows: [(Vec2, [f32; 4]); 3] = [(Vec2::new(874.0, 402.0), [62.0, 0.0, 62.0, 21.0]), (Vec2::new(852.0, 393.0), [59.0, 0.0, 0.0, 21.0]), (Vec2::new(2520.0, 1080.0), [60.0, 30.0, 60.0, 30.0])];
    let screens: [(&str, Layout); 2] = [("challenge", super::super::challenge_screen::layout), ("daily", layout)];
    for (size, safe) in windows {
        for (name, draw) in screens {
            let m = Menu { grid: touch_grid(size, safe, 1.0), ..Menu::default() };
            let [wl, wt, wr, wb] = m.grid.reach.window.expect("a window");
            let at = format!("{size} {safe:?} {name}");
            let [x, y, w, h] = photo(&m, draw);
            let on = |a: f32, b: f32| (a - b).abs() < 0.01;
            assert!(on(x, wl) && on(y, wt) && on(x + w, wr) && on(y + h, wb), "{at}: photo {:?} short of the window {:?}", [x, y, w, h], [wl, wt, wr, wb]);
            assert!(past_view([x, y, w, h], m.grid.view, m.grid.reach.window), "{at}: the photo isn't copied out past the view");
            // without a window (the tests' grids) it covers the view as before
            let plain = Menu { grid: Grid::fit(size.x / size.y), ..Menu::default() };
            let [l, t, r, b] = plain.grid.view;
            assert_eq!(photo(&plain, draw), [l, t, r - l, b - t], "{at}: no window, the view");
        }
    }
}
