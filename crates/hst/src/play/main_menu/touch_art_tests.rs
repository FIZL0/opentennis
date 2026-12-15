//! B1102: on a touch screen worked by taps alone the menus draw no button art: the roster's pills (Rename, Leave,
//! costume, hand, Singles / Doubles), the doubles select, and the Controllers screen's Start and Add COM pills keep
//! their words and taps but lose their keys; a controller played last brings the art back.

use super::super::super::controls::Bindings;
use super::super::title_bar::with_taps;
use super::super::{Dev, Grid, Menu, Screen, Tex, drawn};
use super::with_touch;

/// The screens of the task's check: roster1 (1P on the keyboard's seat vs a computer), chars (doubles), assign.
fn screens(aspect: f32) -> Vec<(&'static str, Menu)> {
    let grid = Grid::fit(aspect);
    let seats = [Some(Dev::Keys), None, None, None];
    vec![
        ("roster1", Menu { screen: Screen::Chars, seats, grid, ..Menu::default() }),
        ("chars", Menu { screen: Screen::Chars, doubles: true, seats, grid, ..Menu::default() }),
        ("assign", Menu { screen: Screen::Assign, doubles: true, seats, grid, ..Menu::default() }),
    ]
}

/// The button art `m` draws, played by touch (`touch`: the device last used, `taps`: the menus worked by taps alone).
fn art(m: &Menu, touch: bool, taps: bool) -> usize {
    let text = super::super::pointer::tests::text_with_mods(0);
    let d = with_touch(touch, || with_taps(taps, || drawn(m, &text, &Bindings::default(), &[], 0, 0.0)));
    d.out.iter().filter(|q| matches!(q.tex, Tex::Glyph(..))).count()
}

#[test]
fn touch_menus_draw_no_button_art() {
    for aspect in [19.5 / 9.0, 4.0 / 3.0] {
        for (name, m) in screens(aspect) {
            assert!(art(&m, false, false) > 0, "{name} at {aspect}: the check sees no button art off touch");
            assert_eq!(art(&m, true, true), 0, "{name} at {aspect}: button art on touch");
        }
    }
}
