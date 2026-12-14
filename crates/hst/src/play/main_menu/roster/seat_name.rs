//! B1160: the device a roster card names for its seat. On a screen worked by taps alone the touch screen's own seat (the
//! keyboard's, or the on-screen pad's once it took the seat) says "Touch", as the home screen's seat list does, not
//! "Keyboard" or "Controller 1".

use bevy::prelude::Entity;

use super::super::title_bar::taps_only;
use super::super::{Dev, Menu, dev_name};

/// The touch seat's name on the roster.
pub(super) const TOUCH: &str = "Touch";

impl Menu {
    /// Whether `seat` is the touch screen's own seat: the keyboard's or the on-screen pad's, on a screen worked by taps.
    fn touch_seat(&self, seat: Option<Dev>) -> bool {
        taps_only() && (seat == Some(Dev::Keys) || matches!(seat, Some(Dev::Pad(e)) if self.takeover_touch() == Some(e)))
    }
}

/// The device player `p`'s card names: "Touch" for the touch screen's seat, else the assignment screen's name.
pub(super) fn seat_name(m: &Menu, p: usize, pads: &[Entity]) -> String {
    if m.touch_seat(m.seats[p]) { TOUCH.into() } else { dev_name(m.seats[p], pads) }
}

#[cfg(test)]
mod tests {
    use super::super::super::title_bar::with_taps;
    use super::super::super::{Dev, Menu, Screen};
    use super::*;

    #[test]
    fn the_touch_seat_says_touch() {
        let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
        with_taps(true, || assert_eq!(seat_name(&m, 0, &[]), "Touch"));
        with_taps(false, || assert_eq!(seat_name(&m, 0, &[]), "Keyboard"));
        // the on-screen pad's seat once it took the screen's seat (B752); a real controller keeps its name
        let (touch, real) = (Entity::from_bits(7), Entity::from_bits(9));
        m.set_touch_pad(Some(touch));
        m.seats = [Some(Dev::Pad(touch)), Some(Dev::Pad(real)), None, None];
        with_taps(true, || {
            assert_eq!(seat_name(&m, 0, &[touch, real]), "Touch");
            assert_eq!(seat_name(&m, 1, &[touch, real]), "Controller 2");
        });
    }
}
