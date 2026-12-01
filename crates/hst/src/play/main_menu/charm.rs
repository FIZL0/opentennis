//! Concept (menu-charm): two rough main menus with more personality, drawn instead of `home::layout` when
//! `HST_MAIN_STYLE` is `a` or `b`. Input is unchanged (up / down walk `main_rows`, ✕ opens the row): only the picture.
//!
//! A, "Original spirit": the original's park diorama in our art. Sky, drifting clouds, a lawn and a stone ring;
//! each mode a booth on the ring with a character mascot bobbing on its roof, the chosen one at the front and big;
//! its name in large outlined letters; a ticker of tips along the foot; the yellow Main Menu tab top left.
//!
//! B, "Clubhouse" (the golf games / Get a Grip): a court photo behind, big colour tiles with a word each, a bouncing
//! ball beside the chosen one, characters peeking over the tiles' top, and a player card on the right.

use super::home::Row;
use super::{Anchor, Draw, GRID, Menu, Tex, Text, Who, WHITE};

pub(super) fn style() -> Option<char> {
    std::env::var("HST_MAIN_STYLE").ok().and_then(|s| s.chars().next()).filter(|c| matches!(c, 'a' | 'b'))
}

const INK: [f32; 3] = [15.0; 3];
const GOLD: [f32; 3] = [128.0, 112.0, 30.0];

fn name(r: Row) -> &'static str {
    match r {
        Row::Continue => "Continue",
        Row::Rematch => "Rematch",
        Row::Local => "Play",
        Row::Gauntlet => "Gauntlet",
        Row::Challenge => "Challenge",
        Row::Online => "Online",
        Row::Mods => "Mods",
        Row::Settings => "Settings",
        Row::Extras => "Extras",
        Row::ModUpdates => "Update mods",
        Row::Update => "Update",
        Row::Quit => "Quit",
    }
}

fn tagline(r: Row) -> &'static str {
    match r {
        Row::Continue => "Pick the saved match up where you left it",
        Row::Rematch => "Same players, same court: one more time",
        Row::Local => "Singles, doubles or a cup with friends",
        Row::Gauntlet => "One loss ends the run. How high can you climb?",
        Row::Challenge => "Beat the classes, unlock players and courts",
        Row::Online => "Find a match over the internet",
        Row::Mods => "New players, courts and looks",
        Row::Settings => "Display, sound, controls",
        Row::Extras => "Credits and support",
        Row::ModUpdates | Row::Update => "Something new is ready",
        Row::Quit => "See you on the court",
    }
}

fn hue(r: Row) -> [f32; 3] {
    match r {
        Row::Continue | Row::Rematch => [70.0, 100.0, 125.0],
        Row::Local => [125.0, 70.0, 45.0],
        Row::Gauntlet => [110.0, 45.0, 60.0],
        Row::Challenge => [60.0, 100.0, 50.0],
        Row::Online => [50.0, 80.0, 120.0],
        Row::Mods => [100.0, 60.0, 115.0],
        Row::Settings => [80.0, 80.0, 90.0],
        _ => [110.0, 95.0, 40.0],
    }
}

/// The mascot for a row: a stock character each (their face icon).
fn mascot(i: usize) -> Who {
    Who::Disc(GRID[(i * 3 + 1) % GRID.len()].0)
}

const TIPS: &str = "Hold the button longer for a harder shot   -   Lobs show a yellow marker where they land   -   \
Challenge losses make the next try easier   -   Doubles: your partner covers the other half   -   \
Press Select on the character select to swap hands   -   ";

pub(super) fn layout(d: &mut Draw, m: &Menu, _text: &Text, style: char) {
    let rows: Vec<Row> = m.main_rows();
    let sel = m.sel.min(rows.len() - 1);
    let e = m.grid.extra;
    let t = d.clock;
    if style == 'a' { park(d, &rows, sel, e, t) } else { clubhouse(d, m, &rows, sel, e, t) }
    // the tab, top left (the original's yellow Main Menu)
    d.anchor = Anchor::Centre;
    let x = -e + 14.0;
    d.pill_at([x, 10.0, 150.0, 34.0], [INK, WHITE, [128.0, 110.0, 20.0]], 128.0);
    d.label("Main Menu", x + 75.0, 16.0, 22.0, 130.0, INK);
}

fn sky(d: &mut Draw, top: [f32; 3], low: [f32; 3], to: f32) {
    let n = 12;
    for k in 0..n {
        let f = k as f32 / (n - 1) as f32;
        let c = [0, 1, 2].map(|i| top[i] + (low[i] - top[i]) * f);
        d.q(Tex::Solid, [0.0; 4], [0.0, to * k as f32 / n as f32, 640.0, to / n as f32 + 1.0], c, 128.0);
    }
}

fn cloud(d: &mut Draw, x: f32, y: f32, s: f32) {
    let white = [128.0, 128.0, 128.0];
    for (dx, dy, w, h) in [(0.0, 8.0, 70.0, 22.0), (14.0, 0.0, 34.0, 26.0), (36.0, 3.0, 30.0, 22.0)] {
        d.pill_at([x + dx * s, y + dy * s, w * s, h * s], [white, white, white], 110.0);
    }
}

fn park(d: &mut Draw, rows: &[Row], sel: usize, e: f32, t: f32) {
    d.anchor = Anchor::Span;
    sky(d, [40.0, 80.0, 125.0], [100.0, 120.0, 128.0], 200.0);
    // the lawn, darker towards us
    for k in 0..12 {
        let f = k as f32 / 11.0;
        d.q(Tex::Solid, [0.0; 4], [0.0, 190.0 + 22.0 * k as f32, 640.0, 23.0], [50.0 - 20.0 * f, 95.0 - 30.0 * f, 40.0 - 15.0 * f], 128.0);
    }
    d.anchor = Anchor::Centre;
    let (l, r) = (-e, 640.0 + e);
    // clouds drifting right
    for (k, (y, s)) in [(36.0, 1.0), (70.0, 0.7), (24.0, 0.8), (90.0, 1.2)].into_iter().enumerate() {
        let span = r - l + 140.0;
        let x = l - 120.0 + (k as f32 * span / 4.0 + t * (8.0 + 3.0 * k as f32)) % span;
        cloud(d, x, y, s);
    }
    // far trees on the horizon
    let mut x = l;
    let mut k = 0;
    while x < r {
        let h = 26.0 + 10.0 * ((k * 7 % 5) as f32);
        d.pill_at([x, 192.0 - h, 34.0, h + 12.0], [[20.0, 45.0, 20.0], [30.0, 60.0, 28.0], [34.0, 72.0 + (k % 3) as f32 * 6.0, 30.0]], 128.0);
        x += 26.0;
        k += 1;
    }
    // the stone ring (an ellipse of pebbles) and the fountain in the middle
    let (cx, cy, rx, ry) = (320.0, 262.0, 250.0 + e * 0.5, 84.0);
    for k in 0..64 {
        let a = k as f32 / 64.0 * std::f32::consts::TAU;
        let (px, py) = (cx + rx * a.cos(), cy + ry * a.sin());
        let s = 16.0 + 8.0 * (a.sin() + 1.0) / 2.0;
        d.pill_at([px - s, py - s * 0.35, s * 2.0, s * 0.7], [[60.0, 55.0, 50.0], [110.0, 104.0, 96.0], [96.0, 90.0, 82.0]], 128.0);
    }
    d.pill_at([cx - 54.0, cy - 22.0, 108.0, 40.0], [INK, [100.0; 3], [70.0, 100.0, 120.0]], 128.0);
    for j in 0..5 {
        // the fountain's spray rises and falls
        let up = ((t * 3.0 + j as f32 * 1.3).sin() + 1.0) * 6.0;
        d.pill_at([cx - 22.0 + 10.0 * j as f32, cy - 40.0 - up, 6.0, 26.0 + up], [[90.0, 110.0, 128.0]; 3], 100.0);
    }
    // the booths round the ring, the chosen one at the front (bottom), the rest by depth
    let shown: Vec<(usize, Row)> = rows.iter().copied().enumerate().filter(|(_, r)| *r != Row::Quit).collect();
    let n = shown.len().max(1);
    let front = shown.iter().position(|(i, _)| *i == sel).unwrap_or(0);
    let mut booths: Vec<(f32, f32, f32, usize, Row, bool)> = shown
        .iter()
        .enumerate()
        .map(|(k, &(i, row))| {
            let a = std::f32::consts::FRAC_PI_2 + (k as f32 - front as f32) / n as f32 * std::f32::consts::TAU;
            (cx + rx * a.cos(), cy + ry * a.sin(), (a.sin() + 1.0) / 2.0, i, row, i == sel)
        })
        .collect();
    booths.sort_by(|a, b| a.2.total_cmp(&b.2));
    for (bx, by, depth, i, row, on) in booths {
        let s = 0.55 + 0.6 * depth;
        let (w, h) = (96.0 * s, 54.0 * s);
        let c = hue(row);
        let dim = 0.6 + 0.4 * depth;
        let c = c.map(|v| v * dim);
        // the booth: a striped roof over a counter
        d.pill_at([bx - w / 2.0, by - h, w, h], [INK, WHITE, c], 128.0);
        d.pill_at([bx - w * 0.6, by - h - 14.0 * s, w * 1.2, 20.0 * s], [INK, WHITE, if on { GOLD } else { [120.0 * dim; 3] }], 128.0);
        // its mascot bobbing on the roof (the chosen one hops)
        let hop = if on { ((t * 6.0).sin().abs()) * 10.0 } else { (t * 2.0 + i as f32).sin() * 2.0 };
        let fs = 40.0 * s;
        d.q(Tex::Icon(mascot(i)), [0.0, 0.0, 64.0, 64.0], [bx - fs / 2.0, by - h - 12.0 * s - fs - hop, fs, fs], WHITE, 128.0 * dim.min(1.0));
        d.label(name(row), bx, by - h * 0.62, 18.0 * s, w - 10.0, WHITE);
    }
    // the chosen mode's name, big and outlined, and its line
    let row = rows[sel];
    let pulse = 1.0 + 0.04 * (t * 4.0).sin();
    d.outlined(|d| d.centred(name(row), 320.0, 54.0 - 4.0 * pulse, 44.0 * pulse, GOLD));
    d.outlined(|d| d.centred(tagline(row), 320.0, 104.0, 16.0, WHITE));
    ticker(d, e, t);
}

fn ticker(d: &mut Draw, e: f32, t: f32) {
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 378.0, 640.0, 24.0], [20.0, 25.0, 45.0], 120.0);
    d.q(Tex::Solid, [0.0; 4], [0.0, 378.0, 640.0, 2.0], GOLD, 128.0);
    d.anchor = Anchor::Centre;
    let w = d.width(TIPS, 14.0);
    let x0 = -e - (t * 40.0) % w;
    for k in 0..3 {
        d.text(TIPS, x0 + w * k as f32, 383.0, 14.0, WHITE);
    }
}

fn clubhouse(d: &mut Draw, m: &Menu, rows: &[Row], sel: usize, e: f32, t: f32) {
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], INK, 128.0);
    d.anchor = Anchor::Centre;
    // a court photo, slowly panning, under a warm wash
    let pan = (t * 0.15).sin() * 20.0;
    super::court_picture(d, m, 3, [-e - 40.0 + pan, 0.0, 640.0 + 2.0 * e + 80.0, 448.0]);
    d.anchor = Anchor::Span;
    sky(d, [125.0, 80.0, 30.0], [40.0, 30.0, 60.0], 448.0);
    d.out.iter_mut().rev().take(12).for_each(|q| q.alpha = 80.0);
    d.anchor = Anchor::Centre;
    // the tiles: two columns, the chosen one bigger with a gold rim
    let shown: Vec<(usize, Row)> = rows.iter().copied().enumerate().filter(|(_, r)| *r != Row::Quit).collect();
    let (x0, y0) = (-e * 0.6 + 40.0, 74.0);
    let (tw, th, gap) = (180.0, 58.0, 12.0);
    for (k, &(i, row)) in shown.iter().enumerate() {
        let (col, line) = (k % 2, k / 2);
        let on = i == sel;
        let grow = if on { 8.0 } else { 0.0 };
        let [x, y] = [x0 + col as f32 * (tw + gap) - grow / 2.0, y0 + line as f32 * (th + gap) - grow / 2.0];
        let (w, h) = (tw + grow, th + grow);
        if on {
            d.pill_at([x - 6.0, y - 6.0, w + 12.0, h + 12.0], [GOLD, GOLD, GOLD], 90.0);
        }
        d.box3([x, y, w, h], 14.0, [Some(INK), Some(if on { GOLD } else { WHITE }), Some(hue(row))], 128.0);
        // the mode's mascot peeking over the tile's top edge
        let fs = if on { 46.0 } else { 34.0 };
        let peek = if on { (t * 5.0).sin().abs() * 6.0 } else { 0.0 };
        d.q(Tex::Icon(mascot(i)), [0.0, 0.0, 64.0, 64.0], [x + w - fs - 8.0, y - fs * 0.45 - peek, fs, fs], WHITE, 128.0);
        d.outlined(|d| d.text(name(row), x + 14.0, y + 12.0, if on { 26.0 } else { 22.0 }, WHITE));
        super::home::fit_text(d, tagline(row), x + 14.0, y + h - 22.0, 11.0, w - 24.0, [118.0; 3]);
        if on {
            // a tennis ball bouncing beside it
            let b = (t * 4.0).sin().abs() * 18.0;
            let ball = [96.0, 120.0, 30.0];
            d.pill_at([x - 34.0, y + h / 2.0 - 4.0 - b, 22.0, 22.0], [INK, ball, ball], 128.0);
            d.q(Tex::Solid, [0.0; 4], [x - 31.0, y + h / 2.0 + 20.0, 16.0 - b * 0.3, 3.0], INK, 70.0);
        }
    }
    // the player card: who you played last, a big face, a line of record
    let (cx, cw) = (640.0 + e - 220.0, 196.0);
    d.box3([cx, 70.0, cw, 254.0], 16.0, [Some(INK), Some(WHITE), Some([110.0, 104.0, 92.0])], 128.0);
    d.q(Tex::Solid, [0.0; 4], [cx + 8.0, 78.0, cw - 16.0, 28.0], [40.0, 60.0, 100.0], 128.0);
    d.label("PLAYER CARD", cx + cw / 2.0, 83.0, 18.0, cw - 24.0, WHITE);
    let who = m.pick(0).0;
    let bob = (t * 1.6).sin() * 3.0;
    d.box3([cx + 38.0, 114.0, cw - 76.0, cw - 76.0], 12.0, [Some(INK), Some(WHITE), Some([90.0, 110.0, 128.0])], 128.0);
    d.q(Tex::Icon(who), [0.0, 0.0, 64.0, 64.0], [cx + 44.0, 120.0 + bob, cw - 88.0, cw - 88.0], WHITE, 128.0);
    let lines = ["Class: Beginner", "Challenge: 3 of 40", "Gauntlet best: rung 4"];
    for (k, l) in lines.iter().enumerate() {
        d.text(l, cx + 16.0, 248.0 + 22.0 * k as f32, 15.0, INK);
    }
    // the chosen mode's line in a speech bubble from the card
    let row = rows[sel];
    d.box3([cx - 10.0, 332.0, cw + 20.0, 34.0], 12.0, [Some(INK), Some(WHITE), Some(WHITE)], 128.0);
    super::home::fit_text(d, tagline(row), cx, 342.0, 13.0, cw, INK);
    ticker(d, e, t);
}
