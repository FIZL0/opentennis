//! The Clubhouse's layout: where the tab, the pills, the who's-playing switch and the tiles go on a view, and the clip.

use super::*;

/// The pills' height and the gap between them; the room the back tab takes before the pills (it grows to its words).
pub(super) const PILL_H: f32 = 26.0;
const PILL_GAP: f32 = 6.0;
const TAB_ROOM: f32 = 170.0;
/// The switch: its parts' height, widest width and gap; the L1 / R1 keys either side and their gap.
pub(super) const SWITCH_H: f32 = 30.0;
const SEG_W: f32 = 112.0;
const SEG_GAP: f32 = 6.0;
pub(super) const KEY_W: f32 = 26.0;
const KEY_GAP: f32 = 8.0;
/// The narrowest a tile gets, three across.
const NARROW: f32 = 120.0;
/// The header's room along the foot (pads, disc, version).
const FOOT_ROOM: f32 = 30.0;

/// Where the Clubhouse's parts go on a view.
pub(super) struct Lay {
    /// The view's edges (left, top, right, foot).
    pub(super) view: [f32; 4],
    pub(super) tab: [f32; 4],
    /// Each shown tile's box, in `shown` order: row by row, two across where they fit (an odd last one spans both).
    pub(super) tiles: Vec<[f32; 4]>,
    /// Each pill (Mods, Settings, Extras, Quit; online's Find a lobby, Join by code, Name & Relay): its row in
    /// `main_rows` and its box.
    pub(super) pills: Vec<(usize, [f32; 4])>,
    /// The switch's three parts (Just me, Friends here, Online), and the L1 / R1 keys' boxes where there's room.
    pub(super) switch: [[f32; 4]; 3],
    pub(super) keys: Option<[[f32; 4]; 2]>,
}

impl Lay {
    /// The whole switch's box (its three parts).
    pub(super) fn switch_box(&self) -> [f32; 4] {
        let [a, _, c] = self.switch;
        [a[0], a[1], c[0] + c[2] - a[0], a[3]]
    }

    /// Every row's box, in `main_rows` order (what ↑↓←→ move between): a tile's, a pill's, the switch's.
    pub(super) fn rects(&self, rows: &[Row]) -> Vec<[f32; 4]> {
        let shown = shown(rows);
        rows.iter()
            .enumerate()
            .map(|(i, &r)| {
                if r == Row::Switch {
                    return self.switch_box();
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
        Row::Quit if cfg!(target_arch = "wasm32") => 160.0,
        Row::Mods | Row::Quit => 64.0,
        Row::Extras => 72.0,
        Row::Settings => 86.0,
        Row::FindLobby | Row::JoinCode => 122.0,
        _ => 130.0,
    }
}

/// Whether row `r` is one of the pills (not a tile, not the switch).
pub(super) fn is_pill(r: Row) -> bool {
    matches!(r, Row::Mods | Row::Settings | Row::Extras | Row::Quit | Row::FindLobby | Row::JoinCode | Row::Online)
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

/// The layout for `rows` (`main_rows`) on `view` (`Grid::view`): the back tab top left with Mods, Settings, Extras
/// and Quit as pills beside it on the right (on a line of their own under it where they don't fit), the switch
/// centred under them, then the tiles in two columns where they fit across (else one), centred, online's pills under
/// them, the header along the foot. A short view takes the tiles' taglines first; the words keep their size
/// throughout.
pub(super) fn lay(view: [f32; 4], rows: &[Row]) -> Lay {
    let [l0, t0, r0, b0] = view;
    let (l, r, b) = (l0 + 12.0, r0 - 12.0, b0 + 8.0);
    let w = r - l;
    let tab = [l, t0 + 10.0, 150.0, 34.0];
    // the pills top right: Mods, Settings, Extras, Quit
    let top_pills: Vec<(usize, f32)> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| matches!(r, Row::Mods | Row::Settings | Row::Extras | Row::Quit))
        .map(|(i, &r)| (i, pill_w(r)))
        .collect();
    let total: f32 = top_pills.iter().map(|p| p.1 + PILL_GAP).sum();
    let beside = total <= w - TAB_ROOM;
    let (pill_y, head) = if beside { (t0 + 14.0, t0 + 54.0) } else { (t0 + 52.0, t0 + 52.0 + PILL_H + 8.0) };
    let mut pills = line(&top_pills, if beside { l + TAB_ROOM } else { l }, r, pill_y, false);
    // the switch, centred: its keys either side where there's room for them and the parts at full width
    let full = 3.0 * SEG_W + 2.0 * SEG_GAP;
    let keyed = w >= full + 2.0 * (KEY_W + KEY_GAP);
    let seg = if keyed { SEG_W } else { ((w - 2.0 * SEG_GAP) / 3.0).min(SEG_W) };
    let span = 3.0 * seg + 2.0 * SEG_GAP;
    let sx = l + (w - span) / 2.0;
    let switch = std::array::from_fn(|k| [sx + k as f32 * (seg + SEG_GAP), head, seg, SWITCH_H]);
    let keys = keyed.then(|| {
        let ky = head + (SWITCH_H - 20.0) / 2.0;
        [[sx - KEY_GAP - KEY_W, ky, KEY_W, 20.0], [sx + span + KEY_GAP, ky, KEY_W, 20.0]]
    });
    // the tiles under it, online's pills under them
    let online: Vec<(usize, f32)> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| matches!(r, Row::FindLobby | Row::JoinCode | Row::Online))
        .map(|(i, &r)| (i, pill_w(r)))
        .collect();
    let under = if online.is_empty() { 0.0 } else { PILL_H + GAP };
    let n = shown(rows).len().max(1);
    let top = head + SWITCH_H + 14.0;
    let foot = b - FOOT_ROOM - 8.0 - under;
    let height_at = |cols: usize| {
        let lines = n.div_ceil(cols);
        (lines, (foot - top - GAP * (lines - 1) as f32) / lines as f32)
    };
    // two across where they fit; three where two would squash them (a short wide view with every tile up)
    // (narrower, to fit: a short view at a big Menu Size with every tile up)
    let mut cols = if w >= 2.0 * TILE_W + GAP { 2 } else { 1 };
    if height_at(cols).1 < 44.0 && n > 4 && w >= 3.0 * NARROW + 2.0 * GAP {
        cols = 3;
    }
    let tw = if cols == 3 { TILE_W.min((w - 2.0 * GAP) / 3.0) } else { TILE_W };
    let (lines, th) = height_at(cols);
    let th = th.clamp(24.0, 60.0);
    let block = cols as f32 * tw + GAP * (cols - 1) as f32;
    let x0 = l + (w - block) / 2.0;
    let height = lines as f32 * th + GAP * (lines - 1) as f32;
    // a tall view (a phone held up): the tiles down to the middle of the room under the switch
    let y0 = top + ((foot - top - height) / 2.0).clamp(0.0, 16.0);
    let tiles = (0..n)
        .map(|t| {
            let (col, row) = (t % cols, t / cols);
            let wide = cols == 2 && t + 1 == n && n % 2 == 1;
            [x0 + col as f32 * (tw + GAP), y0 + row as f32 * (th + GAP), if wide { block } else { tw }, th]
        })
        .collect();
    if !online.is_empty() {
        pills.extend(line(&online, l, r, y0 + height + GAP, true));
    }
    Lay { view: [l0, t0, r0, b0 + 16.0], tab, tiles, pills, switch, keys }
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
