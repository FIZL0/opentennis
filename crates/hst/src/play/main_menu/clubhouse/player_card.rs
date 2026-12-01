//! The match cards Challenge and Gauntlet draw (F53: the home screen has no player card any more).

use super::*;

/// F25: a match card's character, big in 3D (preview `i`, `previews.rs`), its name, a line under it
/// (`sub`) and its five grades, in `[x, y, w, h]`.
pub(in crate::play::main_menu) fn big_card(
    d: &mut Draw,
    i: usize,
    who: Who,
    sub: &str,
    rect: [f32; 4],
) {
    let name = match who {
        Who::Disc(ch) => super::super::CHAR_NAMES.get(ch).copied().unwrap_or("?"),
        Who::Mod(_) => "",
    };
    big_card_named(d, i, who, name, sub, rect);
}

/// F30: [`big_card`] with the name given (a mod character's own, which the drawing has no list of).
pub(in crate::play::main_menu) fn big_card_named(
    d: &mut Draw,
    i: usize,
    who: Who,
    name: &str,
    sub: &str,
    [x, y, w, h]: [f32; 4],
) {
    // a wide box: the model on the left, the words and grades beside it; else stacked
    let wide = w > h * 1.3;
    let stats_h = if wide {
        h - 44.0
    } else {
        (h * 0.3).clamp(40.0, 80.0)
    };
    let model = if wide {
        [x, y, h * 0.8, h]
    } else {
        [x, y, w, h - stats_h - 40.0]
    };
    d.box3(
        model,
        12.0,
        [Some(INK), Some(WHITE), Some([80.0, 100.0, 120.0])],
        128.0,
    );
    d.q(
        Tex::Preview(i),
        super::super::previews::FIT,
        [
            model[0] + 4.0,
            model[1] + 4.0,
            model[2] - 8.0,
            model[3] - 8.0,
        ],
        WHITE,
        128.0,
    );
    let [ix, ny, iw] = if wide {
        [x + model[2] + 12.0, y, w - model[2] - 12.0]
    } else {
        [x, y + model[3] + 4.0, w]
    };
    d.label(name, ix + iw / 2.0, ny, 16.0, iw, INK);
    d.label(
        sub,
        ix + iw / 2.0,
        ny + 18.0,
        11.0,
        iw,
        super::super::home::MUTED,
    );
    let grades = super::super::grades_of(d.text, who);
    super::super::roster::stats(d, Some(grades), [ix, ny + 36.0, iw, stats_h]);
}
