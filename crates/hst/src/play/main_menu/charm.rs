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
    // fine steps: 12 showed bands
    let n = 96;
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

/// The hour the Clubhouse's sky follows: `HST_CLUB_HOUR` (for shots), else the clock's.
// ponytail: UTC hour, no time zone crate; a local hour needs the platform's offset
fn hour() -> f32 {
    std::env::var("HST_CLUB_HOUR").ok().and_then(|h| h.parse().ok()).unwrap_or_else(|| {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        (secs % 86_400) as f32 / 3600.0
    })
}

/// Sky top, sky low and the wash's strength for the hour: morning blue, midday bright, sunset orange, night navy.
fn time_of_day(h: f32) -> ([f32; 3], [f32; 3], f32, &'static str) {
    match h as u32 {
        5..=10 => ([60.0, 95.0, 128.0], [120.0, 115.0, 90.0], 60.0, "Good morning!"),
        11..=16 => ([50.0, 90.0, 128.0], [110.0, 125.0, 128.0], 40.0, "Lovely day for it!"),
        17..=19 => ([125.0, 75.0, 30.0], [60.0, 30.0, 70.0], 75.0, "One more before dark?"),
        _ => ([10.0, 15.0, 40.0], [40.0, 30.0, 70.0], 90.0, "Night match under the lights!"),
    }
}

/// What the chosen tile's mascot says.
fn greeting(r: Row) -> &'static str {
    match r {
        Row::Local => "Let's play!",
        Row::Challenge => "Think you can beat me?",
        Row::Gauntlet => "How far can you go?",
        Row::Online => "Someone's waiting!",
        Row::Mods => "New faces in town!",
        Row::Settings => "Tweak away!",
        Row::Continue => "Where were we?",
        Row::Rematch => "Again? You're on!",
        _ => "Hi there!",
    }
}

fn clubhouse(d: &mut Draw, m: &Menu, rows: &[Row], sel: usize, e: f32, t: f32) {
    let (top, low, wash, hello) = time_of_day(hour());
    // the hour's sky, opaque (a see-through gradient showed its strips), then the disc's court photo (568x256: soft at
    // 1080p) over it, slowly panning, as a few offset see-through taps: a depth-of-field backdrop tinted by the sky
    // instead of a blurry picture (the splash's trick); HST_CLUB_RAW=1 shows the photo as it is
    d.anchor = Anchor::Span;
    sky(d, top, low, 448.0);
    d.anchor = Anchor::Centre;
    let pan = (t * 0.15).sin() * 20.0;
    let rect = [-e - 40.0 + pan, 0.0, 640.0 + 2.0 * e + 80.0, 448.0];
    if std::env::var("HST_CLUB_RAW").is_ok() {
        super::court_picture(d, m, 3, rect);
    } else {
        let taps = [[0.0, 0.0], [5.0, 0.0], [-5.0, 0.0], [0.0, 5.0], [0.0, -5.0]];
        for (j, [dx, dy]) in taps.into_iter().enumerate() {
            let n = d.out.len();
            super::court_picture(d, m, 3, [rect[0] + dx, rect[1] + dy, rect[2], rect[3]]);
            d.out[n..].iter_mut().for_each(|q| q.alpha = (128.0 - wash) / (j + 1) as f32);
        }
    }

    // the tiles: two columns, the chosen one bigger with a gold rim
    let shown: Vec<(usize, Row)> = rows.iter().copied().enumerate().filter(|(_, r)| *r != Row::Quit).collect();
    let (x0, y0) = (-e * 0.7 + 14.0, 100.0);
    let (tw, th, gap) = (170.0, 60.0, 10.0);
    let mut chosen = None;
    for (k, &(i, row)) in shown.iter().enumerate() {
        let (col, line) = (k % 2, k / 2);
        let on = i == sel;
        let grow = if on { 8.0 } else { 0.0 };
        let [x, y] = [x0 + col as f32 * (tw + gap) - grow / 2.0, y0 + line as f32 * (th + gap) - grow / 2.0];
        let (w, h) = (tw + grow, th + grow);
        if on {
            d.pill_at([x - 6.0, y - 6.0, w + 12.0, h + 12.0], [GOLD, GOLD, GOLD], 70.0 + 30.0 * (t * 3.0).sin().abs());
        }
        d.box3([x, y, w, h], 14.0, [Some(INK), Some(if on { GOLD } else { WHITE }), Some(hue(row))], 128.0);
        d.outlined(|d| d.text(name(row), x + 12.0, y + 8.0, if on { 24.0 } else { 21.0 }, WHITE));
        // the line wraps to two under the name, clear of the mascot
        super::home::para(d, tagline(row), x + 12.0, y + h - 30.0, w - 24.0, 9.5, 2, [122.0; 3]);
        // the mode's mascot peeking over the tile's top right; the chosen one pops up and waves (rocks)
        let (fs, lift, rock) = if on { (54.0, 10.0 + (t * 5.0).sin().abs() * 6.0, (t * 7.0).sin() * 0.18) } else { (32.0, 0.0, 0.0) };
        d.q(Tex::Icon(mascot(i)), [0.0, 0.0, 64.0, 64.0], [x + w - fs - 4.0, y - fs * 0.5 - lift, fs, fs], WHITE, 128.0);
        d.out.last_mut().unwrap().angle = rock;
        if on {
            chosen = Some((x, y, w, h, row, fs, lift));
        }
    }
    if let Some((x, y, w, h, row, fs, lift)) = chosen {
        // a ball hopping along the tile's top in little arcs, its shadow squashing under it
        let ph = (t * 1.6).fract();
        let bx = x + 10.0 + (w - fs - 40.0) * if (t * 0.8) as u32 % 2 == 0 { ph } else { 1.0 - ph };
        let by = y - 14.0 - (ph * std::f32::consts::PI).sin() * 26.0;
        let ball = [96.0, 120.0, 30.0];
        d.q(Tex::Solid, [0.0; 4], [bx + 2.0, y - 3.0, 14.0 - 6.0 * (by - (y - 14.0)).abs() / 26.0, 3.0], INK, 60.0);
        d.pill_at([bx, by - 12.0, 22.0, 22.0], [INK, ball, ball], 128.0);
        // the mascot's greeting in a bubble above it
        let g = greeting(row);
        let gw = d.width(g, 13.0) + 20.0;
        let gx = x + w + 2.0;
        let gy = y - fs * 0.5 - lift + 2.0;
        d.box3([gx, gy, gw, 24.0], 10.0, [Some(INK), Some(INK), Some(WHITE)], 128.0);
        d.text(g, gx + 10.0, gy + 5.0, 13.0, INK);
        let _ = h;
    }

    // the player card: the name, your player turning in 3D, what we keep, and the original's rows we don't yet
    card(d, m, e, t, hello);
    ticker(d, e, t);
}

fn card(d: &mut Draw, m: &Menu, e: f32, t: f32, hello: &str) {
    let (cx, cy, cw, ch) = (640.0 + e * 0.7 - 248.0, 58.0, 236.0, 318.0);
    d.box3([cx, cy, cw, ch], 16.0, [Some(INK), Some(WHITE), Some([118.0, 112.0, 100.0])], 128.0);
    // the names saved (names.txt) take turns on the card, every 5 s
    let names: Vec<&str> = m.names.saved.iter().map(String::as_str).take(4).collect();
    let k = if names.is_empty() { 0 } else { (t / 5.0) as usize % names.len() };
    let who = names.get(k).copied().unwrap_or("Player 1");
    d.box3([cx + 8.0, cy + 8.0, cw - 16.0, 34.0], 10.0, [Some(INK), None, Some([40.0, 60.0, 100.0])], 128.0);
    d.label(who, cx + cw / 2.0, cy + 14.0, 22.0, cw - 60.0, WHITE);
    if names.len() > 1 {
        let dots = names.len() as f32;
        for j in 0..names.len() {
            let on = j == k;
            d.pill_at([cx + cw / 2.0 - dots * 6.0 + j as f32 * 12.0, cy + 46.0, 8.0, 8.0], [INK, WHITE, if on { GOLD } else { [70.0; 3] }], 128.0);
        }
    }
    // the player's character, live in 3D (`previews.rs` draws slot 0's model into this box)
    let model = [cx + 10.0, cy + 58.0, 104.0, 150.0];
    d.box3(model, 12.0, [Some(INK), Some(WHITE), Some([80.0, 100.0, 120.0])], 128.0);
    d.q(Tex::Preview(0), super::previews::FIT, [model[0] + 4.0, model[1] + 4.0, model[2] - 8.0, model[3] - 8.0], WHITE, 128.0);
    d.text(hello, cx + 10.0, cy + 212.0, 11.0, [30.0; 3]);
    // what we keep: the Challenge class / cleared / tier, the Gauntlet best
    let mut kept: Vec<(String, String)> = super::challenge_screen::card().into_iter().map(|(a, b)| (a.to_string(), b)).collect();
    let (run, best) = super::gauntlet::card();
    kept.push(("Gauntlet best".into(), best.unwrap_or_else(|| "-".into())));
    if let Some(r) = run {
        kept.push(("Gauntlet run".into(), r));
    }
    let (fx, fw) = (cx + 122.0, cw - 130.0);
    for (j, (a, b)) in kept.iter().enumerate() {
        let y = cy + 60.0 + 34.0 * j as f32;
        d.text(a, fx, y, 10.0, [40.0; 3]);
        super::home::fit_text(d, b, fx, y + 12.0, 15.0, fw, INK);
    }
    // the original's Data > Stats rows: not counted yet
    const ORIGINAL: [&str; 8] = ["Matches played", "Fastest serve", "Service game wins", "Sweet spot hits", "Net play rate", "Forehand shots", "Missed shots", "Double faults"];
    let y0 = cy + 228.0;
    d.q(Tex::Solid, [0.0; 4], [cx + 10.0, y0 - 4.0, cw - 20.0, 1.0], [70.0; 3], 128.0);
    for (j, s) in ORIGINAL.iter().enumerate() {
        let (col, line) = (j % 2, j / 2);
        let (x, y) = (cx + 12.0 + col as f32 * (cw - 24.0) / 2.0, y0 + line as f32 * 20.0);
        d.text(s, x, y, 9.5, [55.0; 3]);
        d.text("not tracked yet", x, y + 9.0, 8.0, [80.0, 60.0, 60.0]);
    }
}
