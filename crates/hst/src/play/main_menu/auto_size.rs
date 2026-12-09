//! B969: Settings › Display › Menu Size's Auto on a desktop window follows the window live: a smooth function of the
//! view's height (100% up to `FULL_UP_TO`, easing down to 80% by `SMALL_FROM`, so no step as a window is dragged
//! across a size). `fit_grid` puts it in force every frame, so a resize takes effect the frame it lands.
//! B978: on a desktop the height is in the screen's physical px, so a 4K screen gets 80% whatever the OS's display
//! scaling (at 1.6x it is only 1350 logical px tall); a touch screen keeps measuring in logical px (B608).

/// Physical px tall a desktop view keeps the menus at 100% up to.
const FULL_UP_TO: f32 = 1080.0;
/// Physical px tall from which a desktop view has them at 80% (the old step's size above 1440, which sits midway).
const SMALL_FROM: f32 = 1800.0;
/// The smallest Auto size on a desktop.
const SMALL: f32 = 0.8;

/// Auto's Menu Size on a desktop view `screen_h` physical px tall: 100% to `FULL_UP_TO`, 80% from `SMALL_FROM`, eased
/// (smoothstep) between, so it changes continuously, and its rate too, as the window is resized.
pub(super) fn desktop(screen_h: f32) -> f32 {
    let t = ((screen_h - FULL_UP_TO) / (SMALL_FROM - FULL_UP_TO)).clamp(0.0, 1.0);
    1.0 - (1.0 - SMALL) * t * t * (3.0 - 2.0 * t)
}

/// The height Auto is sized from, for a view `logical_h` logical px tall on a screen with OS scale `dpi`: physical
/// px on a desktop (B978), logical px on a touch screen (B608).
pub(super) fn measured_h(logical_h: f32, dpi: f32, touch: bool) -> f32 {
    if touch { logical_h } else { logical_h * dpi }
}

#[cfg(test)]
#[path = "auto_size_tests.rs"]
mod tests;
