//! Pills and rounded boxes (plates), drawn the one way that can't show a seam.
//!
//! A pill or box cut into pieces (two ends and a middle, nine slices) whose shared edges are computed apart can round
//! to either side of a pixel and leave a hairline of what's behind showing through. So every pill and box comes from
//! here, in one of two forms:
//!
//! - **Whole shapes** ([`pill_layers`], [`box_layers`]): each layer (rim, ring, fill) is one rounded quad, drawn by a
//!   renderer that rounds a quad's corners itself (the main menu's). One piece: nothing to split.
//! - **Overlapping pieces** ([`pill_pieces`], [`box_pieces`]) of our pill sheet (`menu_art::pill_layers`), for the
//!   renderers that only draw textured rectangles. Each end reaches [`OVERLAP`] units over the middle, its texture
//!   carrying on into the middle's straight columns, so whatever each piece's edges round to, the middle's pixels
//!   are covered. Only for opaque pills (a see-through one would show the overlap darker) at least `h + 1` wide.
//!
//! `pill_seams` in the tests renders both at many sizes, positions and window scales and fails on any seam; it also
//! fails if a screen draws pill pieces outside this module's callers.

use super::menu_art::BOX_Y;

/// How far (640×448 units) an end piece reaches over its neighbour: more than any rounding error in placing two
/// edges apart, little enough that the doubled soft edge it leaves isn't seen.
pub const OVERLAP: f32 = 0.5;

/// The pill's sheet: layer `i`'s stadium sits 40 px down per layer, 62×38 from (1, 1), inset 2 px per layer; its
/// ends are 19 px, its straight middle 24.
const PILL_CAP: f32 = 19.0;
const PILL_MID: f32 = 24.0;
const PILL_H: f32 = 38.0;
/// The boxes' sheet: 62×62 from (1, 1) under [`BOX_Y`], 64 apart, corners 16 px of which 15 are round.
const BOX_SIZE: f32 = 62.0;
const BOX_CORNER: f32 = 16.0;
const BOX_RADIUS: f32 = 15.0;
/// The box layers' bands: each 2 px of a 16 px corner in, reaching half a pixel under the next.
const BAND: f32 = 2.0;
const BAND_UNDER: f32 = 0.5;

/// A whole pill's layers (rim, ring, fill) over `[x, y, w, h]`: each layer's box, to be drawn as a stadium (corners
/// rounded to half its height), stacked in order. The ring and fill sit `h / 19` and `2h / 19` in, as on our sheet.
pub fn pill_layers([x, y, w, h]: [f32; 4]) -> [[f32; 4]; 3] {
    std::array::from_fn(|i| {
        let d = h * 2.0 * i as f32 / PILL_H;
        [x + d, y + d, (w - 2.0 * d).max(0.0), (h - 2.0 * d).max(0.0)]
    })
}

/// One layer of a whole rounded box: its box, corner radius, and band thickness (`None`: filled).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub rect: [f32; 4],
    pub radius: f32,
    pub width: Option<f32>,
}

/// A whole rounded box's layers over `[x, y, w, h]` with `c`-unit corners: the rim's band, the ring's band inside it
/// and the fill inside that, as on our sheet (each band alone, so a see-through fill shows no rim through it).
pub fn box_layers([x, y, w, h]: [f32; 4], c: f32) -> [Band; 3] {
    let k = c / BOX_CORNER;
    std::array::from_fn(|i| {
        let d = BAND * i as f32 * k;
        Band {
            rect: [x + d, y + d, (w - 2.0 * d).max(0.0), (h - 2.0 * d).max(0.0)],
            radius: ((BOX_RADIUS - BAND * i as f32) * k).max(0.0),
            width: (i < 2).then_some((BAND + BAND_UNDER) * k),
        }
    })
}

/// Pill layer `i` over `[x, y, w, h]` as three overlapping pieces of our pill sheet: (source, destination) for its
/// left end, middle and right end. The ends are `h / 2` wide (round at any height) plus [`OVERLAP`] over the middle.
pub fn pill_pieces(i: usize, [x, y, w, h]: [f32; 4]) -> [([f32; 4], [f32; 4]); 3] {
    let sy = 40.0 * i as f32 + 1.0;
    let e = (h / 2.0).min(w / 2.0);
    let mid = w - 2.0 * e;
    let ov = OVERLAP.min(mid / 2.0);
    // the ends' sheet px per unit, so the reach over the middle keeps the end's own scale
    let ext = if e > 0.0 { ov * PILL_CAP / e } else { 0.0 };
    [
        ([1.0, sy, PILL_CAP + ext, PILL_H], [x, y, e + ov, h]),
        ([1.0 + PILL_CAP, sy, PILL_MID, PILL_H], [x + e, y, mid, h]),
        ([1.0 + PILL_CAP + PILL_MID - ext, sy, PILL_CAP + ext, PILL_H], [x + w - e - ov, y, e + ov, h]),
    ]
}

/// Box layer `i` over `[x, y, w, h]` with `c`-unit corners as nine overlapping pieces of our pill sheet: (source,
/// destination) per slice, row by row. The outer rows and columns reach [`OVERLAP`] over the middle ones.
pub fn box_pieces(i: usize, [x, y, w, h]: [f32; 4], c: f32) -> [([f32; 4], [f32; 4]); 9] {
    let (u, v, s, m) = (1.0, BOX_Y + 64.0 * i as f32 + 1.0, BOX_CORNER, BOX_SIZE - 2.0 * BOX_CORNER);
    let k = if c > 0.0 { s / c } else { 0.0 };
    // one axis' three spans: (source start, source len, dest start, dest len)
    let axis = |a: f32, len: f32, src: f32| {
        let ov = OVERLAP.min((len - 2.0 * c) / 2.0).max(0.0);
        let ext = ov * k;
        [(src, s + ext, a, c + ov), (src + s, m, a + c, len - 2.0 * c), (src + s + m - ext, s + ext, a + len - c - ov, c + ov)]
    };
    let (cols, rows) = (axis(x, w, u), axis(y, h, v));
    std::array::from_fn(|n| {
        let ((su, sw, dx, dw), (sv, sh, dy, dh)) = (cols[n % 3], rows[n / 3]);
        ([su, sv, sw, sh], [dx, dy, dw, dh])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A coloured layer: its coverage at a point on the screen, in px.
    type Shape<'a> = Box<dyn Fn(f32, f32) -> f32 + 'a>;

    /// Window scales the menus and the match's boards are drawn at: physical px per 640×448 unit across, from a
    /// 640-wide window up to 4K, odd ones (an iPhone's 2532 and 2556, a 1366 laptop, a 1179-wide portrait view), each
    /// at Menu Size 0.75, 1 and 1.25.
    fn scales() -> Vec<f32> {
        let views = [640.0f32, 800.0, 1179.0, 1280.0, 1366.0, 1440.0, 1920.0, 2532.0, 2556.0, 2560.0, 3840.0];
        views.iter().flat_map(|v| [0.75, 1.0, 1.25].map(|k| v / 640.0 * k)).collect()
    }

    /// How the boards place a quad: percent of the view (x / 6.4), each edge rounded to a whole pixel from its own
    /// position (`widescreen::put_snapped`), with `jitter` px added to its far edge and taken off its near one, the
    /// worst a neighbour's float path could put it apart from its own.
    fn placed(a: f32, len: f32, s: f32, off: f32, jitter: f32) -> (i32, i32) {
        let p = 640.0 * s;
        let (start, len) = (a / 6.4, len / 6.4);
        let px = |e: f32| e / 100.0 * p + off;
        ((px(start) + jitter).round() as i32, (px(start + len) - jitter).round() as i32)
    }

    /// Inside a stadium-or-rounded box `[l, t, r, b]` with corner radius `rad` (clamped to half its shorter side).
    fn inside([l, t, r, b]: [f32; 4], rad: f32, x: f32, y: f32) -> bool {
        let rad = rad.min((r - l) / 2.0).min((b - t) / 2.0).max(0.0);
        if x < l || x > r || y < t || y > b {
            return false;
        }
        let (cx, cy) = (x.clamp(l + rad, r - rad), y.clamp(t + rad, b - rad));
        (x - cx).powi(2) + (y - cy).powi(2) <= rad * rad
    }

    /// Our pill sheet's layer `i` at sheet point (u, v).
    fn sheet_pill(i: usize, u: f32, v: f32) -> bool {
        let d = 2.0 * i as f32;
        let y = 40.0 * i as f32;
        inside([1.0 + d, y + 1.0 + d, 63.0 - d, y + 39.0 - d], 19.0 - d, u, v)
    }

    /// Our sheet's box layer `i` (its band, or the fill) at sheet point (u, v).
    fn sheet_box(i: usize, u: f32, v: f32) -> bool {
        let y = BOX_Y + 64.0 * i as f32;
        let rect = |d: f32| [1.0 + d, y + 1.0 + d, 63.0 - d, y + 63.0 - d];
        let d = BAND * i as f32;
        inside(rect(d), (BOX_RADIUS - d).max(1.0), u, v) && (i == 2 || !inside(rect(d + BAND + BAND_UNDER), (BOX_RADIUS - d - BAND - BAND_UNDER).max(1.0), u, v))
    }

    /// Textured pieces as a board draws them: each placed on whole pixels on its own, its texture mapped across what
    /// it covers. Coverage of a pixel, 4×4 samples.
    fn pieces_shape<'a>(pieces: Vec<([f32; 4], [f32; 4])>, sheet: impl Fn(f32, f32) -> bool + 'a, s: f32, off: f32, jitter: f32) -> Shape<'a> {
        let placed: Vec<_> = pieces.into_iter().filter(|(_, d)| d[2] > 0.0 && d[3] > 0.0).map(|(src, d)| (src, placed(d[0], d[2], s, off, jitter), placed(d[1], d[3], s, off, jitter))).collect();
        Box::new(move |px, py| {
            let (cx, cy) = (px.floor() as i32, py.floor() as i32);
            // each piece composited on its own: two over one pixel blend twice, as the GPU does
            let mut clear = 1.0;
            for ([su, sv, sw, sh], (l, r), (t, b)) in &placed {
                if cx < *l || cx >= *r || cy < *t || cy >= *b {
                    continue;
                }
                let mut hit = 0;
                for k in 0..16 {
                    let (fx, fy) = ((k % 4) as f32 * 0.25 + 0.125, (k / 4) as f32 * 0.25 + 0.125);
                    let u = su + (cx as f32 + fx - *l as f32) / (r - l) as f32 * sw;
                    let v = sv + (cy as f32 + fy - *t as f32) / (b - t) as f32 * sh;
                    hit += sheet(u, v) as i32;
                }
                clear *= 1.0 - hit as f32 / 16.0;
            }
            1.0 - clear
        })
    }

    /// A whole rounded quad (a band if `width`), placed on whole pixels like a piece, its curve sampled 4×4.
    fn whole_shape<'a>(b: Band, s: f32, off: f32) -> Shape<'a> {
        let [x, y, w, h] = b.rect;
        let ((l, r), (t, bt)) = (placed(x, w, s, off, 0.0), placed(y, h, s, off, 0.0));
        let rect = [l as f32, t as f32, r as f32, bt as f32];
        let (rad, band) = (b.radius * s, b.width.map(|w| w * s));
        Box::new(move |px, py| {
            let (cx, cy) = (px.floor(), py.floor());
            let mut hit = 0;
            for k in 0..16 {
                let (x, y) = (cx + (k % 4) as f32 * 0.25 + 0.125, cy + (k / 4) as f32 * 0.25 + 0.125);
                let hole = band.is_some_and(|d| inside([rect[0] + d, rect[1] + d, rect[2] - d, rect[3] - d], (rad - d).max(0.0), x, y));
                hit += (inside(rect, rad, x, y) && !hole) as i32;
            }
            hit as f32 / 16.0
        })
    }

    /// Layers in rim, ring, fill colours over a white page at each (x, y) in `px`: one entry per pixel.
    fn render(layers: &[Shape], px: impl Iterator<Item = (i32, i32)>) -> Vec<[f32; 3]> {
        let inks = [[0.05; 3], [0.85, 0.85, 0.85], [0.35, 0.4, 0.6]];
        px.map(|(cx, cy)| {
            let mut c = [1.0f32; 3];
            for (layer, ink) in layers.iter().zip(inks) {
                let a = layer(cx as f32 + 0.5, cy as f32 + 0.5);
                c = std::array::from_fn(|k| c[k] * (1.0 - a) + ink[k] * a);
            }
            c
        })
        .collect()
    }

    /// A line of pixels (a column, or a row) unlike both its neighbours while they agree: a seam. Its index and how far
    /// off it is.
    fn seam(lines: &[Vec<[f32; 3]>]) -> Option<(usize, f32)> {
        let d = |a: &Vec<[f32; 3]>, b: &Vec<[f32; 3]>| a.iter().zip(b).flat_map(|(p, q)| (0..3).map(move |k| (p[k] - q[k]).abs())).fold(0.0, f32::max);
        (1..lines.len().saturating_sub(1)).find_map(|k| {
            let (l, r) = (d(&lines[k], &lines[k - 1]), d(&lines[k], &lines[k + 1]));
            // 0.3: a gap shows the page through the rim or the fill (0.4 and more); a doubled soft edge is under 0.25
            (l > 0.3 && r > 0.3 && d(&lines[k - 1], &lines[k + 1]) < 0.3).then_some((k, l.min(r)))
        })
    }

    /// The pixel lines across a joint at `j` (units) along one axis: 9 lines round it, each sampled at 32 points
    /// spread over the shape's other axis `[a, b)` (px).
    fn across(layers: &[Shape], j: f32, s: f32, off: f32, (a, b): (i32, i32), columns: bool) -> Vec<Vec<[f32; 3]>> {
        let at = (j * s + off).round() as i32;
        (at - 4..at + 5)
            .map(|line| {
                let spread = (0..32).map(|k| a + (b - a) * k / 32);
                if columns { render(layers, spread.map(|o| (line, o))) } else { render(layers, spread.map(|o| (o, line))) }
            })
            .collect()
    }

    /// Pills (or boxes, `c`-unit corners) at fractional widths, heights and positions on every window scale in
    /// [`scales`] at three sub-pixel offsets, `n` sizes each: the first seam across any of their joints.
    fn first_seam(shape: impl Fn([f32; 4], f32, f32) -> Vec<Shape<'static>>, boxes: Option<f32>, n: usize) -> Option<String> {
        for s in scales() {
            for off in [0.0, 0.37, 0.5] {
                for h in [24.0f32, 26.5, 38.0] {
                    for k in 0..n {
                        let (x, w) = (37.0 + k as f32 * 1.37, h + 1.0 + k as f32 * 23.53);
                        let rect @ [_, y, _, hh] = [x, 101.0 + k as f32 * 0.29, w, if boxes.is_some() { h * 2.0 } else { h }];
                        let layers = shape(rect, s, off);
                        let span = |a: f32, len: f32| ((a * s + off) as i32, ((a + len) * s + off) as i32 + 1);
                        let c = boxes.unwrap_or(h / 2.0);
                        let mut joints = vec![(x + c, true), (x + w - c, true)];
                        if boxes.is_some() {
                            joints.extend([(y + c, false), (y + hh - c, false)]);
                        }
                        for (j, columns) in joints {
                            let lines = across(&layers, j, s, off, if columns { span(y, hh) } else { span(x, w) }, columns);
                            if let Some((i, by)) = seam(&lines) {
                                let kind = if columns { "column" } else { "row" };
                                return Some(format!("scale {s} offset {off} rect {rect:?}: {kind} {} off by {by}", (j * s + off).round() as i32 - 4 + i as i32));
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn textured(jitter: f32, overlap: bool) -> impl Fn([f32; 4], f32, f32) -> Vec<Shape<'static>> {
        move |rect, s, off| {
            (0..3)
                .map(|i| {
                    let mut p = pill_pieces(i, rect).to_vec();
                    if !overlap {
                        // the old cut: ends exactly h / 2, abutting the middle
                        let e = rect[3] / 2.0;
                        p[0].1[2] = e;
                        p[0].0[2] = PILL_CAP;
                        p[2].1[0] = rect[0] + rect[2] - e;
                        p[2].1[2] = e;
                        p[2].0 = [1.0 + PILL_CAP + PILL_MID, p[2].0[1], PILL_CAP, PILL_H];
                    }
                    pieces_shape(p, move |u, v| sheet_pill(i, u, v), s, off, jitter)
                })
                .collect()
        }
    }

    /// B798: the board's textured pills never seam, even with each edge's rounding pushed apart; the old abutting cut
    /// does (so the check can see one).
    #[test]
    fn pill_seams() {
        assert_eq!(first_seam(textured(1e-3, true), None, 16), None);
        assert!(first_seam(textured(1e-3, false), None, 8).is_some(), "the old abutting cut seams somewhere");
    }

    /// B798: the board's textured boxes (nine overlapping slices) never seam, rounding pushed apart.
    #[test]
    fn box_seams() {
        let boxes = |rect: [f32; 4], s, off| (0..3).map(|i| pieces_shape(box_pieces(i, rect, 14.0).to_vec(), move |u, v| sheet_box(i, u, v), s, off, 1e-3)).collect();
        assert_eq!(first_seam(boxes, Some(14.0), 4), None);
    }

    /// B798: whole pills and boxes (the menus' rounded quads) at every size and scale show no seam either.
    #[test]
    fn whole_seams() {
        let pills = |rect, s, off| pill_layers(rect).map(|r| whole_shape(Band { rect: r, radius: r[3] / 2.0, width: None }, s, off)).into_iter().collect();
        assert_eq!(first_seam(pills, None, 16), None);
        let boxes = |rect, s, off| box_layers(rect, 14.0).map(|b| whole_shape(b, s, off)).into_iter().collect();
        assert_eq!(first_seam(boxes, Some(14.0), 4), None);
    }

    /// The pieces cover their box: the ends `h / 2` (plus the overlap) and round at any height, the middle between
    /// them; the ends' textures keep their own scale into the middle's straight columns.
    #[test]
    fn pieces_cover_their_box() {
        let q = pill_pieces(2, [10.0, 20.0, 100.0, 30.0]);
        assert_eq!(q.map(|(_, d)| d), [[10.0, 20.0, 15.5, 30.0], [25.0, 20.0, 70.0, 30.0], [94.5, 20.0, 15.5, 30.0]]);
        for (src, dst) in [q[0], q[2]] {
            assert!((src[2] / dst[2] - PILL_CAP / 15.0).abs() < 1e-5);
            assert!(src[0] >= 1.0 && src[0] + src[2] <= 63.0);
        }
        let b = box_pieces(1, [0.0, 0.0, 200.0, 100.0], 12.0);
        assert_eq!(b[8].1, [187.5, 87.5, 12.5, 12.5]);
        assert_eq!(b[4].1, [12.0, 12.0, 176.0, 76.0]);
        assert!(b.iter().all(|(s, _)| s[1] >= BOX_Y + 64.0 && s[1] + s[3] <= BOX_Y + 128.0));
        // a pill exactly as wide as tall has no middle to reach over
        assert_eq!(pill_pieces(0, [0.0, 0.0, 20.0, 20.0])[0].1, [0.0, 0.0, 10.0, 20.0]);
    }

    /// The source files that draw pills: (path from the workspace's crates, text).
    fn sources() -> Vec<(String, String)> {
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut out = Vec::new();
        let mut dirs = vec![crates.join("hst/src/play"), crates.join("hst-play/src/play"), crates.join("hst-play/src/play.rs")];
        while let Some(p) = dirs.pop() {
            if p.is_dir() {
                dirs.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
            } else if p.extension().is_some_and(|e| e == "rs") {
                let name = p.strip_prefix(&crates).unwrap().to_string_lossy().replace('\\', "/");
                out.push((name, std::fs::read_to_string(&p).unwrap()));
            }
        }
        out
    }

    /// B798: pill and box pieces come only from this module, and only the boards that draw them opaque take them;
    /// the menus (`main_menu`) draw whole rounded quads, never the pill sheet. A new screen wanting a pill uses
    /// `Draw::pill_at` / `Draw::box3` / `Draw::disc` in the menus, or joins `TEXTURED` here if it can only draw
    /// textured rectangles and its pills are opaque.
    #[test]
    fn pills_only_from_here() {
        const TEXTURED: [&str; 4] = ["hst/src/play/menu.rs", "hst-play/src/play/match_stats/next.rs", "hst-play/src/play/match_stats/ceremony.rs", "hst-play/src/play/panel.rs"];
        let srcs = sources();
        assert!(srcs.len() > 50, "found the play sources");
        let mut bad = Vec::new();
        for (name, text) in &srcs {
            if name.ends_with("/pill.rs") {
                continue;
            }
            for (n, line) in text.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                let pieces = code.contains("pill_pieces(") || code.contains("box_pieces(");
                if pieces && !TEXTURED.contains(&name.as_str()) {
                    bad.push(format!("{name}:{}: pill pieces outside the boards that may draw them", n + 1));
                }
                // the sheet's pill and box cut by hand
                if code.contains("pill_quads") || code.contains("box_quads") || code.contains("pill_slices") {
                    bad.push(format!("{name}:{}: a pill cut outside pill.rs", n + 1));
                }
                // the menus: the pill sheet only as the texture behind `Tex::Pill`, never drawn from
                let menu = name.starts_with("hst/src/play/main_menu");
                if menu && code.contains("Tex::Pill") && !code.contains("=>") {
                    bad.push(format!("{name}:{}: the menus draw pills as whole rounded quads (Draw::pill_at)", n + 1));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
