//! The Clubhouse's layout: where the tiles, card, tab and Quit go on a view, and the clip.

use super::*;

/// The player card's width, its height with the original's stats rows, and without them (less: no card).
pub(super) const CARD_W: f32 = 236.0;
pub(super) const CARD_FULL: f32 = 318.0;
pub(super) const CARD_SHORT: f32 = 226.0;

/// Where the Clubhouse's parts go on a view.
pub(super) struct Lay {
    /// The view's edges (left, top, right, foot).
    pub(super) view: [f32; 4],
    pub(super) tab: [f32; 4],
    /// Each shown tile's box, the left column top to bottom first.
    pub(super) tiles: Vec<[f32; 4]>,
    /// The player card's box, and whether the original's stats rows fit in it.
    pub(super) card: Option<([f32; 4], bool)>,
    /// Quit's top left.
    pub(super) quit: [f32; 2],
}

/// The layout for `n` tiles on `view` (`Grid::view`): two columns of tiles where they fit across (else one), the card
/// beside them on a wide enough view or under them on a tall one (none where neither has room), Quit along the foot.
/// A short view takes the headroom over the tiles first, then the tiles' taglines; the words keep their size
/// throughout.
pub(super) fn lay(view: [f32; 4], n: usize) -> Lay {
    let [l0, t0, r0, b0] = view;
    let (l, r, b) = (l0 + 12.0, r0 - 12.0, b0 + 8.0);
    let w = r - l;
    let quit_y = b - 30.0;
    let n = n.max(1);
    let cols = if w >= 2.0 * TILE_W + GAP { 2 } else { 1 };
    let lines = n.div_ceil(cols);
    let fit = |top: f32, foot: f32| (foot - top - GAP * (lines - 1) as f32) / lines as f32;
    let foot = quit_y - 8.0;
    let roomy = [76.0, 60.0].into_iter().find_map(|head| {
        let th = fit(t0 + head, foot).min(60.0);
        (th >= 50.0).then_some((t0 + head, th))
    });
    // tiles no taller than the roomy ones were, so the taglines only ever go as the view shrinks
    let (top, th) = roomy.unwrap_or_else(|| (t0 + 60.0, fit(t0 + 60.0, foot).clamp(24.0, 50.0)));
    let block = cols as f32 * TILE_W + GAP * (cols - 1) as f32;
    let (x0, card) = if w >= block + 12.0 + CARD_W {
        let spare = w - block - 12.0 - CARD_W;
        let h = (foot + 6.0 - (t0 + 58.0)).min(CARD_FULL);
        (
            l + spare * 0.15,
            (h >= CARD_SHORT).then_some((
                [r - CARD_W - spare * 0.15, t0 + 58.0, CARD_W, h],
                h >= CARD_FULL,
            )),
        )
    } else {
        let y = top + lines as f32 * (th + GAP) + 8.0;
        let h = (foot - y).min(CARD_FULL);
        (
            l + (w - block) / 2.0,
            (h >= CARD_SHORT).then_some(([l + (w - CARD_W) / 2.0, y, CARD_W, h], h >= CARD_FULL)),
        )
    };
    let mut tiles: Vec<[f32; 4]> = (0..n)
        .map(|t| {
            [
                x0 + (t / lines) as f32 * (TILE_W + GAP),
                top + (t % lines) as f32 * (th + GAP),
                TILE_W,
                th,
            ]
        })
        .collect();
    // a tall view (a phone held up): tiles and card down to the middle of the room under the tab
    let bottom = tiles
        .iter()
        .chain(card.iter().map(|c| &c.0))
        .map(|r| r[1] + r[3])
        .fold(0.0, f32::max);
    let dy = ((foot - bottom) / 2.0).max(0.0);
    tiles.iter_mut().for_each(|r| r[1] += dy);
    let card = card.map(|([x, y, w, h], full)| ([x, y + dy, w, h], full));
    Lay {
        view: [l0, t0, r0, b0 + 16.0],
        tab: [l, t0 + 10.0, 150.0, 34.0],
        tiles,
        card,
        quit: [l, quit_y],
    }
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
