//! B1084: on a touch screen the roster's own seat (the keyboard's, played by touch) shows no key caps or button art:
//! no Esc on Leave, no N on Rename, no L1 / R1 round the costume, no Select key on the hand pill, no L3 on the Mode
//! pill; off touch they're all there.

use super::super::super::super::controls::Bindings;
use super::super::super::title_bar::with_taps;
use super::super::super::{Dev, Grid, Menu, Screen, Tex, drawn};
use super::*;

/// The key caps (a chip's dark words) and button art the roster with 1P on the keyboard's seat draws at `aspect` in its
/// title bar and cards' top rows.
fn caps(aspect: f32, taps: bool) -> usize {
    let text = super::super::super::pointer::tests::text_with_mods(0);
    let m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], grid: Grid::fit(aspect), ..Menu::default() };
    let d = with_taps(taps, || drawn(&m, &text, &Bindings::default(), &[], 0, 0.0));
    // the cards' header band and their pill row (above the stats; the Start button's words below are dark too)
    let top = |q: &&super::super::super::Quad| q.dst[1] < 200.0;
    d.out.iter().filter(top).filter(|q| matches!(q.tex, Tex::Glyph(..)) || (q.tex == Tex::Font && q.rgb == hex(BG))).count()
}

#[test]
fn the_touch_seat_shows_no_keys() {
    for aspect in [19.5 / 9.0, 16.0 / 9.0, 4.0 / 3.0] {
        assert!(caps(aspect, false) > 0, "{aspect}: the check sees no key caps off touch");
        assert_eq!(caps(aspect, true), 0, "{aspect}: key caps or button art on the touch roster");
    }
}
