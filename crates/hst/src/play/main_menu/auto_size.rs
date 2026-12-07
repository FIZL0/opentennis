//! B969: Settings › Display › Menu Size's Auto on a desktop window follows the window live: a smooth function of the
//! view's logical height (100% up to `FULL_UP_TO`, easing down to 80% by `SMALL_FROM`, so no step as a window is
//! dragged across a size). `fit_grid` puts it in force every frame, so a resize takes effect the frame it lands.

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

#[cfg(test)]
#[path = "auto_size_tests.rs"]
mod tests;
