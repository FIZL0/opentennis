//! B816a: a pill's word sized and placed so all of it (capitals' tops to the g's and y's tails) stays inside the
//! pill's fill at any pill height, its capitals centred on the pill.

/// Our font's letters, in the glyph sheet's units (a line 32 high, the baseline 28 down, a capital 22 tall): the
/// highest ink (an l's or j's top) and the lowest (a g's tail), measured from the font.
const INK_TOP: f32 = 5.4;
const INK_FOOT: f32 = 35.0;
/// The middle of a capital: what sits on the pill's middle line.
const CAP_MID: f32 = 17.0;
/// The pill's rim and ring each take this share of its height off each side (`pill::pill_layers`).
const RIM: f32 = 4.0 / 38.0;
/// Room left between the ink and the fill's edge, a share of the pill's height.
const GAP: f32 = 0.02;

/// The word's size and its line top below the pill's top, for a pill `h` tall, as big as `most` (a share of `h`)
/// allows while every letter stays inside the fill.
pub(super) fn fit(h: f32, most: f32) -> (f32, f32) {
    // the room from the middle line to the fill's edge, past which no ink goes (the tails reach furthest)
    let half = h * (0.5 - RIM - GAP);
    let reach = (INK_FOOT - CAP_MID).max(CAP_MID - INK_TOP);
    let size = (h * most).min(half * 32.0 / reach);
    (size, h / 2.0 - CAP_MID * size / 32.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter's ink stays inside the pill's fill, at any pill height and asked size.
    #[test]
    fn words_stay_inside_the_pill() {
        for h in [20.0, 38.0, 47.0, 60.0, 94.0, 141.0] {
            for most in [0.5, 0.8, 1.2] {
                let (size, dy) = fit(h, most);
                let (top, foot) = (dy + INK_TOP * size / 32.0, dy + INK_FOOT * size / 32.0);
                let fill = (h * RIM, h * (1.0 - RIM));
                assert!(top >= fill.0 && foot <= fill.1, "{h} {most}: ink {top}..{foot} fill {fill:?}");
                assert!(size <= h * most + 1e-4);
                // capitals centred
                assert!((dy + CAP_MID * size / 32.0 - h / 2.0).abs() < 1e-3);
            }
        }
    }
}
