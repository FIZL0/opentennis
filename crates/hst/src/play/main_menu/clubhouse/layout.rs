//! The Clubhouse's layout: where the pills, the Online toggle and the tiles go on a view, and the clip.

use super::*;

/// The pills' height and the gap between them; the room kept clear before the pills, top left (F77: the Online
/// toggle's).
pub(super) const PILL_H: f32 = 26.0;
const PILL_GAP: f32 = 6.0;
const TAB_ROOM: f32 = 170.0;
/// F77: the Online toggle's height and widest width (it shrinks to the room top left on a narrow view).
pub(super) const SWITCH_H: f32 = 30.0;
const TOGGLE_W: f32 = 156.0;
/// The narrowest a tile gets, three across.
const NARROW: f32 = 120.0;
/// The header's room along the foot (pads, disc, version).
const FOOT_ROOM: f32 = 30.0;

/// Where the Clubhouse's parts go on a view.
pub(super) struct Lay {
    /// The view's edges (left, top, right, foot).
    pub(super) view: [f32; 4],
    /// Each shown tile's box, in `shown` order: row by row, two across where they fit (an odd last one spans both).
    pub(super) tiles: Vec<[f32; 4]>,
    /// Each pill (Settings, Extras, Quit): its row in `main_rows` and its box.
    pub(super) pills: Vec<(usize, [f32; 4])>,
    /// F77: the Online toggle's box, top left.
    pub(super) toggle: [f32; 4],
}

impl Lay {
    /// Every row's box, in `main_rows` order (what ↑↓←→ move between): a tile's, a pill's, the toggle's.
    pub(super) fn rects(&self, rows: &[Row]) -> Vec<[f32; 4]> {
        let shown = shown(rows);
        rows.iter()
            .enumerate()
            .map(|(i, &r)| {
                if r == Row::Switch {
                    return self.toggle;
                }
                if let Some(k) = shown.iter().position(|&(j, _)| j == i) {
                    return self.tiles[k];
                }
                self.pills.iter().find(|p| p.0 == i).map_or([0.0; 4], |p| p.1)
            })
            .collect()
    }
}

/// A pill's width for its words (fixed per row, so the layout needs no font).
pub(super) fn pill_w(r: Row) -> f32 {
    match r {
        // F131: room for each one's icon left of its words too
        Row::Quit if cfg!(target_arch = "wasm32") => 154.0 + PILL_ICON,
        Row::Quit => 58.0 + PILL_ICON,
        Row::Extras => 66.0 + PILL_ICON,
        Row::Settings => 80.0 + PILL_ICON,
        // F88: the name chip, room for its icon and Set your name
        Row::Profile => 136.0,
        _ => 130.0,
    }
}

/// Whether row `r` is one of the pills (not a tile, not the toggle).
pub(super) fn is_pill(r: Row) -> bool {
    matches!(r, Row::Profile | Row::Settings | Row::Extras | Row::Quit)
}

/// F77: whether row `r` is one of the foot tiles, Find a lobby and (M209) Mods, a row of their own under the rest.
pub(super) fn is_foot_tile(r: Row) -> bool {
    matches!(r, Row::FindLobby | Row::Mods)
}

/// Lays `pills` (row, width) along a line from `x` to `right` at `y`: from the right edge, squeezed alike when they
/// don't fit.
fn line(pills: &[(usize, f32)], x: f32, right: f32, y: f32, centred: bool) -> Vec<(usize, [f32; 4])> {
    let total: f32 = pills.iter().map(|p| p.1).sum::<f32>() + PILL_GAP * pills.len().saturating_sub(1) as f32;
    let k = ((right - x) / total.max(1.0)).min(1.0);
    let mut at = if centred { x + (right - x - total * k) / 2.0 } else { right - total * k };
    pills
        .iter()
        .map(|&(i, w)| {
            let r = [at, y, w * k, PILL_H];
            at += (w + PILL_GAP) * k;
            (i, r)
        })
        .collect()
}

/// The layout for `rows` (`main_rows`) on `view` (`Grid::view`): the Online toggle top left, Settings, Extras and
/// Quit as pills top right (on a line of their own under the toggle where they don't fit beside it), then the tiles in
/// two columns where they fit across (else one), centred, Find a lobby and Mods side by side on the last line,
/// the header along the foot. A short view takes the tiles' taglines first; the words keep their size throughout.
pub(super) fn lay(view: [f32; 4], rows: &[Row]) -> Lay {
    let [l0, t0, r0, b0] = view;
    let (l, r, b) = (l0 + 12.0, r0 - 12.0, b0 + 8.0);
    let w = r - l;
    // the toggle top left, the pills top right: Settings, Extras, Quit
    let toggle = [l, t0 + 12.0, TOGGLE_W.min(TAB_ROOM - 14.0).min(w), SWITCH_H];
    let top_pills: Vec<(usize, f32)> = rows.iter().enumerate().filter(|(_, r)| is_pill(**r)).map(|(i, &r)| (i, pill_w(r))).collect();
    let total: f32 = top_pills.iter().map(|p| p.1 + PILL_GAP).sum();
    let beside = total <= w - TAB_ROOM;
    let pill_y = if beside { toggle[1] + (SWITCH_H - PILL_H) / 2.0 } else { toggle[1] + SWITCH_H + 8.0 };
    let pills = line(&top_pills, if beside { l + TAB_ROOM } else { l }, r, pill_y, false);
    // the tiles under them; the foot tiles a line of their own under them
    let shown = shown(rows);
    let n = shown.iter().filter(|p| !is_foot_tile(p.1)).count().max(1);
    let duo = shown.iter().any(|p| is_foot_tile(p.1));
    let top = pill_y.max(toggle[1]) + SWITCH_H + 10.0;
    let foot = b - FOOT_ROOM - 8.0;
    let height_at = |cols: usize| {
        let lines = n.div_ceil(cols) + if !duo { 0 } else if cols == 1 { 2 } else { 1 };
        (lines, (foot - top - GAP * (lines - 1) as f32) / lines as f32)
    };
    // two across where they fit; three where two would squash them (a short wide view with every tile up; with the
    // foot tiles' line under them a little flatter first, as three across shrinks every tile's words)
    // (narrower, to fit: a short view at a big Menu Size with every tile up)
    let mut cols = if w >= 2.0 * TILE_W + GAP { 2 } else { 1 };
    if height_at(cols).1 < if duo { 30.0 } else { 44.0 } && n > 4 && w >= 3.0 * NARROW + 2.0 * GAP {
        cols = 3;
    }
    let tw = if cols == 3 { TILE_W.min((w - 2.0 * GAP) / 3.0) } else { TILE_W };
    let (lines, th) = height_at(cols);
    let th = th.clamp(24.0, 60.0);
    let block = cols as f32 * tw + GAP * (cols - 1) as f32;
    let x0 = l + (w - block) / 2.0;
    let height = lines as f32 * th + GAP * (lines - 1) as f32;
    // a tall view (a phone held up): the tiles down to the middle of the room under the pills
    let y0 = top + ((foot - top - height) / 2.0).clamp(0.0, 16.0);
    let mut tiles: Vec<[f32; 4]> = (0..n)
        .map(|t| {
            let (col, row) = (t % cols, t / cols);
            let wide = cols == 2 && t + 1 == n && n % 2 == 1;
            [x0 + col as f32 * (tw + GAP), y0 + row as f32 * (th + GAP), if wide { block } else { tw }, th]
        })
        .collect();
    if duo {
        // two halves of the block side by side (one across: one over the other)
        let y = y0 + n.div_ceil(cols) as f32 * (th + GAP);
        if cols == 1 {
            tiles.extend([[x0, y, block, th], [x0, y + th + GAP, block, th]]);
        } else {
            let half = (block - GAP) / 2.0;
            tiles.extend([[x0, y, half, th], [x0 + half + GAP, y, half, th]]);
        }
    }
    Lay { view: [l0, t0, r0, b0 + 16.0], tiles, pills, toggle }
}

/// B980: whether the Clubhouse is laid out round the touch pad: only while it is on screen (its gamepad connected,
/// `takeover::watch`). A controller in hand hides it, and the home lays out as on desktop: the tiles at the desktop
/// height with their taglines, the header in the corner.
pub(super) fn touch_laid(m: &Menu) -> bool {
    m.takeover_touch().is_some()
}

/// B980: the Clubhouse's room: below the touch pad's shoulder row while playing by touch (`Menu::club_view`), the
/// whole view otherwise.
pub(super) fn home_view(m: &Menu) -> [f32; 4] {
    room(m, touch_laid(m))
}

/// `home_view` with the touch pad up (`touch`) or not.
pub(super) fn room(m: &Menu, touch: bool) -> [f32; 4] {
    if touch { m.club_view() } else { m.grid.view }
}

/// Cuts the quads drawn since `from` to `rect` (pictures and words keep their place: the source is cut alike), dropping
/// those wholly outside.
pub(super) fn clip(d: &mut Draw, from: usize, [l, t, r, b]: [f32; 4]) {
    let mut k = from;
    while k < d.out.len() {
        let q = &mut d.out[k];
        let [x, y, w, h] = q.dst;
        let (x1, y1, x2, y2) = (x.max(l), y.max(t), (x + w).min(r), (y + h).min(b));
        if x2 <= x1 || y2 <= y1 {
            d.out.remove(k);
            continue;
        }
        if (x1, y1, x2, y2) != (x, y, x + w, y + h) {
            let [sx, sy, sw, sh] = q.src;
            let (fx, fy) = (sw / w, sh / h);
            q.src = [
                sx + (x1 - x) * fx,
                sy + (y1 - y) * fy,
                (x2 - x1) * fx,
                (y2 - y1) * fy,
            ];
            q.dst = [x1, y1, x2 - x1, y2 - y1];
        }
        k += 1;
    }
}
