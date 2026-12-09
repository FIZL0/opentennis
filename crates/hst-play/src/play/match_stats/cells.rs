//! F115 (concept K26, option A): where each player's part of the stats board sits, and the computer's rank label's
//! size. Singles is laid out as wide as doubles (each player's column spans its team's two), so the score board, the
//! stats board and the Longest Rally bar share one frame width and left edge in both. Every value sits in its own
//! cell, clear of the frame and of the line between partners. Drawing only.

/// The frame's left and right end (640 px): the stats board's, the score board's over it and the Longest Rally bar's.
pub(super) const FRAME: [i32; 2] = [32, 608];
/// The frame's edge inside those ends, its corners' height and its height over the header: what stays its own
/// size when the frame's header part is drawn taller.
pub(super) const EDGE: i32 = 8;
pub(super) const CORNER: i32 = 16;

/// Player `p`'s header pill: its left and width. Doubles: a 96-px column each; singles: the team's two in one.
pub(super) fn head(singles: bool, p: usize) -> (i32, i32) {
    let x = [FRAME[0] + EDGE, 408][p & 1];
    if singles { (x, 192) } else { (x + if p >= 2 { 96 } else { 0 }, 96) }
}

/// Player `p`'s value cell, from and to (640 px): the header's column inside the frame, clear of the partner line on
/// its left (doubles' second player a side).
pub(super) fn cell(singles: bool, p: usize) -> (f32, f32) {
    let (x, w) = head(singles, p);
    let line = if !singles && p >= 2 { 2.0 } else { 0.0 };
    (x as f32 + line, (x + w) as f32)
}

/// Team `t`'s cell across both partners (the Match Rating row's).
pub(super) fn team(singles: bool, t: usize) -> (f32, f32) {
    if singles { cell(true, t) } else { (cell(false, t).0, cell(false, t + 2).1) }
}

/// The rank sheet's labels (a 64×24 cell a row): each one's ink's right end, its capitals' top and its baseline
/// (sheet px, measured from the disc's sheet). The five "Lv" labels are lettered larger than the named ranks.
const RANK_INK: [[f32; 3]; 21] = [
    [34.0, 3.0, 13.0],
    [34.0, 3.0, 13.0],
    [34.0, 3.0, 13.0],
    [33.0, 3.0, 13.0],
    [31.0, 3.0, 13.0],
    [35.0, 4.0, 11.0],
    [29.0, 3.0, 11.0],
    [32.0, 3.0, 11.0],
    [33.0, 3.0, 11.0],
    [30.0, 3.0, 11.0],
    [35.0, 3.0, 11.0],
    [23.0, 3.0, 11.0],
    [25.0, 3.0, 11.0],
    [34.0, 3.0, 11.0],
    [25.0, 3.0, 11.0],
    [23.0, 3.0, 11.0],
    [37.0, 3.0, 11.0],
    [19.0, 4.0, 12.0],
    [35.0, 3.0, 11.0],
    [36.0, 3.0, 11.0],
    [32.0, 4.0, 12.0],
];
/// The "Lv" labels' capitals' height (sheet px).
const LV_CAP: f32 = 10.0;
/// How much of a cell's height a label's ink (its outline's descenders too) takes.
const RANK_ROWS: f32 = 16.0;

/// Rank label `r` in `room` (from, to; 640 px), its baseline at `baseline`, its left at `x` where it fits: its sheet
/// part and its rect. Every label's capitals as tall as an "Lv" label's with its cell across the room (the size it had
/// before), shrunk only to fit the room.
pub(super) fn rank(r: usize, room: [f32; 2], x: f32, baseline: f32) -> ([f32; 4], [f32; 4]) {
    let [ink, top, base] = RANK_INK[r.min(RANK_INK.len() - 1)];
    let room_w = room[1] - room[0];
    let k = (room_w / 64.0 * LV_CAP / (base - top)).min(room_w / ink);
    let (w, h) = (ink * k, RANK_ROWS * k);
    let x = x.min(room[1] - w).max(room[0]);
    ([0.0, r as f32 * 24.0, ink, RANK_ROWS], [x, baseline - base * k, w, h])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every cell inside the frame's edge and clear of the partner lines; a team's cell spans both partners'.
    #[test]
    fn cells_inside_the_frame() {
        let inner = [(FRAME[0] + EDGE) as f32, (FRAME[1] - EDGE) as f32];
        for singles in [true, false] {
            let n = if singles { 2 } else { 4 };
            for p in 0..n {
                let (a, b) = cell(singles, p);
                assert!(a >= inner[0] && b <= inner[1] && b - a >= 94.0, "{singles} {p}: {a} {b}");
            }
            assert_eq!(team(singles, 0), (inner[0], 232.0));
            assert_eq!(team(singles, 1), (408.0, inner[1]));
        }
        assert_eq!(cell(false, 2), (138.0, 232.0));
        assert_eq!(cell(false, 3), (506.0, 600.0));
    }

    /// "Hopeful" (a named rank) as tall in its capitals as "Lv 5", on the same baseline; a label wider than the room
    /// shrinks into it.
    #[test]
    fn ranks_one_size() {
        let room = [100.0, 142.0];
        let (_, lv) = rank(4, room, 100.0, 120.0);
        let (src, named) = rank(5, room, 100.0, 120.0);
        let cap = |r: usize, d: [f32; 4]| d[3] / RANK_ROWS * (RANK_INK[r][2] - RANK_INK[r][1]);
        assert!((cap(4, lv) - cap(5, named)).abs() < 1e-3, "{lv:?} {named:?}");
        assert!((lv[1] + 13.0 * lv[3] / RANK_ROWS - 120.0).abs() < 1e-3 && (named[1] + 11.0 * named[3] / RANK_ROWS - 120.0).abs() < 1e-3);
        assert_eq!(src, [0.0, 120.0, 35.0, RANK_ROWS]);
        for r in 0..RANK_INK.len() {
            let (_, d) = rank(r, room, 130.0, 120.0);
            assert!(d[0] >= room[0] && d[0] + d[2] <= room[1] + 1e-3, "{r}: {d:?}");
        }
    }
}
