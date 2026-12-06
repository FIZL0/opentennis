//! F84: the Daily challenge's celebration: every tier of the day's run won opens it over the page, in place of the
//! main menu: a trophy, confetti falling, and the run's results (tiers, games won and lost, your place on today's
//! board once it's read). From it, Leaderboard (the page on its board) or Return to the Menu (home).

use super::super::home::{self, MUTED, OFF, ON, PAPER, fit_text};
use super::super::{Draw, GOLD, INK, WHITE, pointer};
use super::*;

/// The celebration's rows: Leaderboard, Return to the Menu.
pub(super) const LEADERBOARD: usize = 0;
pub(super) const MENU: usize = 1;
const ROWS: usize = 2;
/// The card's most size, and the gap it keeps from the view's sides.
const CARD_W: f32 = 420.0;
const CARD_H: f32 = 340.0;
/// The confetti's colours: gold, the page's teal, red, green, blue, white.
const CONFETTI: [[f32; 3]; 6] = [[128.0, 102.0, 16.0], [40.0, 110.0, 120.0], [120.0, 40.0, 40.0], [50.0, 110.0, 55.0], [50.0, 70.0, 125.0], [128.0, 128.0, 128.0]];
const PIECES: usize = 48;

impl Menu {
    /// Back from the day's last tier won: the celebration over the page, Leaderboard chosen, the board read again
    /// (the run going onto it).
    pub(super) fn daily_celebrate_open(&mut self, out: &mut Vec<Effect>) {
        let d = &mut self.net.daily;
        (d.open, d.celebrate) = (true, true);
        self.screen = Screen::Online;
        self.sel = LEADERBOARD;
        out.push(Effect::Sound(2));
        self.daily_refresh();
    }

    /// A press on the celebration: ↑↓ a row, ✕ Leaderboard (the page on its board) or Return to the Menu (home),
    /// ○ home too.
    pub(super) fn daily_celebrate_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        super::super::step_rows(k, ROWS, &mut self.sel, out);
        let pick = match () {
            _ if k.back => MENU,
            _ if k.ok => self.sel,
            _ => return,
        };
        self.net.daily.celebrate = false;
        if pick == LEADERBOARD {
            self.sel = BOARD_ROW;
            out.push(Effect::Sound(2));
            return self.daily_refresh();
        }
        self.net.daily.open = false;
        out.push(Effect::Sound(if k.back { 1 } else { 2 }));
        self.online_home(out);
    }

    /// Your place on the shown run's board and how many are on it (`None`: not read yet, or not on it yet).
    pub(super) fn daily_place(&self) -> Option<(usize, usize)> {
        let d = &self.net.daily;
        let kind = d.kind();
        let me = match kind {
            Kind::Singles => d.saved.id.clone(),
            Kind::Doubles => pair_id(&d.saved.id),
            Kind::Team => team_id(&d.saved.id),
        };
        let b = d.board_of(kind).lock().unwrap();
        let list = b.list.as_ref()?;
        list.iter().position(|e| e.id == me).map(|at| (at + 1, list.len()))
    }
}

/// A small fixed hash: the confetti's pieces placed the same every time.
fn hash(i: usize, k: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    (x & 0xffff) as f32 / 65535.0
}

/// The confetti over the whole view, falling and swaying with the menu's clock.
fn confetti(d: &mut Draw, [l, t, r, b]: [f32; 4]) {
    let h = b - t + 40.0;
    for i in 0..PIECES {
        let speed = 30.0 + 50.0 * hash(i, 1);
        let y = t - 20.0 + (hash(i, 2) * h + d.clock * speed) % h;
        let x = l + hash(i, 3) * (r - l) + 10.0 * (d.clock * (1.0 + hash(i, 4)) + 6.0 * hash(i, 5)).sin();
        // a flat piece turning: its width swings
        let w = 4.0 + 6.0 * (d.clock * (2.0 + 2.0 * hash(i, 6)) + 6.0 * hash(i, 7)).cos().abs();
        d.box3([x - w / 2.0, y, w, 10.0], 1.5, [None, None, Some(CONFETTI[i % CONFETTI.len()])], 128.0);
    }
}

/// The trophy, `s` high, its top's middle at (`cx`, `y`): handles, the bowl, the stem, the base, outlined.
fn trophy(d: &mut Draw, cx: f32, y: f32, s: f32) {
    let u = s / 64.0;
    let dark = [104.0, 80.0, 10.0];
    for (o, fill) in [(2.0, INK), (0.0, GOLD)] {
        // handles: rings either side of the bowl
        for side in [-1.0, 1.0] {
            let hx = cx + side * 25.0 * u - 9.0 * u;
            d.disc([hx - o, y + 4.0 * u - o, 18.0 * u + 2.0 * o, 18.0 * u + 2.0 * o], fill);
        }
        d.disc([cx - 22.0 * u - o, y - 10.0 * u - o, 44.0 * u + 2.0 * o, 44.0 * u + 2.0 * o], fill);
        d.box3([cx - 22.0 * u - o, y - o, 44.0 * u + 2.0 * o, 14.0 * u + 2.0 * o], 3.0 * u, [None, None, Some(fill)], 128.0);
        d.box3([cx - 4.0 * u - o, y + 32.0 * u - o, 8.0 * u + 2.0 * o, 18.0 * u + 2.0 * o], 1.0, [None, None, Some(fill)], 128.0);
        d.box3([cx - 16.0 * u - o, y + 50.0 * u - o, 32.0 * u + 2.0 * o, 10.0 * u + 2.0 * o], 3.0 * u, [None, None, Some(if o > 0.0 { INK } else { dark })], 128.0);
    }
    // the handles' holes, and a shine on the bowl
    for side in [-1.0, 1.0] {
        let hx = cx + side * 25.0 * u - 4.5 * u;
        d.disc([hx, y + 8.5 * u, 9.0 * u, 9.0 * u], PAPER);
    }
    d.box3([cx - 22.0 * u, y + 2.0 * u, 44.0 * u, 3.0 * u], 1.0, [None, None, Some(dark)], 128.0);
    d.disc([cx - 13.0 * u, y + 8.0 * u, 7.0 * u, 12.0 * u], [128.0, 124.0, 90.0]);
}

/// The celebration in the view: confetti, the card in the middle (as big as fits, its own shape kept), on it the
/// trophy, the words, the run's results and the two rows.
pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let dl = &m.net.daily;
    let [l, t, r, b] = m.grid.view;
    confetti(d, [l, t, r, b]);
    let (top, foot) = home::span(&m.grid);
    // the card keeps its shape: a short or narrow view scales it down as a whole
    let s = ((r - l - 40.0) / CARD_W).min((foot - top - 8.0) / CARD_H).min(1.0);
    let [w, h] = [CARD_W, CARD_H];
    // laid out at its own size from its top left, then scaled about that corner into the view's middle
    let [x, y] = [(l + r) / 2.0 - w * s / 2.0, (top + foot) / 2.0 - h * s / 2.0];
    let mark = d.mark();
    d.box3([x, y, w, h], 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    trophy(d, x + w / 2.0, y + 22.0, 64.0);
    let kind = dl.kind();
    let title = if kind == Kind::Doubles { "Your team won every tier!" } else { "You won every tier!" };
    d.label(title, x + w / 2.0, y + 94.0, 22.0, w - 24.0, INK);
    let day = if dl.modded { "Today's Modded daily challenge, cleared" } else { "Today's daily challenge, cleared" };
    d.label(day, x + w / 2.0, y + 120.0, 12.0, w - 24.0, MUTED);
    let run = dl.shown();
    let tiers = format!("{}/{TIERS}", run.map_or(0, |r| r.cleared));
    let games = run.map_or("-".into(), |r| format!("{}-{}", r.games[0], r.games[1]));
    let place = match m.daily_place() {
        Some((at, of)) => format!("{at} of {of}"),
        None if dl.board_of(kind).lock().unwrap().busy => "...".into(),
        None => "-".into(),
    };
    let col = (w - 40.0) / 3.0;
    for (k, (head, value)) in [("TIERS", tiers), ("GAMES WON-LOST", games), ("TODAY'S PLACE", place)].into_iter().enumerate() {
        let cx = x + 20.0 + col * (k as f32 + 0.5);
        d.box3([cx - col / 2.0 + 4.0, y + 144.0, col - 8.0, 50.0], 8.0, [None, None, Some([118.0, 116.0, 122.0])], 128.0);
        d.label(head, cx, y + 150.0, 9.0, col - 12.0, MUTED);
        fit_text(d, &value, cx - d.width(&value, 20.0).min(col - 16.0) / 2.0, y + 164.0, 20.0, col - 16.0, INK);
    }
    for (k, words) in [(LEADERBOARD, "Leaderboard"), (MENU, "Return to the Menu")] {
        let rr = [x + 60.0, y + 216.0 + 40.0 * k as f32, w - 120.0, 32.0];
        let on = m.sel == k;
        d.pill_at(rr, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        d.label(words, rr[0] + rr[2] / 2.0, rr[1] + 8.0, 15.0, rr[2] - 14.0, if on { INK } else { WHITE });
        d.hit(rr, pointer::Act::Row(k, pointer::OK));
        if on {
            super::draw::hand(d, rr[0], rr[1], 32.0, hand_x);
        }
    }
    d.label("One run a day: a new challenge after the reset.", x + w / 2.0, y + h - 30.0, 11.0, w - 24.0, MUTED);
    d.scale_since(mark, [x, y], s);
}
