//! F77 (concept K17, option A): the Find a lobby page. The open lobbies as match cards (`match_card`), as many as fit,
//! paged when there are more; Back top left, Join by code and Refresh top right; under the cards the chosen lobby's
//! navy bar (court, kind, seats, host) and the yellow Join button. Its rows are the old list's: each lobby, then
//! Refresh, Join by code and Back (`lobbies_step`); ↑↓←→ go to the nearest one that way.

use super::super::frame::{self, Cell, Geo, Thumb};
use super::super::match_card::{self, H, W};
use super::super::pointer::{Act, OK};
use super::super::{Draw, Menu, Press, Tex, WHITE};
use crate::net::Listing;

/// The page's band colour (the Online screens').
const BAND: [f32; 3] = [32.0, 67.0, 98.0];
/// The top pills: height, widths (Back, Join by code, Refresh), gap.
const PILL_H: f32 = 26.0;
const PILL_W: [f32; 3] = [78.0, 124.0, 92.0];
const GAP: f32 = 8.0;
/// The foot: the navy bar's and Join's height, Join's width.
const FOOT_H: f32 = 40.0;
const START_W: f32 = 190.0;
/// The most cards a page is laid out for, and the most a card grows.
const SLOTS: usize = 6;
const MAX_SCALE: f32 = 1.25;

/// Where the page's parts go.
pub(super) struct Page {
    /// Back, Join by code, Refresh.
    pub pills: [[f32; 4]; 3],
    /// The cards' grid (`match_card::grid`) and the first card shown.
    pub grid: (usize, f32, [f32; 2]),
    pub first: usize,
    /// How many a page shows.
    pub per: usize,
    /// The navy bar and Join.
    pub bar: [f32; 4],
    pub start: [f32; 4],
    /// The cards' room (for the searching / none found panel).
    pub room: [f32; 4],
}

/// The page's layout for `m`'s lobbies on its view.
pub(super) fn geo(m: &Menu) -> Page {
    let (top, foot) = super::super::home::span(&m.grid);
    let (top, foot) = (top + m.grid.view[1].min(0.0), foot + (m.grid.view[3] - 432.0).max(0.0));
    let (l, r) = (m.grid.view[0] + 16.0, m.grid.view[2] - 16.0);
    let py = top - 8.0;
    let back = [l, py, PILL_W[0], PILL_H];
    let refresh = [r - PILL_W[2], py, PILL_W[2], PILL_H];
    let join = [refresh[0] - GAP - PILL_W[1], py, PILL_W[1], PILL_H];
    // the foot: the bar and Join beside it (Join under it on a narrow view)
    let narrow = r - l < 560.0;
    let fy = foot - FOOT_H - 2.0;
    let (bar, start, room_foot) = if narrow {
        ([l, fy - FOOT_H - 8.0, r - l, FOOT_H], [l, fy, r - l, FOOT_H], fy - FOOT_H - 8.0)
    } else {
        let sw = START_W.min((r - l) * 0.38);
        ([l, fy, r - l - sw - 10.0, FOOT_H], [r - sw, fy, sw, FOOT_H], fy)
    };
    let room = [l, py + PILL_H + 10.0, r - l, room_foot - 10.0 - (py + PILL_H + 10.0)];
    // a page: as many as a full page's grid holds
    let (cols, ..) = match_card::grid(SLOTS, SLOTS, MAX_SCALE, room);
    let per = cols * SLOTS.div_ceil(cols);
    let n = m.net.list.len();
    let first = if m.sel < n { m.sel / per * per } else { 0 };
    let shown = n.saturating_sub(first).min(per);
    Page { pills: [back, join, refresh], grid: match_card::grid(shown, SLOTS, MAX_SCALE, room), first, per, bar, start, room }
}

/// M203: the faces the lobbies' cards show (Find a lobby's, and Join by code's found one), for `previews` to read.
pub(in crate::play::main_menu) fn faces(m: &Menu) -> Vec<super::super::Who> {
    let mut v: Vec<_> = m.net.list.iter().flat_map(|l| (0..l.taken).filter_map(move |i| match_card::listed_face(l, i))).collect();
    let mut seen = std::collections::HashSet::new();
    v.retain(|w| seen.insert(*w));
    v
}

/// Card `i`'s box (a card off this page where it would be, a page's rows up or down, so the arrows reach it).
fn card_rect(g: &Page, i: usize) -> [f32; 4] {
    let (cols, s, [x0, y0]) = g.grid;
    let row = (i / cols) as f32 - (g.first / cols) as f32;
    [x0 + (i % cols) as f32 * (W * s + GAP), y0 + row * (H * s + GAP), W * s, H * s]
}

/// Every row's box, in `lobbies_step`'s order: each lobby, Refresh, Join by code, Back.
pub(super) fn rects(m: &Menu) -> Vec<[f32; 4]> {
    let g = geo(m);
    let [back, join, refresh] = g.pills;
    (0..m.net.list.len()).map(|i| card_rect(&g, i)).chain([refresh, join, back]).collect()
}

/// The arrows on the page: the nearest row that way.
pub(super) fn step(m: &Menu, k: Press) -> usize {
    super::pill_step(&rects(m), m.sel, k)
}

/// The page.
pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let text = d.text;
    d.wall(super::super::WALL);
    d.title_bar("Find a lobby", BAND);
    d.anchor = super::super::Anchor::Centre;
    let g = geo(m);
    let n = m.net.list.len();
    let sel = m.sel;
    // the pills: Back, Join by code, Refresh (yellow when chosen)
    for (k, (r, word)) in g.pills.iter().zip(["< Back", "Join by code", "Refresh"]).enumerate() {
        let row = [n + 2, n + 1, n][k];
        let on = sel == row;
        let fill = if on { [128.0, 110.0, 40.0] } else { [70.0, 70.0, 80.0] };
        d.pill_at(*r, [super::super::INK, WHITE, fill], 128.0);
        d.label(word, r[0] + r[2] / 2.0, r[1] + (r[3] - 15.0) / 2.0, 15.0, r[2] - 12.0, if on { super::super::INK } else { WHITE });
        d.hit(*r, Act::Row(row, OK));
    }
    // searching with some listed: a spinner by Refresh
    if n > 0 && m.net.finding > 0 {
        let [x, y, ..] = g.pills[1];
        super::spinner(d, m.net.spin, x - 18.0, y + PILL_H / 2.0, 9.0);
    }
    // the cards
    for i in g.first..(g.first + g.per).min(n) {
        let r = card_rect(&g, i);
        let card = match_card::of_listing(text, m, &m.net.list[i]);
        let mark = d.mark();
        match_card::draw(d, m, &card, i == sel, [r[0], r[1]]);
        d.scale_since(mark, [r[0], r[1]], g.grid.1);
        d.hit(r, Act::Row(i, if i == sel { OK } else { Press::default() }));
    }
    if n > g.per {
        let pages = n.div_ceil(g.per);
        let words = format!("Page {} of {}", g.first / g.per + 1, pages);
        let [x, y, w, h] = g.room;
        d.outlined(|d| d.centred(&words, x + w / 2.0, y + h - 2.0, 12.0, WHITE));
    }
    // none listed: searching, failed or none found, in the cards' room
    if n == 0 {
        let mark = d.mark();
        match (m.net.finding > 0, m.net.fail) {
            (true, _) => super::busy(d, m.net.spin, 276.0, "Searching for lobbies...", "This network first, then the internet."),
            (false, Some(t)) => super::failed(d, 276.0, t, "Refresh to try again (the reason is below)."),
            (false, None) => super::notice(d, 276.0, "No open lobbies found", "Refresh to look again, or turn Online on and open one."),
        }
        // fit the panel (as drawn 220..332) in the room
        let [_, ry, _, rh] = g.room;
        let s = (rh / 112.0).min(1.0);
        d.scale_since(mark, [320.0, 220.0], s);
        let dy = ry + (rh - 112.0 * s) / 2.0 - 220.0;
        d.out[mark.0..].iter_mut().for_each(|q| q.dst[1] += dy);
        d.hits[mark.1..].iter_mut().for_each(|h| h.rect[1] += dy);
    }
    // the chosen lobby's bar and Join
    if let Some(l) = m.net.list.get(sel) {
        foot(d, m, l, sel, g.bar, g.start);
    }
    // the hand at the chosen row
    let at = rects(m).get(sel).copied().unwrap_or(g.pills[0]);
    let visible = sel >= n || (g.first..g.first + g.per).contains(&sel);
    if visible && at[0] - 56.0 + hand_x > m.grid.view[0] - 8.0 {
        d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [at[0] - 56.0 + hand_x, at[1] + at[3] / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
    }
    let info = match m.net.list.get(sel) {
        Some(l) if !l.same_build() => format!("{}'s lobby: {}", l.name, crate::net::version_differs(&super::other_build(l), crate::handshake::build())),
        Some(l) if l.open() == 0 => format!("{}'s lobby is full.", l.name),
        Some(l) => format!("{}'s lobby: OK joins, then you pick your characters.", l.name),
        None if sel == n + 1 => "Type the host's 4-character code, or paste their link or code.".into(),
        None if m.net.status.is_empty() => "Lobbies can take a while to show up: Join by code is more reliable.".into(),
        None => m.net.status.clone(),
    };
    d.info(&info);
}

/// The chosen lobby's navy bar (court, kind, seats, host) and its Join button.
fn foot(d: &mut Draw, m: &Menu, l: &Listing, sel: usize, bar: [f32; 4], start: [f32; 4]) {
    let text = d.text;
    let mut g: Geo = frame::foot(bar, true);
    let cells = [
        Cell { label: "COURT", value: m.court_short(text, l.court), arrows: false, sel: false, thumb: Thumb::Court(l.court) },
        Cell { label: "KIND", value: super::super::rules_note::kind(l.doubles, &l.rules), arrows: false, sel: false, thumb: Thumb::None },
        Cell { label: "SEATS", value: format!("{} of {} open", l.open(), l.seats), arrows: false, sel: false, thumb: Thumb::None },
        Cell { label: "HOST", value: l.name.clone(), arrows: false, sel: false, thumb: Thumb::None },
    ];
    let shares = [1.4, 1.1, 1.0, 1.0];
    let total: f32 = shares.iter().sum();
    let mut at = bar[0];
    g.cells = [[bar[0], bar[1], 0.0, bar[3]]; 6];
    for (k, sh) in shares.iter().enumerate() {
        let w = bar[2] * sh / total;
        g.cells[k] = [at, bar[1], w, bar[3]];
        at += w;
    }
    g.panels = vec![bar];
    g.strip = bar;
    g.start = start;
    g.k = bar[3] / (62.0 * super::super::roster::PY);
    let cells: Vec<Cell> = cells.into_iter().map(|c| if bar[2] < 380.0 { Cell { thumb: Thumb::None, ..c } } else { c }).collect();
    frame::strip(d, m, &g, &cells);
    let ok = l.same_build() && l.open() > 0;
    let small = if !l.same_build() { "other version".to_string() } else { format!("{} of {} seats open", l.open(), l.seats) };
    let mark = d.out.len();
    frame::start(d, &g, "Join ▶", &small, ok, ok);
    if ok {
        d.hit(start, Act::Row(sel, OK));
    } else {
        d.out[mark..].iter_mut().for_each(|q| q.rgb = q.rgb.map(|v| v * 0.55 + 20.0));
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{Grid, Screen};
    use super::*;

    fn lobby(name: &str) -> Listing {
        Listing { id: name.into(), name: name.into(), doubles: false, court: 1, taken: 1, seats: 2, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new(), ..Default::default() }
    }

    /// At every aspect the pills, the cards and the foot stay on the view and clear of each other; the arrows walk
    /// from a card to the next one and up to the pills.
    #[test]
    fn the_page_fits_and_the_arrows_walk_it() {
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0] {
            for n in [0, 1, 3, 9] {
                let mut m = Menu { screen: Screen::Lobbies, grid: Grid::fit(aspect), ..Default::default() };
                m.net.list = (0..n).map(|i| lobby(&format!("P{i}"))).collect();
                let g = geo(&m);
                let [l, _, r, _] = [m.grid.view[0], 0.0, m.grid.view[2], 0.0];
                for p in g.pills.iter().chain([&g.bar, &g.start]) {
                    assert!(p[0] >= l - 0.01 && p[0] + p[2] <= r + 0.01, "{aspect} {n} {p:?}");
                }
                for i in g.first..(g.first + g.per).min(n) {
                    let c = card_rect(&g, i);
                    assert!(c[1] >= g.room[1] - 0.01 && c[1] + c[3] <= g.room[1] + g.room[3] + 0.01, "{aspect} {n} {c:?} {:?}", g.room);
                }
                if n >= 2 {
                    m.sel = 0;
                    let right = step(&m, Press { right: true, ..Default::default() });
                    let down = step(&m, Press { down: true, ..Default::default() });
                    assert!(right == 1 || down == 1, "{aspect} {n}: {right} {down}");
                    assert!(step(&m, Press { up: true, ..Default::default() }) >= n, "{aspect} {n}: up to a pill");
                }
            }
        }
    }

    /// More lobbies than a page holds: the page with the chosen one shows.
    #[test]
    fn a_long_list_pages() {
        let mut m = Menu { screen: Screen::Lobbies, grid: Grid::fit(16.0 / 9.0), ..Default::default() };
        m.net.list = (0..20).map(|i| lobby(&format!("P{i}"))).collect();
        let per = geo(&m).per;
        assert!(per < 20);
        m.sel = per + 1;
        assert_eq!(geo(&m).first, per);
    }
}
