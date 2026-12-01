//! The Clubhouse's player card and the match cards other screens borrow.

use super::*;

/// The player card: the name, your character turning in 3D, what we keep, and the original's stats rows (F23: the
/// name's career stats).
/// `full`: the original's rows fit too.
pub(super) fn card(d: &mut Draw, m: &Menu, [cx, cy, cw, ch]: [f32; 4], full: bool) {
    d.box3(
        [cx, cy, cw, ch],
        16.0,
        [Some(INK), Some(WHITE), Some([118.0, 112.0, 100.0])],
        128.0,
    );
    // F25: player 1 (the first saved name) unless L1 / R1 flipped to another saved player
    let names: Vec<&str> = m.names.saved.iter().map(String::as_str).take(4).collect();
    let k = if names.is_empty() {
        0
    } else {
        m.club.card % names.len()
    };
    let who = names.get(k).copied().unwrap_or("Player 1");
    d.box3(
        [cx + 8.0, cy + 8.0, cw - 16.0, 34.0],
        10.0,
        [Some(INK), None, Some([40.0, 60.0, 100.0])],
        128.0,
    );
    d.label(who, cx + cw / 2.0, cy + 14.0, 22.0, cw - 90.0, WHITE);
    if names.len() > 1 {
        // the bumpers' hint either side of the name
        for (label, bx, flip) in [("L1", cx + 14.0, false), ("R1", cx + cw - 40.0, true)] {
            d.box3(
                [bx, cy + 15.0, 26.0, 20.0],
                8.0,
                [Some(INK), None, Some([90.0; 3])],
                128.0,
            );
            d.label(label, bx + 13.0, cy + 17.0, 12.0, 24.0, WHITE);
            d.hit(
                [bx, cy + 15.0, 26.0, 20.0],
                pointer::press(move |k| if flip { k.next = true } else { k.prev = true }),
            );
        }
        let dots = names.len() as f32;
        for j in 0..names.len() {
            let on = j == k;
            d.pill_at(
                [
                    cx + cw / 2.0 - dots * 6.0 + j as f32 * 12.0,
                    cy + 46.0,
                    8.0,
                    8.0,
                ],
                [INK, WHITE, if on { GOLD } else { [70.0; 3] }],
                128.0,
            );
        }
    }
    // the favorite (else last played) character, live in 3D (`previews.rs` draws `preview_pick(0)` into this box)
    let model = [cx + 10.0, cy + 58.0, 104.0, 150.0];
    d.box3(
        model,
        12.0,
        [Some(INK), Some(WHITE), Some([80.0, 100.0, 120.0])],
        128.0,
    );
    d.q(
        Tex::Preview(0),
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
    let (_, fav) = m.card_who();
    d.text(
        if fav { "Your favorite" } else { "Last played" },
        cx + 20.0,
        cy + 64.0,
        9.0,
        WHITE,
    );
    // what we keep: the Challenge class / cleared / tier, the Gauntlet best
    let mut kept: Vec<(String, String)> = super::super::challenge_screen::card()
        .into_iter()
        .map(|(a, b)| (a.to_string(), b))
        .collect();
    let (run, best) = super::super::gauntlet::card();
    kept.push(("Gauntlet best".into(), best.unwrap_or_else(|| "-".into())));
    if let Some(r) = run {
        kept.push(("Gauntlet run".into(), r));
    }
    let (fx, fw) = (cx + 122.0, cw - 130.0);
    for (j, (a, b)) in kept.iter().take(5).enumerate() {
        let y = cy + 60.0 + 30.0 * j as f32;
        d.text(a, fx, y, 10.0, [40.0; 3]);
        super::super::home::fit_text(d, b, fx, y + 12.0, 15.0, fw, INK);
    }
    // F23: the original's Data > Stats rows, from the career stats (`player_stats`) of the name shown
    if !full {
        return;
    }
    let rows = hst_play::play::player_stats::career(who)
        .unwrap_or_default()
        .rows();
    let y0 = cy + 228.0;
    d.q(
        Tex::Solid,
        [0.0; 4],
        [cx + 10.0, y0 - 4.0, cw - 20.0, 1.0],
        [70.0; 3],
        128.0,
    );
    let col_w = (cw - 24.0) / 2.0;
    for (j, (s, v)) in rows.iter().enumerate() {
        let (col, line) = (j % 2, j / 2);
        let (x, y) = (cx + 12.0 + col as f32 * col_w, y0 + line as f32 * 20.0);
        d.text(s, x, y, 9.5, [55.0; 3]);
        super::super::home::fit_text(d, v, x, y + 9.0, 9.0, col_w - 6.0, INK);
    }
}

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
