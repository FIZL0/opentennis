//! B1161: the touch card's Favorite button stays off the character's model (the thumbnail).

use super::super::super::pointer::{Act, tests::hits};
use super::super::super::safe_reach::Reach;
use super::super::super::{Dev, Grid, Screen, Settings};
use super::super::touch_band::MIN_TAP;
use super::*;
use bevy::math::Vec2;

/// A phone on its side with its notch and home bar's insets (left, top, right, bottom), a 16:9 desktop window and a
/// 4:3 one (logical px).
const SIZES: [(Vec2, [f32; 4]); 3] = [(Vec2::new(874.0, 402.0), [62.0, 0.0, 62.0, 21.0]), (Vec2::new(1280.0, 720.0), [0.0; 4]), (Vec2::new(1024.0, 768.0), [0.0; 4])];

/// The menus' grid on a `size` window inside the insets `safe` as the character select lays it out: on a touch
/// screen the on-screen pad is put away in the menus (F135), so nothing keeps room for it. (A shoulder row of no height
/// at the window's top stands in for the touch screen the tests can't switch on: the card's touch buttons show, and
/// nothing moves.)
fn grid(size: Vec2, safe: [f32; 4], k: f32) -> Grid {
    let view = bevy::math::Rect::new(safe[0], safe[1], size.x - safe[2], size.y - safe[3]);
    let aspect = view.width() / view.height();
    let (share, vshare) = super::super::super::super::widescreen::menu_shares(aspect, k);
    Grid { reach: Reach::of(size, view, share, vshare, Some(bevy::math::Rect::new(0.0, 0.0, size.x, 0.0)), None), ..Grid::fit_at(aspect, k) }
}

fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] - 1e-3 && b[0] < a[0] + a[2] - 1e-3 && a[1] < b[1] + b[3] - 1e-3 && b[1] < a[1] + a[3] - 1e-3
}

/// With a face tapped on the touch screen's card, singles and doubles: the Favorite button's tap is a finger's, on
/// the card, and nowhere over the thumbnail the model is drawn in; its tap still toggles the favorite.
#[test]
fn card_favorite_button_is_off_the_model() {
    for (size, safe) in SIZES {
        for doubles in [false, true] {
            let k = Settings::default().menu_scale_on(size.y, true);
            let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], doubles, grid: grid(size, safe, k), ..default() };
            m.skip_taken();
            m.players[0].shown = true;
            let at = m.card_columns(0).parts(0);
            // (the biggest: a favourite tile's corner star in the grid takes the same tap)
            let fav = hits(&m).0.into_iter().filter(|h| matches!(h.act, Act::Press(k) if k.card && !k.ok)).max_by(|a, b| a.rect[2].total_cmp(&b.rect[2]));
            let fav = fav.unwrap_or_else(|| panic!("{size} doubles {doubles}: a Favorite button"));
            let r = fav.rect;
            assert!(!overlap(r, at.preview), "{size} doubles {doubles}: the Favorite button {r:?} over the model {:?} (card {:?} top {:?} grid {:?} foot {:?} confirm {})", at.preview, at.card, at.top, at.grid, at.foot, m.confirm_button(0, true));
            // F154c: four cards on a phone or tablet have no room for four taps `MIN_TAP` wide: they share the row
            let wide = if doubles && size.x < 1200.0 { 0.7 * MIN_TAP } else { MIN_TAP };
            assert!(r[2] >= wide - 1e-3 && r[3] >= MIN_TAP - 1e-3, "{size} doubles {doubles}: a finger's tap: {r:?}");
            let c = at.card;
            // F154c: in the block above the grid, not the footer
            assert!(r[1] + r[3] <= at.grid[1] + 1e-3, "{size} doubles {doubles}: over the grid {:?}: {r:?}", at.grid);
            assert!(r[0] >= c[0] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3, "{size} doubles {doubles}: on the card {c:?}: {r:?}");
            let cell = m.grid_cell(0).expect("a character under the cursor");
            let was = m.favorite(cell);
            m.point(Dev::Keys, fav.act, true);
            assert_ne!(m.favorite(cell), was, "{size} doubles {doubles}: the tap toggles the favorite");
        }
    }
}
