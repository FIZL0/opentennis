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
/// How much of a cell's height a label's ink (its outline's descenders too) takes.
const RANK_ROWS: f32 = 16.0;

/// F134b: the header's room for player `p`'s tag and rank beside the face (from, to; 640 px): from just past the
/// face's ring to the column's inner end (singles' wide columns give the words the whole rest of it).
pub(super) fn tag_room(singles: bool, p: usize) -> [f32; 2] {
    let (x, w) = head(singles, p);
    let (x, w) = (x as f32, w as f32);
    if p & 1 == 0 { [x + TAG_FACE, x + w - TAG_END] } else { [x + TAG_END, x + w - TAG_FACE] }
}
/// The tag room's ends: past the face's ring (in 3, 38 wide, and a gap), and in from the column's other end.
const TAG_FACE: f32 = 45.0;
const TAG_END: f32 = 4.0;

/// F134b: `size` (its own aspect) `h` tall, shrunk to fit `room` (from, to) if wider, centred across it, its middle at
/// `y`: the header's tag and handicap mark.
pub(super) fn centred(room: [f32; 2], y: f32, [w, h0]: [f32; 2], h: f32) -> [f32; 4] {
    let k = (h / h0).min((room[1] - room[0]) / w);
    let (w, h) = (w * k, h0 * k);
    [(room[0] + room[1] - w) / 2.0, y - h / 2.0, w, h]
}

/// F134b: rank label `r` with its capitals `cap` tall, shrunk only to fit `room` (from, to), centred across it, its
/// baseline at `baseline`: its sheet part and its rect.
pub(super) fn rank_label(r: usize, room: [f32; 2], cap: f32, baseline: f32) -> ([f32; 4], [f32; 4]) {
    let [ink, top, base] = RANK_INK[r.min(RANK_INK.len() - 1)];
    let k = (cap / (base - top)).min((room[1] - room[0]) / ink);
    let (w, h) = (ink * k, RANK_ROWS * k);
    ([0.0, r as f32 * 24.0, ink, RANK_ROWS], [(room[0] + room[1] - w) / 2.0, baseline - base * k, w, h])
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

    /// F134b: the tag room clear of the face's ring and inside the column; a rank label at the asked capitals'
    /// height when it fits, centred, shrunk into a narrow room.
    #[test]
    fn tag_room_and_rank_label() {
        for singles in [true, false] {
            for p in 0..if singles { 2 } else { 4 } {
                let (x, w) = head(singles, p);
                let [a, b] = tag_room(singles, p);
                assert!(a >= x as f32 + 41.0 && b <= (x + w) as f32 || a >= x as f32 && b <= (x + w) as f32 - 41.0, "{singles} {p}");
                assert!(b - a >= 46.0);
            }
        }
        let room = tag_room(true, 0);
        let (_, d) = rank_label(5, room, 10.0, 114.0);
        assert!((d[3] / RANK_ROWS * (RANK_INK[5][2] - RANK_INK[5][1]) - 10.0).abs() < 1e-3, "{d:?}");
        assert!((d[0] + d[2] / 2.0 - (room[0] + room[1]) / 2.0).abs() < 1e-3);
        let (_, d) = rank_label(5, [100.0, 130.0], 10.0, 114.0);
        assert!(d[0] >= 100.0 - 1e-3 && d[0] + d[2] <= 130.0 + 1e-3, "{d:?}");
        assert_eq!(centred([100.0, 200.0], 50.0, [40.0, 20.0], 24.0), [126.0, 38.0, 48.0, 24.0]);
        let c = centred([100.0, 120.0], 50.0, [40.0, 20.0], 24.0);
        assert!(c[0] == 100.0 && c[2] == 20.0 && c[3] == 10.0);
    }
}
