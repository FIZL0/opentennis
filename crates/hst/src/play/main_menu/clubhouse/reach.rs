//! B1018, B1021: ↑↓←→ between the Online toggle, the pills (the name chip, Settings, Donate, Quit) and the top tiles. The
//! pills sit beside the toggle where they fit, else on a line of their own under it: there they are a step between
//! the toggle and the tiles, never jumped over; ←→ from the toggle or a pill keep to their own line.

use super::*;

/// Where a direction from row `sel` goes when it starts or ends on the toggle or a pill line; None: the usual nearest
/// box that way (`online::pill_step`).
pub(super) fn header_step(rows: &[Row], rects: &[[f32; 4]], sel: usize, top: f32, k: Press) -> Option<usize> {
    let switch = rows.iter().position(|&r| r == Row::Switch)?;
    let pills: Vec<usize> = (0..rows.len()).filter(|&i| layout::is_pill(rows[i])).collect();
    let mid_y = |r: [f32; 4]| r[1] + r[3] / 2.0;
    let mid_x = |r: [f32; 4]| r[0] + r[2] / 2.0;
    // the pills on the toggle's line, or their own under it
    let beside = pills.iter().all(|&i| (mid_y(rects[i]) - mid_y(rects[switch])).abs() < layout::PILL_H);
    let nearest = |from: usize, among: &mut dyn Iterator<Item = usize>| {
        let x = mid_x(rects[from]);
        among.min_by(|&a, &b| (mid_x(rects[a]) - x).abs().total_cmp(&(mid_x(rects[b]) - x).abs()))
    };
    let top_tile = |i: usize| !layout::is_pill(rows[i]) && i != switch && rects[i][1] <= top;
    let on_header = sel == switch || pills.contains(&sel);
    if k.left || k.right {
        // the toggle and the pills: along their own line, never off it to a tile
        if !on_header {
            return None;
        }
        let line: Vec<[f32; 4]> = (0..rects.len())
            .map(|i| if i == switch || pills.contains(&i) { rects[i] } else { [f32::NAN; 4] })
            .collect();
        return Some(super::super::online::pill_step(&line, sel, k));
    }
    if k.up && top_tile(sel) {
        // ↑ from the top tiles: the pill line over them, else the toggle
        return Some(if beside || pills.is_empty() { switch } else { nearest(sel, &mut pills.iter().copied()).unwrap_or(switch) });
    }
    if k.up && !beside && pills.contains(&sel) {
        return Some(switch);
    }
    if k.down && sel == switch {
        // ↓ from the toggle: the pill line under it, else the top tile under its middle
        let to = if beside || pills.is_empty() {
            nearest(sel, &mut (0..rows.len()).filter(|&i| top_tile(i)))
        } else {
            nearest(sel, &mut pills.iter().copied())
        };
        return Some(to.unwrap_or(sel));
    }
    if k.down && !beside && pills.contains(&sel) {
        return nearest(sel, &mut (0..rows.len()).filter(|&i| top_tile(i)));
    }
    None
}
