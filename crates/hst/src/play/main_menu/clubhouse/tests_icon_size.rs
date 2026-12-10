//! B1083: every Clubhouse tile's icon is the same size for its tile, whatever the tile's name.
use super::*;

/// Wherever the home lays its tiles (19.5:9, 16:9, 4:3 and phone windows, the smallest to the biggest Menu Size,
/// with and without the touch pad), tiles of one size wear icons of one size, a long name (Tournament, Find a lobby)
/// or a short one (Match, Mods), the same share of the tile's height on two-across tiles.
#[test]
fn every_tile_icon_scales_with_its_tile() {
    use super::super::Text;
    use crate::play::glyph_sheet;
    let text = Text { msg: Vec::new(), glyphs: glyph_sheet::glyphs().map.clone(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
    let d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
    let screens: [([f32; 2], [f32; 4]); 6] = [
        ([1950.0, 900.0], [0.0; 4]),
        ([1920.0, 1080.0], [0.0; 4]),
        ([1024.0, 768.0], [0.0; 4]),
        ([844.0, 390.0], [47.0, 0.0, 47.0, 21.0]),
        ([1280.0, 720.0], [0.0; 4]),
        ([390.0, 844.0], [0.0, 47.0, 0.0, 34.0]),
    ];
    for ([w, h], safe) in screens {
        for k in [0.5, 1.0, 1.5] {
            for touch in [false, true] {
                let mut m = Menu { screen: Screen::Main, ..Default::default() };
                m.grid = super::super::safe_reach::touch_grid(bevy::math::Vec2::new(w, h), safe, k);
                let rows = m.main_rows();
                let lay = lay(room(&m, touch), &rows);
                let tiles: Vec<_> = tiles::shown(&rows).iter().zip(&lay.tiles).map(|(&(_, row), &rect)| (row, rect, parts(&d, row, rect))).collect();
                let at = format!("{w}x{h}, Menu Size {k}, touch {touch}");
                for (row, rect, p) in &tiles {
                    let side = p.icon.map(|(_, [ix, iy, side])| {
                        let [x0, y0, w0, h0] = *rect;
                        assert!(ix >= x0 && iy >= y0 && ix + side <= x0 + w0 && iy + side <= y0 + h0, "{row:?}'s icon outside its tile at {at}");
                        side
                    });
                    // every tile of this size wears an icon as big (or, too small for one, none)
                    for (other, orect, op) in &tiles {
                        let oside = op.icon.map(|i| i.1[2]);
                        let same = match (side, oside) {
                            (Some(a), Some(b)) => (a - b).abs() < 0.01,
                            (a, b) => a.is_none() && b.is_none(),
                        };
                        assert!(orect[2..] != rect[2..] || same, "{other:?}'s icon {oside:?} beside {row:?}'s {side:?} at {at}");
                    }
                    // the same share of its tile's height on every tile wide enough (two across), at any size
                    if rect[2] >= 160.0 {
                        let want = rect[3] * tiles::ICON_SHARE;
                        assert!(side.is_some_and(|s| (s - want).abs() < 0.01), "{row:?}'s icon {side:?} on {rect:?} at {at}");
                    }
                }
            }
        }
    }
}
