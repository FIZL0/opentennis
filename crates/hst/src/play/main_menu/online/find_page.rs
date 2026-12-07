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
/// The most cards a page is laid out for, and the most a card grows (M213: a page of one to a few grows its cards to
/// fill the room, up to this; the card's words grow with it and stay well under a heading's size).
const SLOTS: usize = 6;
const MAX_SCALE: f32 = 2.0;
/// M205: the room under the cards kept for the "Page N of M" line when there's more than a page, and its words' size.
const LINE_H: f32 = 18.0;
const LINE_SIZE: f32 = 12.0;
/// B977: the top of the bottom info line's bar (`Draw::info`), on the 448-unit screen.
const INFO_TOP: f32 = 404.0;

/// Where the page's parts go.
pub(super) struct Page {
    /// Back, Join by code, Refresh.
    pub pills: [[f32; 4]; 3],
    /// This page's cards' grid (how many across, the scale, the first card's corner) and the first card shown.
    pub grid: (usize, f32, [f32; 2]),
    pub first: usize,
    /// How many a page shows, and how many across a full page.
    pub per: usize,
    pub cols: usize,
    /// M213: a full page's card scale, which the cards off this page keep (where the arrows reach them).
    pub full: f32,
    /// M205: where the cards go (the room, less the page line's when there's more than a page) and the page line's
    /// box (none on a single page).
    pub cards: [f32; 4],
    pub line: Option<[f32; 4]>,
    /// The navy bar and Join.
    pub bar: [f32; 4],
    pub start: [f32; 4],
    /// The cards' room (for the searching / none found panel).
    pub room: [f32; 4],
}

/// The page's layout for `m`'s lobbies on its view.
pub(super) fn geo(m: &Menu) -> Page {
    let (top, _) = super::super::home::span(&m.grid);
    let top = top + m.grid.view[1].min(0.0);
    // B977: the foot ends above the bottom info line (its bar is 404..436 of the 448-unit screen, pinned to its foot)
    let foot = INFO_TOP - m.grid.view[1] - 4.0;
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
    // a page: as many as a full page's grid holds; more than that, the page line takes the room's foot
    let n = m.net.list.len();
    let page_of = |r: [f32; 4]| {
        let (cols, s, _) = match_card::grid(SLOTS, SLOTS, MAX_SCALE, r);
        (cols, s, cols * SLOTS.div_ceil(cols))
    };
    let paged = n > page_of(room).2;
    let cards = if paged { [room[0], room[1], room[2], room[3] - LINE_H] } else { room };
    let line = paged.then_some([room[0], room[1] + room[3] - LINE_H, room[2], LINE_H]);
    let (cols, s, per) = page_of(cards);
    // the page with the chosen card; a pill chosen, the page last shown
    let last = n.saturating_sub(1) / per * per;
    let first = if m.sel < n { m.sel / per * per } else { (m.net.lobby_page / per * per).min(last) };
    // M213: a full page at a full page's grid; fewer cards laid out for just them, so they grow to fill the room
    let shown = n.saturating_sub(first).min(per).max(1);
    let grid = if shown < per {
        match_card::grid(shown, shown, MAX_SCALE, cards)
    } else {
        let rows = per.div_ceil(cols);
        let [uw, uh] = [cols as f32 * W * s + (cols - 1) as f32 * GAP, rows as f32 * H * s + (rows - 1) as f32 * GAP];
        (cols, s, [cards[0] + (cards[2] - uw) / 2.0, cards[1] + (cards[3] - uh) / 2.0])
    };
    Page { pills: [back, join, refresh], grid, first, per, cols, full: s, cards, line, bar, start, room }
}

/// M205: the page line's words ("Page 2 of 3").
fn page_line(g: &Page, n: usize) -> String {
    format!("Page {} of {}", g.first / g.per + 1, n.div_ceil(g.per))
}

/// M203: the faces the lobbies' cards show (Find a lobby's, and Join by code's found one), for `previews` to read.
pub(in crate::play::main_menu) fn faces(m: &Menu) -> Vec<super::super::Who> {
    let mut v: Vec<_> = m.net.list.iter().flat_map(|l| (0..l.taken).filter_map(move |i| match_card::listed_face(l, i))).collect();
    let mut seen = std::collections::HashSet::new();
    v.retain(|w| seen.insert(*w));
    v
}

/// Card `i`'s box. A card off this page sits where the arrows should reach it, in a full page's columns: a later
/// page's rows run on under this page's, an earlier page's rows stack above the pills (so ↑ from the pills turns back
/// a page).
fn card_rect(g: &Page, i: usize) -> [f32; 4] {
    let (across, s, [x0, y0]) = g.grid;
    let (pw, ph) = (W * s + GAP, H * s + GAP);
    if (g.first..g.first + g.per).contains(&i) {
        let k = i - g.first;
        return [x0 + (k % across) as f32 * pw, y0 + (k / across) as f32 * ph, W * s, H * s];
    }
    // off this page: a full page's scale and columns (a later page only follows a full page, so its grid is that)
    let s = g.full;
    let (pw, ph) = (W * s + GAP, H * s + GAP);
    let x = g.cards[0] + (g.cards[2] - (g.cols as f32 * pw - GAP)) / 2.0 + (i % g.cols) as f32 * pw;
    let y = if i > g.first {
        y0 + ((i - g.first) / g.cols) as f32 * ph
    } else {
        g.pills[0][1] - (g.first / g.cols - i / g.cols) as f32 * ph
    };
    [x, y, W * s, H * s]
}

/// Every row's box, in `lobbies_step`'s order: each lobby, Refresh, Join by code, Back.
pub(super) fn rects(m: &Menu) -> Vec<[f32; 4]> {
    let g = geo(m);
    let [back, join, refresh] = g.pills;
    (0..m.net.list.len()).map(|i| card_rect(&g, i)).chain([refresh, join, back]).collect()
}

/// The arrows on the page: the nearest row that way; ↑ from this page's top row goes to the pills (never a card of the
/// page before, which ↑ from the pills reaches).
pub(super) fn step(m: &Menu, k: Press) -> usize {
    let all = rects(m);
    let n = m.net.list.len();
    let g = geo(m);
    if k.up && m.sel < n && m.sel - g.first < g.grid.0 {
        let mut near: Vec<usize> = vec![m.sel];
        near.extend(n..all.len());
        let only: Vec<[f32; 4]> = near.iter().map(|&i| all[i]).collect();
        return near[super::pill_step(&only, 0, k)];
    }
    let to = super::pill_step(&all, m.sel, k);
    if to == m.sel && m.sel < n && (k.left || k.right) {
        return aside(&g, &all, m.sel, k.right).unwrap_or(to);
    }
    to
}

/// M213: ←→ from a card with none beside it in its row (a short last row of a page laid out for its own cards): the
/// nearest card of this page that way, in another row.
fn aside(g: &Page, all: &[[f32; 4]], from: usize, right: bool) -> Option<usize> {
    let mid = |r: [f32; 4]| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
    let f = mid(all[from]);
    let page = g.first..(g.first + g.per).min(all.len().saturating_sub(3));
    page.filter(|&i| i != from)
        .map(|i| (i, mid(all[i])))
        .filter(|(_, c)| if right { c[0] > f[0] + 1.0 } else { c[0] < f[0] - 1.0 })
        .min_by(|a, b| ((a.1[0] - f[0]).hypot(a.1[1] - f[1])).total_cmp(&(b.1[0] - f[0]).hypot(b.1[1] - f[1])))
        .map(|(i, _)| i)
}

/// M205: `step`, remembering the page shown (the card it leaves, or lands on), so going up to the pills keeps it.
pub(super) fn walk(m: &mut Menu, k: Press) -> usize {
    let (n, per) = (m.net.list.len(), geo(m).per);
    let to = step(m, k);
    if let Some(card) = [to, m.sel].into_iter().find(|&i| i < n) {
        m.net.lobby_page = card / per * per;
    }
    to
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
        d.hit(match_card::tap(r, i == sel, g.grid.1), Act::Row(i, if i == sel { OK } else { Press::default() }));
    }
    if let Some([x, y, w, h]) = g.line {
        let words = page_line(&g, n);
        d.outlined(|d| d.centred(&words, x + w / 2.0, y + (h - LINE_SIZE) / 2.0, LINE_SIZE, WHITE));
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

impl Menu {
    /// M210: out of Join by code's keys opened from this page: back on its Join by code pill, the list and its search
    /// as they were. Whether they were opened here.
    pub(super) fn code_to_find(&mut self) -> bool {
        if !std::mem::take(&mut self.net.from_find) {
            return false;
        }
        (self.screen, self.sel, self.net.go) = (super::super::Screen::Lobbies, self.net.list.len() + 1, Some(super::Go::Find));
        true
    }

    /// M210: the page Join by code's keys are drawn over when opened from here: this one, on its Join by code pill.
    pub(in super::super) fn under_find(&self) -> Menu {
        Menu { screen: super::super::Screen::Lobbies, sel: self.net.list.len() + 1, ..self.clone() }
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

    /// M205: on every page after the first the page line clears the cards, ↑ from the top row reaches a pill and keeps
    /// the page shown, ↑ again turns back to the page before, ↓ from the bottom row turns to the next one, and the
    /// pages off view keep a full page's columns.
    #[test]
    fn walking_the_pages_keeps_the_line_clear_and_the_page_shown() {
        let up = Press { up: true, ..Default::default() };
        let down = Press { down: true, ..Default::default() };
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0] {
            let mut m = Menu { screen: Screen::Lobbies, grid: Grid::fit(aspect), ..Default::default() };
            m.net.list = (0..40).map(|i| lobby(&format!("P{i}"))).collect();
            let n = m.net.list.len();
            let per = geo(&m).per;
            let pages = n.div_ceil(per);
            assert!(pages >= 3, "{aspect}: {per} a page");
            for page in 1..pages {
                m.sel = page * per;
                let g = geo(&m);
                assert_eq!(g.first, page * per);
                let line = g.line.expect("a long list has a page line");
                assert_eq!(page_line(&g, n), format!("Page {} of {pages}", page + 1));
                for i in g.first..(g.first + per).min(n) {
                    let c = card_rect(&g, i);
                    assert!(c[1] + c[3] <= line[1] + 0.01 && c[1] >= g.room[1] - 0.01, "{aspect} page {page}: card {i} {c:?} line {line:?}");
                    assert!(c[0] >= g.room[0] - 0.01 && c[0] + c[2] <= g.room[0] + g.room[2] + 0.01, "{aspect} page {page}: card {i} {c:?}");
                }
                assert!(line[1] + line[3] <= g.room[1] + g.room[3] + 0.01);
                // the page before keeps a full page's columns, over the pills
                let before = card_rect(&g, g.first - 1);
                let x_of = |col: usize| card_rect(&geo(&Menu { sel: col, ..m.clone() }), col)[0];
                assert!((before[0] - x_of((g.first - 1) % g.cols)).abs() < 0.01, "{aspect} page {page}: {before:?}");
                assert!(before[1] + before[3] <= g.pills[0][1], "{aspect} page {page}: {before:?}");
                // ↑ from each of the top row's cards: a pill, this page still shown
                for c in 0..g.grid.0 {
                    m.sel = page * per + c;
                    m.net.lobby_page = 0;
                    let to = walk(&mut m, up);
                    assert!(to >= n, "{aspect} page {page} col {c}: up went to {to}");
                    m.sel = to;
                    assert_eq!(geo(&m).first, page * per, "{aspect} page {page}: the pills show this page");
                }
                // ↑ from the pills: the page before
                let to = walk(&mut m, up);
                assert!(to < n && to / per == page - 1, "{aspect} page {page}: up from the pills went to {to}");
                // ↓ from the page before's bottom row: back to this page
                m.sel = page * per - 1;
                let to = walk(&mut m, down);
                assert_eq!(to / per, page, "{aspect} page {page}: down went to {to}");
            }
        }
    }

    /// M213: one to a few lobbies grow their cards past a full page's, inside the cards' room and clear of each other,
    /// the pills, the bar and the page line, never past the cap; the arrows still walk them.
    #[test]
    fn a_few_lobbies_fill_the_room() {
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0] {
            for n in [1usize, 2, 3, 6, 8, 13] {
                let mut m = Menu { screen: Screen::Lobbies, grid: Grid::fit(aspect), ..Default::default() };
                m.net.list = (0..n).map(|i| lobby(&format!("P{i}"))).collect();
                // every page (the last one partial when n isn't a whole number of pages)
                let per = geo(&m).per;
                for page in 0..n.div_ceil(per) {
                    m.sel = page * per;
                    let g = geo(&m);
                    let shown: Vec<[f32; 4]> = (g.first..(g.first + g.per).min(n)).map(|i| card_rect(&g, i)).collect();
                    let s = g.grid.1;
                    assert!(s >= g.full - 0.001 && s <= MAX_SCALE + 0.001, "{aspect} {n}: {s} vs full {}", g.full);
                    if shown.len() < 3 && g.first == 0 {
                        assert!(s > g.full * 1.2, "{aspect} {n}: {s} hardly bigger than a full page's {}", g.full);
                    }
                    for (k, c) in shown.iter().enumerate() {
                        assert!((c[2] / c[3] - W / H).abs() < 0.001, "{aspect} {n}: stretched {c:?}");
                        let [rx, ry, rw, rh] = g.cards;
                        assert!(c[0] >= rx - 0.01 && c[0] + c[2] <= rx + rw + 0.01, "{aspect} {n}: {c:?} {:?}", g.cards);
                        assert!(c[1] - 3.0 * s >= g.pills[0][1] + PILL_H, "{aspect} {n}: lifted card over the pills {c:?}");
                        assert!(c[1] >= ry - 0.01 && c[1] + c[3] <= ry + rh + 0.01, "{aspect} {n}: {c:?} {:?}", g.cards);
                        assert!(c[1] + c[3] <= g.bar[1].min(g.start[1]), "{aspect} {n}: {c:?} on the foot");
                        if let Some(line) = g.line {
                            assert!(c[1] + c[3] <= line[1] + 0.01, "{aspect} {n}: {c:?} on the page line");
                        }
                        for d in &shown[k + 1..] {
                            let apart = c[0] + c[2] <= d[0] + 0.01 || d[0] + d[2] <= c[0] + 0.01 || c[1] + c[3] <= d[1] + 0.01 || d[1] + d[3] <= c[1] + 0.01;
                            assert!(apart, "{aspect} {n}: {c:?} overlaps {d:?}");
                        }
                    }
                }
            }
        }
    }

    /// M213: a short last row's card still goes ←→ (to the nearest card that way in the row above) when nothing is
    /// beside it.
    #[test]
    fn a_lone_card_still_goes_sideways() {
        // every aspect and count whose one page ends in a row of one card (B977: which counts do moves with the room)
        let mut lone = 0;
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0] {
            for n in 2..=6usize {
                let mut m = Menu { screen: Screen::Lobbies, grid: Grid::fit(aspect), ..Default::default() };
                m.net.list = (0..n).map(|i| lobby(&format!("P{i}"))).collect();
                let g = geo(&m);
                if g.grid.0 < 2 || n > g.per || n % g.grid.0 != 1 {
                    continue;
                }
                lone += 1;
                m.sel = n - 1;
                let left = step(&m, Press { left: true, ..Default::default() });
                let right = step(&m, Press { right: true, ..Default::default() });
                assert!(left != n - 1 || right != n - 1, "{aspect} {n}: {left} {right}");
                assert!(left < n && right < n, "{aspect} {n}: {left} {right}");
            }
        }
        assert!(lone > 0, "no layout ends in a lone card");
    }

    /// B977: the navy bar and Join end above the bottom info line (`Draw::info`'s bar, 404..436 of the 448-unit screen,
    /// pinned to its foot), with the cards still above them, at every aspect.
    #[test]
    fn the_foot_clears_the_info_line() {
        for aspect in [4.0 / 3.0, 16.0 / 9.0, 21.0 / 9.0, 9.0 / 16.0] {
            for n in [1usize, 3, 9] {
                let mut m = Menu { screen: Screen::Lobbies, grid: Grid::fit(aspect), ..Default::default() };
                m.net.list = (0..n).map(|i| lobby(&format!("P{i}"))).collect();
                let g = geo(&m);
                let info_top = INFO_TOP - m.grid.view[1];
                for p in [g.bar, g.start] {
                    assert!(p[1] + p[3] <= info_top - 2.0, "{aspect} {n}: {p:?} under the info line at {info_top}");
                }
                for i in g.first..(g.first + g.per).min(n) {
                    let c = card_rect(&g, i);
                    assert!(c[1] + c[3] <= g.bar[1].min(g.start[1]), "{aspect} {n}: card {c:?} on the foot");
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

/// B910: Find says "No open lobbies found" once the quick lookups (this network's wait and the board slots, ~4 s)
/// are in, not after the slow DHT board lookup (8-17 s); the board's own answer, if it lists any, fills in after.
#[cfg(test)]
mod none_found_tests {
    use super::super::super::home::Row;
    use super::super::super::{Dev, Menu, Screen};
    use super::super::{Event, Online, View};

    #[test]
    fn none_found_once_the_quick_lookups_answer() {
        let dev = Dev::Keys;
        let mut m = Menu { seats: [Some(dev), None, None, None], net: View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() };
        m.club_online(Row::FindLobby, &mut Vec::new());
        assert_eq!(m.screen, Screen::Lobbies);
        // the LAN's wait and the slots' answer (the browser: the slots' only)
        let quick = if cfg!(target_arch = "wasm32") { 1 } else { 2 };
        for _ in 0..quick {
            m.heard(Event::Found(vec![]));
        }
        assert_eq!(m.net.finding, 0, "still searching after the quick lookups: {}", m.net.status);
        assert!(m.net.status.starts_with("No open lobbies"), "{}", m.net.status);
        // the board's list after the answer (after a failed one too): its lobby shows, the failure goes
        m.net.fail = Some("Couldn't search for lobbies");
        let l = crate::net::Listing { id: "L".into(), name: "L".into(), taken: 1, seats: 2, build: crate::handshake::build().into(), ..Default::default() };
        m.heard(Event::Found(vec![l]));
        assert_eq!((m.net.list.len(), m.net.fail, m.net.finding), (1, None, 0));
        assert_eq!(m.net.status, "1 open lobby.");
    }
}
