//! B969: Settings › Display › Menu Size's Auto on a desktop window follows the window live: a smooth function of the
//! view's logical height (100% up to `FULL_UP_TO`, easing down to 80% by `SMALL_FROM`, so no step as a window is
//! dragged across a size), re-applied the moment the window is resized (`refit_on_resize`).

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};

use super::Menu;

/// Logical px tall a desktop view keeps the menus at 100% up to.
const FULL_UP_TO: f32 = 1080.0;
/// Logical px tall from which a desktop view has them at 80% (the old step's size above 1440, which sits midway).
const SMALL_FROM: f32 = 1800.0;
/// The smallest Auto size on a desktop.
const SMALL: f32 = 0.8;

/// Auto's Menu Size on a desktop view `screen_h` logical px tall: 100% to `FULL_UP_TO`, 80% from `SMALL_FROM`, eased
/// (smoothstep) between, so it changes continuously, and its rate too, as the window is resized.
pub(super) fn desktop(screen_h: f32) -> f32 {
    let t = ((screen_h - FULL_UP_TO) / (SMALL_FROM - FULL_UP_TO)).clamp(0.0, 1.0);
    1.0 - (1.0 - SMALL) * t * t * (3.0 - 2.0 * t)
}

/// Re-applies the Menu Size (`Settings::apply_menu_scale_on`, `widescreen::MENU_SCALE`) the frame the primary window
/// is resized, before the menus lay out (`fit_grid`) and draw.
pub(super) fn refit_on_resize(
    mut resized: MessageReader<WindowResized>,
    window: Query<(Entity, &Window), With<PrimaryWindow>>,
    menu: Res<Menu>,
) {
    let Ok((id, w)) = window.single() else {
        resized.clear();
        return;
    };
    if resized.read().any(|r| r.window == id) {
        menu.settings.apply_menu_scale_on(w, menu.screen);
    }
}

#[cfg(test)]
#[path = "auto_size_tests.rs"]
mod tests;
