//! B1080: the Tournament's champion page at a big Menu Size: the champion's road never runs under the buttons.

use super::super::Grid;
use super::*;

#[test]
fn b1080_champion_road_clears_the_buttons() {
    for aspect in [19.5 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 19.5] {
        for k in [1.0, 1.2, 1.5] {
            let m = Menu { grid: Grid::fit_at(aspect, k), ..Menu::default() };
            let [_, _, _, h] = page_area(&m);
            // a 16-player cup's champion plays four rounds at most
            for n in 1..=4 {
                let (bh, top, cols, _) = champion_fit(h, n);
                assert!(bh <= h + 0.5, "{aspect} {k} road {n}: the box ({bh}) runs off the page ({h})");
                let road_end = top + ROAD_STEP * n.div_ceil(cols) as f32 + 12.0;
                assert!(road_end <= bh - 46.0, "{aspect} {k} road {n}: the road ends at {road_end}, under the buttons at {}", bh - 46.0);
            }
        }
    }
}
