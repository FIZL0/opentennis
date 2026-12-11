//! B1112: the Mods pages' grids keep a scroll position of their own (as B1091's lists, `pointer::pull`): a finger's
//! drag or flick moves the tiles pixel for pixel under it and leaves the highlight on its tile; let go, the grid stays
//! where it was left. The arrows still move the highlight, and the grid then moves just enough to show its tile and
//! the heading over its row.
//!
//! The grid's first whole line on view, as drawn, goes back to the page's `top` ([`follow`]), so the pictures fetched
//! and the arrows' next scroll go from where the finger left it.

use super::super::super::Screen;
use super::super::super::pointer::pull;
use super::*;

/// Each line's top below the grid's first line (menu units) and all the lines' height.
fn tops(l: &Lay, lines: &[Line]) -> (Vec<f32>, f32) {
    let mut y = 0.0;
    let tops = lines
        .iter()
        .map(|ln| {
            let at = y;
            y += l.line_h(ln) + l.gap[1];
            at
        })
        .collect();
    (tops, (y - l.gap[1]).max(0.0))
}

/// What the grid shows: its page, kind tab, Show tab, filters and search. A change jumps the grid to its top, so a
/// finger's old place is forgotten.
fn shows(v: &View) -> String {
    let b = &v.b;
    format!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", v.page, v.kind, b.show, b.have, b.sort, b.game, b.style, b.left, b.covers, b.look, b.size, b.filter, b.search)
}

/// The grid's first whole line as last drawn, for what it showed ([`shows`]).
#[cfg(not(test))]
static SEEN: std::sync::Mutex<Option<(String, usize)>> = std::sync::Mutex::new(None);
// (tests draw on parallel threads: each its own)
#[cfg(test)]
thread_local!(static SEEN_T: std::cell::RefCell<Option<(String, usize)>> = const { std::cell::RefCell::new(None) });

fn seen<R>(f: impl FnOnce(&mut Option<(String, usize)>) -> R) -> R {
    #[cfg(not(test))]
    return f(&mut SEEN.lock().unwrap_or_else(|e| e.into_inner()));
    #[cfg(test)]
    SEEN_T.with(|s| f(&mut s.borrow_mut()))
}

/// How far down (menu units) the grid of `m`'s page stands scrolled: where a finger left it, moved only to keep the
/// cursor's tile in view; else as the cursor puts it (`top`).
fn shift(d: &Draw, m: &Menu, l: &Lay, lines: &[Line], tops: &[f32], total: f32) -> f32 {
    let v = &m.add;
    let now = shows(v);
    if seen(|s| s.as_ref().is_some_and(|s| s.0 != now)) {
        pull::forget(Screen::Mods);
    }
    let normal = tops.get(v.top).copied().unwrap_or(0.0);
    // the cursor's tile, the heading over its row with it; off the tiles it moves nothing
    let sel = match m.sel.checked_sub(v.acts()).and_then(|i| row_line(lines, i)) {
        Some(at) => {
            let head = if at > 0 && matches!(lines[at - 1], Line::Head(_)) { at - 1 } else { at };
            (m.sel, tops[head], tops[at] + l.tile[1])
        }
        None => (m.sel, f32::INFINITY, f32::NEG_INFINITY),
    };
    let room = l.grid[3];
    let list = pull::List { band: l.grid, anchor: d.anchor, per: 1.0, end: total - room, room, sel };
    pull::shift(Some(Screen::Mods), &list, normal)
}

/// The grid's lines on view as `m` stands scrolled ([`shift`]): each heading's section and box, each tile and its box,
/// whole (a line partly above the grid, and the row peeking under the last whole line, B426, are cut to the grid as
/// drawn: [`cut`], [`on_view`]), and its first whole line and how many show whole.
pub(super) fn laid(d: &Draw, m: &Menu, l: &Lay, lines: &[Line]) -> (Vec<(usize, [f32; 4])>, Vec<(usize, [f32; 4])>, usize, usize) {
    let (tops, total) = tops(l, lines);
    let shift = shift(d, m, l, lines, &tops, total);
    let [x, y0, w, h] = l.grid;
    let [tw, th] = l.tile;
    let foot = y0 + h;
    let (mut heads, mut tiles) = (Vec::new(), Vec::new());
    let (mut first, mut fit) = (None, 0);
    let row = |tiles: &mut Vec<(usize, [f32; 4])>, s: usize, e: usize, y: f32, h: f32| {
        for (j, i) in (s..e).enumerate() {
            tiles.push((i, [x + (tw + l.gap[0]) * j as f32, y, tw, h]));
        }
    };
    for (i, ln) in lines.iter().enumerate() {
        let y = y0 + tops[i] - shift;
        if y < y0 - 0.01 {
            // partly above the grid: drawn whole, then cut at its top ([`cut`])
            if y + l.line_h(ln) > y0 + 0.01 {
                match *ln {
                    Line::Head(k) => heads.push((k, [x, y, w, HEADING * PY])),
                    Line::Row(s, e) => row(&mut tiles, s, e, y, th),
                }
            }
            continue;
        }
        // (the first line shows whole even where it's taller than the grid)
        if y + l.line_h(ln) > foot + 0.01 && first.is_some() {
            if let Line::Row(s, e) = *ln
                && foot - y >= PEEK * PY
            {
                row(&mut tiles, s, e, y, th);
            }
            break;
        }
        match *ln {
            Line::Head(k) => heads.push((k, [x, y, w, HEADING * PY])),
            Line::Row(s, e) => row(&mut tiles, s, e, y, th),
        }
        first.get_or_insert(i);
        fit += 1;
    }
    let first = first.unwrap_or(m.add.top.min(lines.len()));
    seen(|s| *s = Some((shows(&m.add), first)));
    (heads, tiles, first, fit.max(1))
}

/// The quads drawn from `from` on cut to the grid `g`'s top and foot (a line partly scrolled out of it), their
/// pictures with them; the corners on a cut square.
pub(super) fn cut(d: &mut Draw, from: usize, g: [f32; 4]) {
    roster::cut(d, from, g[1] + g[3]);
    let top = g[1];
    let mut rest = d.out.split_off(from);
    rest.retain_mut(|q| {
        let [_, y, _, h] = q.dst;
        if y >= top {
            return true;
        }
        let gone = top - y;
        if gone >= h {
            return false;
        }
        q.src[1] += q.src[3] * gone / h;
        q.src[3] *= (h - gone) / h;
        q.dst[1] = top;
        q.dst[3] = h - gone;
        q.round[0] = 0.0;
        q.round[1] = 0.0;
        true
    });
    d.out.append(&mut rest);
}

/// The part of `r` inside the grid `g` (top to foot): where a tile cut by [`cut`] takes taps.
pub(super) fn on_view([x, y, w, h]: [f32; 4], g: [f32; 4]) -> [f32; 4] {
    let top = y.max(g[1]);
    [x, top, w, ((y + h).min(g[1] + g[3]) - top).max(0.0)]
}

/// Whether a finger's pull on `m` goes to the grid's own scroll position: the Mods screen's tiles up, nothing over
/// them (a popup, a menu, a dropdown, the keyboard, the chosen mod's panel).
pub(in crate::play::main_menu) fn pulls(m: &Menu) -> bool {
    let v = &m.add;
    m.screen == Screen::Mods
        && v.rows() > 0
        && !v.empty_kind()
        && v.nophone.is_none()
        && v.wipe.is_none()
        && v.ask.is_none()
        && v.reloading.is_none()
        && v.child.is_none()
        && m.listing.is_none()
        && v.b.osk.is_none()
        && !v.b.card
}

/// The page's `top` follows the grid's first whole line as drawn (a finger moved it), and notes which way it went.
pub(in super::super) fn follow(mut menu: ResMut<Menu>) {
    if menu.screen != Screen::Mods {
        return;
    }
    let Some(first) = seen(|s| s.as_ref().filter(|s| s.0 == shows(&menu.add)).map(|s| s.1)) else { return };
    if first != menu.add.top {
        let v = &mut menu.add;
        v.top = first;
        if v.top != v.b.seen {
            v.b.down = v.top > v.b.seen;
            v.b.seen = v.top;
        }
    }
}
