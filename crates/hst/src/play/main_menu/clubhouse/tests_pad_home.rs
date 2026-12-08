//! B980: the Clubhouse on a phone lays out round the touch pad only while it's up; a controller in hand gets desktop's.

use super::*;

/// The phones the tests lay out: on its side (an iPhone's notch and home bar) and held up, at Auto's phone size (~113 %)
/// and at 100 %.
const PHONES: [([f32; 2], [f32; 4]); 3] = [([844.0, 390.0], [47.0, 0.0, 47.0, 21.0]), ([800.0, 360.0], [0.0; 4]), ([390.0, 844.0], [0.0, 47.0, 0.0, 34.0])];

/// With a controller driving the menu (the touch pad hidden: its gamepad gone) the tiles sit where desktop puts them
/// on that view, tall enough for two lines of tagline; while playing by touch they go under the pad's shoulder row,
/// as before. Either way every part stays in the view and clear of the others, at every phone shape and size.
#[test]
fn a_controller_gets_the_desktop_home_on_a_phone() {
    for ([w, h], safe) in PHONES {
        for k in [1.0, 1.13, 1.3] {
            let mut m = Menu { screen: Screen::Main, ..Default::default() };
            m.grid = super::super::safe_reach::touch_grid(bevy::math::Vec2::new(w, h), safe, k);
            let rows = m.main_rows();
            assert!(!touch_laid(&m), "no on-screen pad connected: a controller's");
            let pad = lay(home_view(&m), &rows);
            let desk = lay(m.grid.view, &rows);
            assert_eq!(pad.tiles, desk.tiles, "{w}x{h} {k}: desktop's tiles");
            let touch = lay(room(&m, true), &rows);
            if w > h {
                // on its side the shoulder row runs along the top: by touch the tiles go under it, lower and flatter
                assert!(touch.tiles[0][1] > pad.tiles[0][1], "{w}x{h} {k}: touch under the row");
                assert!(pad.tiles[0][3] > touch.tiles[0][3] || pad.tiles[0][3] == 60.0, "{w}x{h} {k}: taller, more tagline");
                if k < 1.2 {
                    assert_eq!(pad.tiles[0][3], 60.0, "{w}x{h} {k}: full height, two lines of tagline");
                }
            }
            for l in [&pad, &touch] {
                let [vl, vt, vr, vb] = l.view;
                let mut parts: Vec<[f32; 4]> = l.pills.iter().map(|p| p.1).collect();
                parts.push(l.toggle);
                parts.extend(l.tiles.iter().copied());
                for (i, a) in parts.iter().enumerate() {
                    assert!(a[0] >= vl - 0.01 && a[1] >= vt && a[0] + a[2] <= vr + 0.01 && a[1] + a[3] <= vb, "{w}x{h} {k}: {a:?} out of {:?}", l.view);
                    for b in &parts[i + 1..] {
                        assert!(!(a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]), "{w}x{h} {k}: {a:?} hits {b:?}");
                    }
                }
            }
        }
    }
}
