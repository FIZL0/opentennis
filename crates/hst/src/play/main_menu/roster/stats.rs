//! The grade letters and the stats meters.

#[allow(unused_imports)]
use super::*;

/// The five grades as meters in `[x, y, w, h]` (rows at most [`METER_ROW`] tall): each its name (Serve … Footwork, else
/// Serv … Foot where the full ones don't fit), six steps F→A filled in the grade's colour (S: all six white-gold,
/// glowing) and its letter; empty steps and "?" for a hidden pick. `row`: the most row height (menu px); the words,
/// steps and letters grow with it. F154b: the select's own rows (up to [`METER_ROW`]) are tight: the words nearly fill
/// them, so they stay readable.
pub(super) fn meters(d: &mut Draw, grades: Option<[u8; 5]>, [x, y, w, h]: [f32; 4], row: f32) {
    const FULL: [&str; 5] = ["Serve", "Stroke", "Volley", "Impact", "Footwork"];
    const SHORT: [&str; 5] = ["Serv", "Strk", "Vol", "Imp", "Foot"];
    const COLOURS: [u32; 6] = GRADE_COLOURS;
    let rh = (h / 5.0).min(row * PY);
    let (tight, over) = (row <= METER_ROW, row - ROOMY_ROW);
    let ls = if tight { (rh * 0.86).min(12.0 * PY) } else { (rh * 0.66).min((13.0 + over * 0.25) * PY) };
    let widest = |l: &[&str; 5], d: &Draw| l.iter().map(|l| d.width(l, ls)).fold(1.0, f32::max);
    // the full names while they leave the bar at least 45% of the row; bigger rows (the stats) keep them, smaller
    let labels = if !tight || widest(&FULL, d) <= w * 0.32 { FULL } else { SHORT };
    let lw = widest(&labels, d).min(w * 0.32);
    let size = ls * (lw / widest(&labels, d)).min(1.0);
    let lt = if tight { rh } else { rh.min((ROOMY_ROW + over * 0.5) * PY) } * PX / PY;
    let gap = 5.0 * PX;
    let (bx, bw) = (x + lw + gap, w - lw - lt - 2.0 * gap);
    let (step_gap, bh) = (2.0 * PX, if tight { rh * 0.46 } else { (rh * 0.38).clamp(3.0 * PY, (8.0 + over * 0.15) * PY) });
    let sw = (bw - 5.0 * step_gap) / 6.0;
    let empty = hex(0xe4e0ea);
    for (k, label) in labels.into_iter().enumerate() {
        let ry = y + rh * k as f32;
        d.text(label, x, ry + (rh - size) / 2.0, size, hex(look::INK));
        let g = grades.map(|g| g[k]);
        let by = ry + (rh - bh) / 2.0;
        if g.is_some_and(|g| g > 5) {
            rounded(d, [bx - 2.0 * PX, by - 2.0 * PY, bw + 4.0 * PX, bh + 4.0 * PY], bh / 2.0 + 2.0, hex(S_GLOW), 70.0);
        }
        for i in 0..6u8 {
            let c = match g {
                Some(6..) => hex(S_GOLD),
                Some(g) if i <= g => hex(COLOURS[g as usize]),
                _ => empty,
            };
            rounded(d, [bx + (sw + step_gap) * i as f32, by, sw, bh], bh / 2.0, c, 128.0);
        }
        let cell = [x + w - lt, ry, lt, rh];
        match g {
            Some(g) => letter(d, g, cell),
            // the sheet's "?" tile, past the letters and the sparkle
            None => letter(d, 8, cell),
        }
    }
}

/// The meters' steps' colours by grade, F E D C B A (S: [`S_GOLD`] on every step, [`S_GLOW`] round them); F105b's
/// handicap sheet fills its steppers alike.
pub(in crate::play::main_menu) const GRADE_COLOURS: [u32; 6] = [0x909090, 0x8c3cd2, 0x2072e2, 0x2fae24, 0xe3262c, 0xff9d00];
pub(in crate::play::main_menu) const S_GOLD: u32 = 0xf2d47e;
pub(in crate::play::main_menu) const S_GLOW: u32 = 0xffe7a0;

/// The meters' most row height (menu px): past it a big window leaves the room under them.
pub(super) const METER_ROW: f32 = 15.0;

/// The row height (menu px) the words, steps and letters of taller rows ([`STATS_ROW`]) grow from.
const ROOMY_ROW: f32 = 19.0;

/// Our own grade letters (`tools/grade_tiles.py`): 64-px cells F E D C B A S, then S's sparkle.
pub(super) const GRADES_PNG: &[u8] = include_bytes!("../../../../assets/grades.png");

/// The grade letters' image (`Tex::Grades`).
#[derive(Resource)]
pub(in crate::play::main_menu) struct GradeArt(pub Handle<Image>);

pub(in crate::play::main_menu) fn load_grades(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let Ok(i) = Image::from_buffer(GRADES_PNG, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), bevy::asset::RenderAssetUsages::RENDER_WORLD) else { return };
    commands.insert_resource(GradeArt(images.add(i)));
}

/// Grade `g`'s letter (0 F … 5 A, 6 S) as a square centred in `[x, y, w, h]`; S twinkles, three sparkles round it
/// growing and fading in turn.
pub(in crate::play::main_menu) fn letter(d: &mut Draw, g: u8, [x, y, w, h]: [f32; 4]) {
    let c = h.min(w * PY / PX);
    let cw = c * PX / PY;
    let (cx, cy) = (x + (w - cw) / 2.0, y + (h - c) / 2.0);
    d.q(Tex::Grades, [64.0 * f32::from(if g == 8 { 8 } else { g.min(6) }), 0.0, 64.0, 64.0], [cx, cy, cw, c], WHITE, 128.0);
    if (6..8).contains(&g) {
        for (k, [sx, sy, size]) in [[0.88, 0.1, 0.42], [0.08, 0.45, 0.3], [0.86, 0.88, 0.28]].into_iter().enumerate() {
            let a = ((d.clock / 1.8 + k as f32 / 3.0).fract() * std::f32::consts::TAU).sin().max(0.0);
            let s = size * c * (0.4 + 0.6 * a);
            d.q(Tex::Grades, [448.0, 0.0, 64.0, 64.0], [cx + sx * cw - s * PX / PY / 2.0, cy + sy * c - s / 2.0, s * PX / PY, s], WHITE, 128.0 * a);
        }
    }
}

/// The stats in `[x, y, w, h]`: the grades as [`meters`] (rows up to [`STATS_ROW`] tall, centred), "?" for a hidden
/// pick. Browse mods' detail panel and the locked-in card show the same.
pub(in crate::play::main_menu) fn stats(d: &mut Draw, grades: Option<[u8; 5]>, [x, y, w, h]: [f32; 4]) {
    let rh = (h / 5.0).min(STATS_ROW * PY);
    meters(d, grades, [x, y + (h - 5.0 * rh) / 2.0, w, 5.0 * rh], STATS_ROW);
}

/// The stats' most row height (menu px).
pub(super) const STATS_ROW: f32 = 34.0;
