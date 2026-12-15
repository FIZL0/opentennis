//! B1088: on a phone the match's player names are drawn bigger: the tags over the players and, on the score boards'
//! portraits, the small seat tag and the name under it. How much bigger follows the screen's physical size: a phone's
//! logical px are about 1/160 in (Android) or 1/163 in (iOS), so a view [`PHONE_H`] logical px tall or less gets the
//! names bigger by that share, up to [`MAX`]; a tablet, and any screen not played by touch, keeps them as they are.

use bevy::prelude::*;

/// The view height (logical px, ~4 in of glass) from which down names grow: a phone held sideways (~390–430 px) gets
/// ~1.5–1.65×.
pub const PHONE_H: f32 = 640.0;
/// The most they grow (a small phone, ~360 px).
pub const MAX: f32 = 1.8;

/// How much bigger names are drawn on a view `logical_h` logical px tall, `touch` when played by touch.
pub fn factor(logical_h: f32, touch: bool) -> f32 {
    if !touch {
        return 1.0;
    }
    (PHONE_H / logical_h.max(1.0)).clamp(1.0, MAX)
}

/// [`factor`] for the primary window: the iPhone or Android app, `HST_TOUCH`, or a page last played by touch.
pub fn of(window: &Query<&Window>, device: Option<&hst_base::device::Device>) -> f32 {
    let touch = super::super::touch_pad::on() || device.is_some_and(|d| d.input == hst_base::device::Input::Touch);
    window.iter().next().map_or(1.0, |w| factor(w.height(), touch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_names_grow() {
        // no touch, or a tablet / desktop touch screen: as now
        assert_eq!(factor(390.0, false), 1.0);
        assert_eq!(factor(768.0, true), 1.0);
        assert_eq!(factor(1080.0, true), 1.0);
        // an iPhone 2622×1206 at 3× (402 px), a 360-px Android: noticeably bigger, capped
        let iphone = factor(402.0, true);
        assert!(iphone > 1.5 && iphone < 1.7, "{iphone}");
        assert_eq!(factor(300.0, true), MAX);
        // the smaller the screen, the bigger
        assert!(factor(360.0, true) > factor(430.0, true));
    }
}
