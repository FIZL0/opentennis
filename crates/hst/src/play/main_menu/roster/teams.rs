//! B854: a doubles cup's select names each team once over its side's pair of cards: the first team over 1P and 2P,
//! the other over 3P and 4P (the cards themselves say 1P–4P, as on every doubles select).

#[allow(unused_imports)]
use super::*;

/// The team-name line's height over the cards (mockup px), the room `Menu::columns` makes for it.
pub(in crate::play::main_menu) const TEAM_LINE: f32 = 34.0;

/// The room the select's columns leave over the cards for the team names (none but on a doubles cup's select).
pub(in crate::play::main_menu) fn team_line_h(m: &Menu) -> f32 {
    if m.tour_team_names().is_some() && m.players() >= 4 { TEAM_LINE * PY } else { 0.0 }
}

/// Each team's name centred over its pair, a rule either side of it out to the pair's edges. Two rows of two (a tall
/// window): the second team's name sits on the gap between the rows, in a pill.
pub(super) fn draw(d: &mut Draw, m: &Menu, c: &Columns) {
    let Some(names) = m.tour_team_names() else { return };
    if c.n < 4 {
        return;
    }
    let size = 22.0 * PY;
    for (s, name) in names.iter().enumerate() {
        let [x0, top, ..] = c.parts(2 * s).card;
        let [x1, top1, w1, _] = c.parts(2 * s + 1).card;
        let (left, right) = (x0, x1 + w1);
        let stacked_second = s == 1 && top > c.parts(0).card[1] + 1.0;
        let tw = d.width(name, size).min(right - left - 80.0 * PX).max(0.0);
        let name = ellipsis(d, name, size, tw + 1.0);
        let cx = (left + right) / 2.0;
        if stacked_second {
            // the rows' gap: a pill over both cards' borders
            let (pw, ph) = (tw + 28.0 * PX, size + 10.0 * PY);
            let cy = top.min(top1) - GAP * PY / 2.0;
            rounded(d, [cx - pw / 2.0, cy - ph / 2.0, pw, ph], ph / 2.0, hex(look::INK), 128.0);
            d.centred(&name, cx, cy - size / 2.0, size, WHITE);
            continue;
        }
        let cy = top - TEAM_LINE * PY / 2.0;
        d.centred(&name, cx, cy - size / 2.0, size, hex(look::INK));
        let (gap, t) = (14.0 * PX, 2.0 * PY);
        let ink = hex(look::INK);
        // a narrow pair: no rule shorter than nothing
        let rule = ((cx - tw / 2.0 - gap) - (left + 6.0 * PX)).max(0.0);
        if rule > 0.0 {
            rounded(d, [left + 6.0 * PX, cy - t / 2.0, rule, t], t / 2.0, ink, 90.0);
            rounded(d, [right - 6.0 * PX - rule, cy - t / 2.0, rule, t], t / 2.0, ink, 90.0);
        }
    }
}
