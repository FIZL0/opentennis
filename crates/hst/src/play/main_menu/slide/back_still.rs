//! B1127: on touch every page under the title band shows the touch Back button top left (`title_bar`), pinned to the
//! window's side rather than spanning it as the band does, so a plain slide moved and faded it with the page: on a
//! phone a submenu switch (Match's page or a contest's page to the select, and back) slid the button out and in again
//! under a band that stayed put. Between two pages that both show the same button it now stays where it is, as the
//! band does; to or from a page without it (or with it elsewhere) it slides with the page as before.

use super::super::{Quad, title_bar};

/// `quads` (a page's frame) moved `dx` and faded by `a`, as `super::shift` does, but for the touch Back button where
/// `other` (the page on the slide's other side) shows the same one.
pub(super) fn shift(quads: Vec<Quad>, other: &[Quad], dx: f32, a: f32) -> Vec<Quad> {
    let button = |q: &[Quad]| q.iter().filter(|q| title_bar::back_button_quad(q)).copied().collect::<Vec<_>>();
    let mine = button(&quads);
    if mine.is_empty() || mine != button(other) {
        return super::shift(quads, dx, a);
    }
    // each quad in place, the button's left where it is
    let mut out = Vec::with_capacity(quads.len());
    for q in quads {
        let keep = title_bar::back_button_quad(&q);
        out.extend(if keep { vec![q] } else { super::shift(vec![q], dx, a) });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::super::{Anchor, Tex};
    use super::*;

    fn quad(anchor: Anchor, dst: [f32; 4]) -> Quad {
        Quad { tex: Tex::Solid, src: [0.0; 4], dst, rgb: [128.0; 3], alpha: 128.0, tile: false, anchor, angle: 0.0, round: [0.0; 4], rim: 0.0 }
    }

    /// The button stays where both pages show it; the rest of the page moves and fades; with the other page lacking it,
    /// it moves too.
    #[test]
    fn the_button_stays_where_both_pages_show_it() {
        let button = quad(Anchor::Sides, [8.0, 16.0, 70.0, 24.0]);
        let card = quad(Anchor::Sides, [200.0, 100.0, 50.0, 50.0]);
        let out = shift(vec![button, card], &[button], 30.0, 0.5);
        assert_eq!(out[0], button);
        assert_eq!((out[1].dst[0], out[1].alpha), (230.0, 64.0));
        let out = shift(vec![button, card], &[card], 30.0, 0.5);
        assert_eq!((out[0].dst[0], out[0].alpha), (38.0, 64.0));
    }
}
