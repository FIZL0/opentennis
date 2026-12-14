//! B1161: the touch card's Favorite button stays off the character's model (the thumbnail).

use super::super::super::pointer::{Act, tests::hits};
use super::super::super::safe_reach::touch_grid;
use super::super::super::{Dev, Screen, Settings};
use super::super::touch_band::MIN_TAP;
use super::*;
use bevy::math::Vec2;

/// A phone on its side, a 16:9 desktop window and a 4:3 one (logical px).
const SIZES: [Vec2; 3] = [Vec2::new(874.0, 402.0), Vec2::new(1280.0, 720.0), Vec2::new(1024.0, 768.0)];

fn overlap(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] - 1e-3 && b[0] < a[0] + a[2] - 1e-3 && a[1] < b[1] + b[3] - 1e-3 && b[1] < a[1] + a[3] - 1e-3
}

/// With a face tapped on the touch screen's card, singles and doubles: the Favorite button's tap is a finger's, on
/// the card, and nowhere over the thumbnail the model is drawn in; its tap still toggles the favorite.
#[test]
fn card_favorite_button_is_off_the_model() {
    for size in SIZES {
        for doubles in [false, true] {
            let k = Settings::default().menu_scale_on(size.y, true);
            let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], doubles, grid: touch_grid(size, [0.0; 4], k), ..default() };
            m.skip_taken();
            m.players[0].shown = true;
            let at = m.card_columns(0).parts(0);
            // (the biggest: a favourite tile's corner star in the grid takes the same tap)
            let fav = hits(&m).0.into_iter().filter(|h| matches!(h.act, Act::Press(k) if k.card && !k.ok)).max_by(|a, b| a.rect[2].total_cmp(&b.rect[2]));
            let fav = fav.unwrap_or_else(|| panic!("{size} doubles {doubles}: a Favorite button"));
            let r = fav.rect;
            assert!(!overlap(r, at.preview), "{size} doubles {doubles}: the Favorite button {r:?} over the model {:?} (card {:?} top {:?} grid {:?} foot {:?} confirm {})", at.preview, at.card, at.top, at.grid, at.foot, m.confirm_button(0, true));
            assert!(r[2] >= MIN_TAP - 1e-3 && r[3] >= MIN_TAP - 1e-3, "{size} doubles {doubles}: a finger's tap: {r:?}");
            let c = at.card;
            assert!(r[0] >= c[0] - 1e-3 && r[0] + r[2] <= c[0] + c[2] + 1e-3 && r[1] + r[3] <= c[1] + c[3] + 1e-3, "{size} doubles {doubles}: on the card {c:?}: {r:?}");
            let cell = m.grid_cell(0).expect("a character under the cursor");
            let was = m.favorite(cell);
            m.point(Dev::Keys, fav.act, true);
            assert_ne!(m.favorite(cell), was, "{size} doubles {doubles}: the tap toggles the favorite");
        }
    }
}
