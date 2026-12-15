//! T165: the Roster lab: the local character select run on its own, with no disc, for agent-lab's page
//! (`web/lab/`, `tools/lab/adapter.py`). It is the real select: the same [`Menu`] state, the same `drawn` layout and
//! the same hit test as the game; only the pictures from the disc are left out. Each quad goes to the page placed in
//! pixels as the game places it (`widescreen::place`), with what it shows: a fill, a letter of our own font sheet, or
//! a placeholder card naming the character (faces, the 3D preview) where the game draws disc art.
//!
//! The browser build exports [`RosterLab`] (`tools/web.sh`'s wasm, or `tools/lab/build.sh`); the page draws its
//! frames on a canvas and sends it taps, the wheel and keys.
// native builds only test it: the browser build is its user (wasm-bindgen exports)
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use bevy::math::Vec2;
use serde_json::{Value, json};

use super::super::pointer::{Act, hit_at};
use super::super::safe_reach::Reach;
use super::super::super::widescreen;
use super::super::{CHAR_NAMES, Dev, Grid, Menu, Press, Quad, Screen, Settings, Tex, Text, Who, drawn, tap_area};
use super::super::super::controls::Bindings;

/// The pointer's slop round a hit (menu units), as the game's mouse and finger (`pointer.rs`).
const SLOP_MOUSE: f32 = 4.0;
const SLOP_FINGER: f32 = 12.0;

/// The select with nobody's disc: 1P on the keyboard (taps are the keyboard's, as in the game while no pad is out).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub struct RosterLab {
    m: Menu,
    text: Text,
    /// The page's size in CSS pixels.
    size: Vec2,
    /// Played by touch: the phone's grid (tap a face, then Confirm), else the desktop's.
    touch: bool,
    /// The Menu Size factor in force.
    k: f32,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
impl RosterLab {
    /// The local select for singles (`doubles`: four slots), 1P seated, on a `w`×`h` page.
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(constructor))]
    pub fn new(w: f32, h: f32, touch: bool, doubles: bool) -> RosterLab {
        let m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], doubles, ..Default::default() };
        let mut lab = RosterLab { m, text: lab_text(), size: Vec2::ONE, touch, k: 1.0 };
        lab.resize(w, h, touch);
        lab
    }

    /// The page changed size (or between touch and mouse): the grid fitted again, as the game's `fit_grid`.
    pub fn resize(&mut self, w: f32, h: f32, touch: bool) {
        self.size = Vec2::new(w.max(1.0), h.max(1.0));
        self.touch = touch;
        self.k = Settings::default().menu_scale_on(self.size.y, touch);
        self.m.grid = if touch { touch_grid(self.size, self.k) } else { Grid::fit_at(self.aspect(), self.k) };
        for p in 0..4 {
            self.m.followed[p] = None;
        }
        self.follow();
    }

    /// The frame as JSON: `{"w","h","q":[quad…]}`, each quad `[kind, x, y, w, h, r, g, b, a, extra]` in page pixels
    /// (colours 0–1), `extra` by kind: a letter's sheet rect (sheet units), a card's name, the corner radii and rim.
    pub fn frame(&self) -> String {
        let d = drawn(&self.m, &self.text, &Bindings::default(), &[], 0, 0.0);
        let q: Vec<Value> = d.out.iter().filter_map(|q| self.quad(q)).collect();
        json!({ "w": self.size.x, "h": self.size.y, "q": q, "said": d.said, "status": self.status() }).to_string()
    }

    /// What can be tapped, as JSON: `[[act, x, y, w, h]…]` in page pixels, `act` the game's own name for it (a check,
    /// or the lab chat's agent, finds the Confirm button as `Press(… ok: true …)`, a face as `Cell(0, i)`).
    pub fn hits(&self) -> String {
        let d = drawn(&self.m, &self.text, &Bindings::default(), &[], 0, 0.0);
        let (share, vshare) = widescreen::menu_shares(self.aspect(), self.k);
        let out: Vec<Value> = d
            .hits
            .iter()
            .map(|h| {
                let (l, w) = widescreen::place(h.rect[0], h.rect[2], share, h.anchor);
                let (t, ht) = widescreen::vplace_in(h.rect[1], h.rect[3], vshare, h.anchor);
                json!([format!("{:?}", h.act), l * self.size.x / 100.0, t * self.size.y / 100.0, w * self.size.x / 100.0, ht * self.size.y / 100.0])
            })
            .collect();
        Value::Array(out).to_string()
    }

    /// A tap (or click) at page pixel (`x`, `y`): what the game's pointer sends the menu. `true`: something changed.
    pub fn tap(&mut self, x: f32, y: f32) -> bool {
        let before = format!("{:?}", self.m);
        let d = drawn(&self.m, &self.text, &Bindings::default(), &[], 0, 0.0);
        let p = Vec2::new(x, y) / self.size;
        let act = if self.touch { tap_area::tap_at(&d.hits, p, self.aspect(), self.k, self.size.y, SLOP_FINGER) } else { hit_at(&d.hits, p, self.aspect(), self.k, SLOP_MOUSE) };
        let Some(act) = act.or(d.outside) else { return false };
        self.m.point(Dev::Keys, act, true);
        self.follow();
        before != format!("{:?}", self.m)
    }

    /// The mouse over page pixel (`x`, `y`): hovering a tile or row moves the cursor to it, as the game's mouse does.
    pub fn hover(&mut self, x: f32, y: f32) -> bool {
        if self.touch {
            return false;
        }
        let d = drawn(&self.m, &self.text, &Bindings::default(), &[], 0, 0.0);
        let act = hit_at(&d.hits, Vec2::new(x, y) / self.size, self.aspect(), self.k, SLOP_MOUSE);
        let Some(act) = act.filter(|a| matches!(a, Act::Row(..) | Act::Cell(..))) else { return false };
        let before = format!("{:?}", self.m);
        self.m.point(Dev::Keys, act, false);
        self.follow();
        before != format!("{:?}", self.m)
    }

    /// A wheel notch (`down`) over page pixel (`x`, `y`): that column's grid scrolls a row.
    pub fn wheel(&mut self, x: f32, y: f32, down: bool) -> bool {
        let d = drawn(&self.m, &self.text, &Bindings::default(), &[], 0, 0.0);
        let p = match hit_at(&d.hits, Vec2::new(x, y) / self.size, self.aspect(), self.k, SLOP_MOUSE) {
            Some(Act::Cell(p, _) | Act::Grid(p) | Act::Section(p, _) | Act::Page(p, _)) => p,
            _ => return false,
        };
        let before = self.m.scroll;
        self.m.point(Dev::Keys, Act::Scroll(p, if down { 1 } else { -1 }), false);
        before != self.m.scroll
    }

    /// A key (the browser's `KeyboardEvent.key`) as the game's keyboard has it on the select. `true`: it's one.
    pub fn key(&mut self, key: &str) -> bool {
        let mut k = Press::default();
        match key {
            "ArrowUp" => k.up = true,
            "ArrowDown" => k.down = true,
            "ArrowLeft" => k.left = true,
            "ArrowRight" => k.right = true,
            "Enter" | " " | "j" | "J" => k.ok = true,
            "Escape" | "Backspace" | "k" | "K" => k.back = true,
            "l" | "L" => k.card = true,
            "z" | "Z" => k.prev = true,
            "x" | "X" => k.next = true,
            "q" | "Q" => k.kind_prev = true,
            "e" | "E" => k.kind_next = true,
            "Tab" => k.page = true,
            "n" | "N" => k.name = true,
            "c" | "C" => k.hand = true,
            "m" | "M" => k.mode = true,
            _ => return false,
        }
        // F147: a real key on the touch screen's card picks as off touch: the face shows
        self.m.keys_show_face();
        self.m.step(Dev::Keys, k);
        self.follow();
        true
    }

    /// Back to the start: nobody picked, 1P seated.
    pub fn reset(&mut self, doubles: bool) {
        *self = RosterLab::new(self.size.x, self.size.y, self.touch, doubles);
    }
}

impl RosterLab {
    fn aspect(&self) -> f32 {
        self.size.x / self.size.y
    }

    /// Each column's grid scrolled to its player's tile when it moved, as `fit_grid` does each frame.
    fn follow(&mut self) {
        if self.m.screen != Screen::Chars {
            return;
        }
        for p in 0..self.m.players() {
            if self.m.followed[p] != Some(self.m.grid_cell(p)) {
                self.m.follow_grid(p);
            }
        }
    }

    /// Where things stand, for the page's line under the frame: the screen and each slot's pick.
    fn status(&self) -> Value {
        let slots: Vec<Value> = (0..self.m.players())
            .map(|p| {
                let who = if self.m.seats[p].is_some() {
                    format!("{}P", p + 1)
                } else if self.m.bots[p] {
                    "COM".into()
                } else {
                    "open".into()
                };
                json!({ "who": who, "pick": who_name(&self.m, self.m.pick(p).0), "ready": self.m.players[p].ready })
            })
            .collect();
        json!({ "screen": format!("{:?}", self.m.screen), "slots": slots })
    }

    /// Quad `q` placed on the page (None: nothing to draw).
    fn quad(&self, q: &Quad) -> Option<Value> {
        let (share, vshare) = widescreen::menu_shares(self.aspect(), self.k);
        let [x, y, w, h] = q.dst;
        let (left, width) = widescreen::place(x, w, share, q.anchor);
        let (top, height) = widescreen::vplace_in(y, h, vshare, q.anchor);
        let px = [left * self.size.x / 100.0, top * self.size.y / 100.0, width * self.size.x / 100.0, height * self.size.y / 100.0];
        // units to page pixels at the quad's placed width (the corners and rim, as `render.rs`)
        let unit = if w.abs() > 1e-3 { px[2] / w } else { 0.0 };
        let [r, g, b] = q.rgb.map(|c| (c / 128.0).min(1.0));
        let a = (q.alpha / 128.0).clamp(0.0, 1.0);
        if a <= 0.0 || px[2] <= 0.0 || px[3] <= 0.0 {
            return None;
        }
        let shape = json!({ "round": q.round.map(|c| c * unit), "rim": q.rim * unit, "angle": q.angle });
        let (kind, extra) = match q.tex {
            Tex::Solid | Tex::Cover(_) => ("fill", shape),
            Tex::Font => ("letter", json!({ "src": q.src })),
            Tex::Icon(who) | Tex::Face(who) | Tex::Worn(who, _) => ("card", json!({ "name": who_name(&self.m, who), "round": shape["round"] })),
            Tex::Preview(p) => ("preview", json!({ "name": who_name(&self.m, self.m.pick(p).0), "round": shape["round"] })),
            Tex::Name(p) => ("tag", json!({ "name": format!("{}P", p + 1) })),
            Tex::Grades => ("tag", json!({ "name": grade_letter(q.src) })),
            Tex::Button(_) => ("tag", json!({ "name": "✕" })),
            Tex::Glyph(..) => ("tag", json!({ "name": "•" })),
            Tex::Cursor => ("tag", json!({ "name": "☞" })),
            Tex::Sheet(k) if k == super::super::WALL => ("wall", shape),
            Tex::Sheet(_) => ("art", json!({ "name": "?", "round": shape["round"] })),
            _ => ("art", json!({ "name": "", "round": shape["round"] })),
        };
        let px = px.map(|v| (v * 100.0).round() / 100.0);
        Some(json!([kind, px[0], px[1], px[2], px[3], r, g, b, a, extra]))
    }
}

/// The menus' grid on a `size` touch screen at Menu Size `k`, as `safe_reach::of_window` lays it out on a phone: the
/// on-screen pad's zones kept clear on its side (the pad is landscape only), none upright.
fn touch_grid(size: Vec2, k: f32) -> Grid {
    use super::super::super::touch_pad;
    let view = bevy::math::Rect::new(0.0, 0.0, size.x, size.y);
    let aspect = size.x / size.y;
    let (share, vshare) = widescreen::menu_shares(aspect, k);
    let reach = if size.x > size.y {
        let (row, face) = touch_pad::pad_edges(size, [0.0; 4]);
        let [_, face_box, stick] = touch_pad::pad_zones(size, [0.0; 4]);
        Reach::of(size, view, share, vshare, Some(row), Some(face)).with_pad(view, share, vshare, face_box, stick)
    } else {
        Reach::of(size, view, share, vshare, None, None)
    };
    Grid { reach, ..Grid::fit_at(aspect, k) }
}

/// A character's name on its placeholder card.
fn who_name(m: &Menu, who: Who) -> String {
    match who {
        Who::Disc(c) => CHAR_NAMES.get(c).copied().unwrap_or("Random").to_string(),
        Who::Mod(i) => m.mods.get(i).map_or("Mod".into(), |m| m.name.clone()),
    }
}

/// Our grade letters' cell (`GradeArt`: 64-px cells F E D C B A S, then the star) as its letter.
fn grade_letter(src: [f32; 4]) -> &'static str {
    ["F", "E", "D", "C", "B", "A", "S", "★"].get((src[0] / 64.0).round().max(0.0) as usize).copied().unwrap_or("")
}

/// The text tables without the disc: our font's letters (its sheet is ours, `glyph_sheet`), every grade a C, every
/// player all-round, Carol and Will left-handed (as the disc's character data has them), no computer ranks.
fn lab_text() -> Text {
    let glyphs = super::super::super::glyph_sheet::glyphs().map.clone();
    let mut hands = [1.0; 14];
    for c in ["Carol", "Will"] {
        if let Some(i) = CHAR_NAMES.iter().position(|n| *n == c) {
            hands[i] = -1.0;
        }
    }
    Text { msg: Vec::new(), glyphs, grades: [[3; 5]; 14], style: [0; 14], hands, ranks: Vec::new(), mods: Vec::new() }
}

#[cfg(test)]
#[path = "lab_tests.rs"]
mod tests;
