//! Settings › Display › Menu Size's Auto on a desktop window: 100% at any window size (B976a: a 4K fullscreen got 80%
//! from B969's easing; the menus already scale with the window, so 100% is the right size everywhere).

/// Auto's Menu Size on a desktop view `_screen_h` logical px tall.
pub(super) fn desktop(_screen_h: f32) -> f32 {
    1.0
}

#[cfg(test)]
#[path = "auto_size_tests.rs"]
mod tests;
