//! F8: Tournament mode's pages laid out (the person's mockup v3), kept apart from the cup and its flow (`tour.rs`,
//! `play::tournament`) as the look may still change. Every page lays out on the view's width and height (`Grid`):
//! wide, the list or bracket beside its panel; narrow, one over the other.

use web_time::Instant;

use super::frame::{dashed, rounded};
use super::home::{self, MUTED, OFF, ON, PAPER, fit_text, para};
use super::tour::{DROP, Line, Page, Pill, QUIT_CHOICES, QuitChoice};
use super::{Draw, GOLD, INK, Menu, Tex, Text, WHITE, Who, face_frame, options, osk, pointer};
use crate::play::tournament::{Cup, CpuMatches, Side};

/// A faded (knocked out) name's ink.
const FADED: [f32; 3] = [80.0, 76.0, 86.0];

pub(super) fn layout(d: &mut Draw, m: &Menu, text: &Text, hand_x: f32) {
    if m.tour.page == Page::Standings || m.tour.page == Page::Setup && m.tour.preview.is_some() {
        night_frame(d, m.grid.view);
    } else {
        d.frame(11, super::WALL);
    }
    let area = page_area(m);
    match m.tour.page {
        Page::Setup => setup(d, m, text, area, hand_x),
        Page::Standings => standings(d, m, text, area),
        Page::Champion => champion(d, m, area, hand_x),
    }
    // B1008: the standings' △ and □ (Not here?, Standings / Bracket) as pills in the top band, for the mouse
    if m.tour.page == Page::Standings {
        use super::{legend::Act as L, pad_pills};
        pad_pills::band(d, m.grid.view, &pad_pills::from_legend(&m.tour_legend(), &[L::Card, L::Page]));
    }
    if m.tour.ask.is_some() {
        ask(d, m, hand_x);
    }
    if let Some(q) = m.tour.quit {
        quit(d, q, hand_x);
    }
    if let Some((_, t, true)) = &m.tour.typing {
        osk::draw(d, t, m.sel, hand_x, osk::Look { title: Some(osk_title(m)), space: "Space", done: "Next name", full: t.chars().count() >= crate::play::tournament::NAME_MAX });
    }
}

/// The page's area under its title bar, inside the frame.
fn page_area(m: &Menu) -> [f32; 4] {
    let (top, foot) = home::span(&m.grid);
    [m.grid.view[0] + 20.0, top, m.grid.view[2] - m.grid.view[0] - 40.0, foot - top]
}

/// F64: Who's playing?'s columns on `[x, w]`: whether it's wide (the people list on the left, the panel on the right),
/// the people list's x and width, the panel's x and width.
fn columns(x: f32, w: f32) -> (bool, f32, f32, f32, f32) {
    let wide = w >= 520.0;
    let lw = if wide { (w * 0.5).min(340.0) } else { w.min(420.0) };
    let lx = if wide { x + 40.0 } else { x + (w - lw) / 2.0 };
    let (px, pw) = (lx + lw + 30.0, (x + w - lx - lw - 30.0).min(320.0));
    (wide && pw >= 200.0, lx, lw, px, pw)
}

/// F64: a line's height in the people list (with the gap under it).
fn list_h(l: Line) -> f32 {
    match l {
        Line::Saved(0) => 46.0,
        Line::Name(_) | Line::Add | Line::Saved(_) => 30.0,
        Line::Draw => 44.0,
        _ => 32.0,
    }
}

/// F64: the panel's rows under the count (`lines`' rules and Draw, by their index), from `top` (the panel's top) in a
/// page `h` tall: each one's top and height, shrunk to fit.
fn panel_rows(lines: &[Line], top: f32, h: f32) -> Vec<(usize, f32, f32)> {
    let rows: Vec<usize> = (0..lines.len()).filter(|&i| !people_line(lines[i])).collect();
    let free = h - 34.0 - 66.0 - 48.0;
    let rh = (free / (rows.len().max(2) - 1) as f32).clamp(22.0, 32.0);
    let mut ry = top + 66.0;
    rows.into_iter()
        .map(|i| {
            let tall = if lines[i] == Line::Draw { 44.0 } else { rh };
            ry += tall;
            (i, ry - tall, tall)
        })
        .collect()
}

/// F64: wide, the two columns of Who's playing?: the people list's lines and the panel's rows, each by its index in
/// [`Menu::tour_lines`] with the height of its middle when the cursor is on it (the list scrolls to keep the cursor's
/// line in view; the panel stands still). `None` narrow (all one list) or on a guest's page (no panel to move to).
pub(super) fn sides(m: &Menu) -> Option<[Vec<(usize, f32)>; 2]> {
    let [x, y, w, h] = page_area(m);
    let (wide, ..) = columns(x, w);
    if !wide || m.tour.online && !m.net.hosting || m.tour.preview.is_some() {
        return None;
    }
    let lines = m.tour_lines();
    let listed: Vec<usize> = (0..lines.len()).filter(|&i| people_line(lines[i])).collect();
    let hs: Vec<f32> = listed.iter().map(|&i| list_h(lines[i])).collect();
    // where `home::scrolled` puts the list for the cursor on line `k` (centred when it doesn't fit)
    let room = h - 34.0;
    let fits = hs.iter().sum::<f32>() <= room + 0.5;
    let mut start = 0.0;
    let mut left = Vec::new();
    for (k, (&i, &rh)) in listed.iter().zip(&hs).enumerate() {
        let shift = if fits { 0.0 } else { home::list_shift(&hs, k, room, None) };
        left.push((i, y + 34.0 + start - shift + (rh - 4.0) / 2.0));
        start += rh;
    }
    let right = panel_rows(&lines, y + 34.0, h).into_iter().map(|(i, ry, tall)| (i, ry + (tall - 4.0) / 2.0)).collect();
    Some([left, right])
}

/// F64: → on a person (or a recent name, or + Add name) moves the cursor across to the panel's row nearest its height;
/// ← on any panel row (a rule or Draw) moves it back to the people list's line nearest that row's height (B885). The
/// line it lands on, if the press moves across.
pub(super) fn across(m: &Menu, right: bool) -> Option<usize> {
    let [left, panel] = sides(m)?;
    let line = *m.tour_lines().get(m.sel)?;
    let (from, to) = if right && people_line(line) {
        (&left, &panel)
    } else if !right && !people_line(line) {
        (&panel, &left)
    } else {
        return None;
    };
    let at = from.iter().find(|r| r.0 == m.sel)?.1;
    to.iter().min_by(|a, b| (a.1 - at).abs().total_cmp(&(b.1 - at).abs())).map(|r| r.0)
}

/// The on-screen keys' title: whose name is typed.
fn osk_title(m: &Menu) -> &'static str {
    match m.tour.typing.as_ref() {
        Some((at, _, _)) if *at != super::tour::NEW => "Rename player",
        _ => "Add a player",
    }
}

/// A rule's value in words.
fn value(m: &Menu, text: &Text, l: Line) -> String {
    let e = &m.tour.entry;
    let r = &e.rules;
    let court = |c: Option<usize>, none: &str| c.map_or(none.to_string(), |c| m.court_title(text, c));
    match l {
        Line::Courts => court(r.court, "Random each round"),
        Line::Final => court(r.final_court, "Random"),
        Line::Sets => format!("{}", r.sets),
        Line::Games => format!("{}", r.games),
        Line::Cpu => r.cpu.word().to_string(),
        Line::Format => (if r.doubles { "Doubles" } else { "Singles" }).to_string(),
        _ => String::new(),
    }
}

/// F67: rule `l`'s dropdown choices in words, in [`Menu::tour_rule_at`]'s order.
fn rule_choices(m: &Menu, text: &Text, l: Line) -> Vec<String> {
    use super::{COURTS, GAMES, SETS};
    let courts = |none: &str| std::iter::once(none.to_string()).chain((0..COURTS).map(|c| m.court_title(text, c))).collect();
    match l {
        Line::Courts => courts("Random each round"),
        Line::Final => courts("Random"),
        Line::Sets => SETS.iter().map(|s| s.to_string()).collect(),
        Line::Games => GAMES.iter().map(|g| g.to_string()).collect(),
        Line::Cpu => CpuMatches::ALL.iter().map(|c| c.word().to_string()).collect(),
        Line::Format => vec!["Singles".into(), "Doubles".into()],
        _ => Vec::new(),
    }
}

/// B1090a: rule `l`'s dropdown choices, for the tests.
#[cfg(test)]
pub(super) fn rule_words(m: &Menu, text: &Text, l: Line) -> Vec<String> {
    rule_choices(m, text, l)
}

/// B801b: the line the setup list scrolls to: the cursor's, or while the on-screen keys are up (the cursor on a key),
/// the line they type into, so moving round the keys never scrolls the list.
pub(super) fn list_row(m: &Menu) -> usize {
    if m.tour.typing.as_ref().is_some_and(|t| t.2) { m.tour.row_back } else { m.sel }
}

/// B829: a rule the host set, on a guest's Who's playing?: its name and value, nothing to step or tap.
fn shown_row(d: &mut Draw, rect @ [x, y, w, h]: [f32; 4], label: &str, value: &str) {
    d.box3(rect, 8.0, [Some(INK), Some([70.0; 3]), Some(OFF)], 128.0);
    let vw = d.width(value, 14.0).min(w * 0.5);
    d.text(label, x + 12.0, y + (h - 16.0) / 2.0, 16.0, WHITE);
    fit_text(d, value, x + w - vw - 12.0, y + (h - 14.0) / 2.0, 14.0, vw, MUTED);
}

/// A rule's line (drawn as a Settings row), not a name, + Add name, a saved name or Draw.
fn rule(l: Line) -> bool {
    !matches!(l, Line::Name(_) | Line::Add | Line::Saved(_) | Line::Draw)
}

/// A line of the people list: a person, a recent name or + Add name (B859a: the rules and Draw sit in the panel).
fn people_line(l: Line) -> bool {
    matches!(l, Line::Name(_) | Line::Add | Line::Saved(_))
}

/// B859a: the count, "6 players · 8-player cup · 2 byes" (doubles: "6 players · 3 teams · 4-team cup · 1 bye").
/// F68: no computer players: the lines left over are byes.
pub(super) fn count_line(e: &crate::play::tournament::Entry) -> String {
    let n = e.people_names().len();
    let s = |k: usize| if k == 1 { "" } else { "s" };
    let mut v = vec![format!("{n} player{}", s(n))];
    if e.rules.doubles {
        v.push(format!("{} team{}", e.people(), s(e.people())));
        v.push(format!("{}-team cup", e.size));
    } else {
        v.push(format!("{}-player cup", e.size));
    }
    match e.byes() {
        0 => {}
        1 => v.push("1 bye".into()),
        b => v.push(format!("{b} byes")),
    }
    v.join(" · ")
}

/// Who's playing? (B859a): the people list (one line per person, the recent names to pick, + Add name) on the left;
/// on the right the count, Singles/Doubles, the rules and Draw. Narrow, all one list. After Draw, the
/// drawn cup ([`drawn`]).
fn setup(d: &mut Draw, m: &Menu, text: &Text, area @ [x, y, w, h]: [f32; 4], hand_x: f32) {
    if let Some(c) = m.tour.preview.as_ref() {
        return drawn(d, m, c, area, hand_x);
    }
    let e = &m.tour.entry;
    let lines = m.tour_lines();
    let (wide, lx, lw, px, pw) = columns(x, w);
    d.outlined(|d| d.text("Who's playing?", lx, y, 24.0, WHITE));
    // B825: online, the lobby's code and how its relay goes, top right (over the panel when wide)
    let guest = m.tour.online && !m.net.hosting;
    // B829: a guest also sees the host's Courts, read-only, above the names (a guest's list never scrolls: its cursor
    // stays on the first line)
    let lines: Vec<Line> = if guest { [Line::Courts].into_iter().chain(lines).collect() } else { lines };
    if m.tour.online {
        let right = if wide { px + pw } else { x + w };
        super::online::corner(d, m, right, y - 2.0, 28.0, lx + d.width("Who's playing?", 24.0) + 16.0);
    }
    let names = e.people_names();
    let saved = m.tour_saved();
    let typing = m.tour.typing.as_ref();
    // the people list scrolls on the left; wide, the rest is the panel's (fixed rows)
    let listed: Vec<usize> = (0..lines.len()).filter(|&i| !wide || people_line(lines[i]) || guest).collect();
    let rects = setup_rects(d, m, &lines, area);
    if wide && !guest {
        // the panel: the count over the rules and Draw, its rows shrunk to fit any height
        let top = y + 34.0;
        d.box3([px, top, pw, COUNT_H], 12.0, [Some(INK), Some(WHITE), Some(PAPER)], 118.0);
        // the players big, the rest of the count under them
        let count = count_line(e);
        let (head, rest) = count.split_once(" · ").unwrap_or((&count, ""));
        d.text(head, px + 14.0, top + 6.0, 20.0, INK);
        super::frame::dotted(d, rest, px + 14.0, top + 34.0, 13.0, pw - 28.0, MUTED, false);
    }
    // F67: the rule whose dropdown is open, and its row
    let mut open = None;
    for &(i, rect @ [rx, ry, rw, rh]) in &rects {
        let l = lines[i];
        let on = i == m.sel && typing.is_none_or(|t| !t.2) && !guest;
        match l {
            Line::Name(k) => {
                let editing = typing.filter(|t| !t.2 && t.0 == k);
                d.box3(rect, 8.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(if on { ON } else { OFF })], 128.0);
                d.text(&format!("{}", k + 1), rx + 10.0, ry + 6.0, 14.0, if on { INK } else { [100.0; 3] });
                let s = editing.map_or_else(|| names.get(k).cloned().unwrap_or_default(), |t| format!("{}_", t.1));
                fit_text(d, &s, rx + 40.0, ry + 5.0, 16.0, rw - 80.0, if on { INK } else { WHITE });
                if !guest && !m.cup_guest_person(k) {
                    // one tap takes the person off the list
                    let xr = [rx + rw - 30.0, ry + 3.0, 24.0, rh - 6.0];
                    d.label("x", xr[0] + 12.0, ry + 4.0, 16.0, 20.0, if on { INK } else { MUTED });
                    d.hit(xr, pointer::Act::Row(i, super::Press { page: true, ..Default::default() }));
                }
            }
            Line::Add => {
                let editing = typing.filter(|t| !t.2 && t.0 == super::tour::NEW);
                d.box3(rect, 8.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(if on { ON } else { [40.0, 40.0, 48.0] })], 110.0);
                let s = editing.map_or("+ Add name".to_string(), |t| format!("{}_", t.1));
                fit_text(d, &s, rx + 40.0, ry + 5.0, 16.0, rw - 50.0, if on { INK } else { WHITE });
            }
            Line::Saved(j) => {
                // a recent name, ready to pick (the first under its heading)
                let r = if j == 0 {
                    d.outlined(|d| d.text("Recent names", rx + 4.0, ry, 13.0, WHITE));
                    [rx, ry + 16.0, rw, rh - 16.0]
                } else {
                    rect
                };
                let name = saved.get(j).map_or("", String::as_str);
                d.box3(r, 8.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(if on { ON } else { [40.0, 40.0, 48.0] })], 110.0);
                fit_text(d, &format!("+ {name}"), rx + 40.0, r[1] + 5.0, 16.0, rw - 50.0, if on { INK } else { WHITE });
            }
            Line::Draw => {
                let ready = e.ready();
                d.pill_at(rect, [INK, if on { WHITE } else { [90.0; 3] }, if ready { if on { ON } else { [96.0, 80.0, 30.0] } } else { [50.0; 3] }], 128.0);
                d.label("Draw  >", rx + rw / 2.0, ry + (rh - 22.0) / 2.0, 22.0, rw - 20.0, if on { INK } else { WHITE });
            }
            Line::Courts if guest => shown_row(d, rect, "Courts", &value(m, text, Line::Courts)),
            l => {
                // B801b: a Settings page's row: its label, the ‹ value › stepper (and its own pointer hits)
                let name = match l {
                    Line::Courts => "Courts",
                    Line::Final => "Final On",
                    Line::Sets => "Sets",
                    Line::Games => "Games",
                    Line::Format => "Matches",
                    _ => "Computer Matches",
                };
                // F67: a Settings dropdown row: ✕ (or a tap) opens its list
                let r = options::drop_row(d, rect, i, on, name, &value(m, text, l), on && m.listing.is_some());
                if on && m.listing.is_some() {
                    open = Some((l, r));
                }
            }
        }
        if !rule(l) {
            d.hit(rect, pointer::Act::Row(i, pointer::OK));
        }
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rx - 60.0 + hand_x, ry + rh / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    if names.is_empty() && !m.tour.online
        && let Some(hy) = empty_hint_top(&lines, &listed, &rects, wide, [y, h])
    {
        // the empty list says what to do
        d.outlined(|d| {
            para(d, EMPTY_HINT, lx, hy, lw, 13.0, 1, WHITE);
        });
    }
    if !wide {
        // B825: narrow, the lobby's line takes the count's place
        let foot = if m.tour.online { m.cup_page_line() } else { count_line(e) };
        d.outlined(|d| super::frame::dotted(d, &foot, lx, y + h - 18.0, 13.0, lw, WHITE, false));
    }
    // F67: the open dropdown over everything else on the page, within the page's area
    if let (Some((l, r)), Some(j)) = (open, m.listing) {
        let all = rule_choices(m, text, l);
        let now: Vec<usize> = m.tour_rule_at(l).map(|(c, _)| c).into_iter().collect();
        options::drop_box(d, &all, r, j, &now, drop_span(wide, y, h), 250.0 * super::roster::PX, &[], |_| "");
    }
    if wide && guest {
        d.box3([px, y + 34.0, pw, (h - 34.0).min(250.0)], 14.0, [Some(INK), Some(WHITE), Some(PAPER)], 118.0);
        d.text(&format!("{}-player cup", e.size), px + 16.0, y + 48.0, 24.0, INK);
        para(d, &m.cup_page_line(), px + 16.0, y + 84.0, pw - 32.0, 13.0, 3, INK);
        para(d, "This is the host's list and rules, as they set them. Each match, its players pick their characters on their own machines while the others watch.", px + 16.0, y + 136.0, pw - 32.0, 13.0, 6, MUTED);
    }
}

/// Who's playing?'s lines on view, each by its index in `lines` with its rect: the people list's (all of them narrow,
/// scrolled to the cursor's, its scroll bar drawn) and wide, the panel's rules and Draw (a guest's: all one list).
fn setup_rects(d: &mut Draw, m: &Menu, lines: &[Line], [x, y, w, h]: [f32; 4]) -> Vec<(usize, [f32; 4])> {
    let (wide, lx, lw, px, pw) = columns(x, w);
    let guest = m.tour.online && !m.net.hosting;
    let listed: Vec<usize> = (0..lines.len()).filter(|&i| !wide || people_line(lines[i]) || guest).collect();
    let hs: Vec<f32> = listed.iter().map(|&i| list_h(lines[i])).collect();
    let at_sel = listed.iter().position(|&i| i == list_row(m)).unwrap_or(0);
    let room = h - 34.0 - if wide { 0.0 } else { FOOT };
    let tops = home::scrolled(d, &hs, at_sel, y + 34.0, room, lx + lw + 6.0);
    let mut rects: Vec<(usize, [f32; 4])> = listed.iter().zip(&tops).filter_map(|(&i, t)| t.map(|ty| (i, [lx, ty, lw, list_h(lines[i]) - 4.0]))).collect();
    if wide && !guest {
        for (i, ry, tall) in panel_rows(lines, y + 34.0, h) {
            rects.push((i, [px, ry, pw, tall - 4.0]));
        }
    }
    rects
}

/// The empty people list's line.
const EMPTY_HINT: &str = "Add a name for everyone playing.";

/// Narrow, the count's line at the page's foot: the list and the empty list's line stay above it.
const FOOT: f32 = 22.0;

/// The empty list's line's top, under the last line of the list it belongs to (wide, the people list; narrow, the one
/// list, its rules and Draw too, B1090b), or `None` when that line is scrolled off or the hint wouldn't fit above
/// the page's bottom (narrow, the count's line) (B877). `rects` are the lines drawn, by their index in `lines`;
/// `listed` the lines of the scrolling list.
fn empty_hint_top(lines: &[Line], listed: &[usize], rects: &[(usize, [f32; 4])], wide: bool, [y, h]: [f32; 2]) -> Option<f32> {
    let last = *listed.iter().rfind(|&&i| !wide || people_line(lines[i]))?;
    let r = rects.iter().find(|(i, _)| *i == last)?.1;
    let top = r[1] + r[3] + 10.0;
    let bottom = y + h - if wide { 0.0 } else { FOOT };
    (top >= y + 34.0 && top + 13.0 <= bottom).then_some(top)
}

/// B1090b: where an open rule's dropdown may reach, top and bottom, leaving the count in view: narrow, above its line
/// at the foot; wide, under its box at the panel's top.
fn drop_span(wide: bool, y: f32, h: f32) -> [f32; 2] {
    if wide { [y + 34.0 + COUNT_H, y + h] } else { [y, y + h - FOOT] }
}

/// Wide, the count's box's height at the panel's top.
const COUNT_H: f32 = 58.0;

/// B1090b: Who's playing?'s rows as drawn (each line by its index in [`Menu::tour_lines`] and its rect) and the empty
/// list's line's rect, if it's drawn, and where a dropdown may reach ([`drop_span`]).
#[cfg(test)]
pub(super) fn setup_spots(m: &Menu, text: &Text) -> (Vec<(Line, [f32; 4])>, Option<[f32; 4]>, [f32; 2]) {
    let mut d = super::Draw { out: Vec::new(), text, said: String::new(), anchor: Default::default(), hits: Vec::new(), outside: None, clock: m.add.clock() };
    let [x, y, w, h] = page_area(m);
    let (wide, lx, lw, ..) = columns(x, w);
    let lines = m.tour_lines();
    let rows = setup_rects(&mut d, m, &lines, [x, y, w, h]);
    let listed: Vec<usize> = (0..lines.len()).filter(|&i| !wide || people_line(lines[i])).collect();
    let hint = (m.tour.entry.people_names().is_empty() && !m.tour.online)
        .then(|| empty_hint_top(&lines, &listed, &rows, wide, [y, h]))
        .flatten()
        .map(|hy| [lx, hy, lw, 13.0]);
    (rows.into_iter().map(|(i, r)| (lines[i], r)).collect(), hint, drop_span(wide, y, h))
}

/// B859a: the drawn cup before it starts, and Start / Re-draw / Change players. F65: shown as the cup's own bracket
/// (faces, name plates, the lines closing on the cup), the first round filled in and every later round still open.
fn drawn(d: &mut Draw, m: &Menu, c: &Cup, [x, y, w, h]: [f32; 4], hand_x: f32) {
    let lx = x + 20.0;
    let lw = w - 40.0;
    d.outlined(|d| d.text("The draw", lx, y, 24.0, WHITE));
    d.outlined(|d| super::frame::dotted(d, &count_line(&c.entry), lx + d.width("The draw", 24.0) + 20.0, y + 8.0, 13.0, lw - 160.0, WHITE, false));
    let bh = 40.0;
    draw_bracket(d, m, c, [x, y + 32.0, w, h - 32.0 - bh - 22.0], None);
    // the buttons
    let n = super::Menu::PREVIEW.len() as f32;
    let bw = ((lw - 20.0 * (n - 1.0)) / n).min(200.0);
    let bx0 = lx + (lw - bw * n - 20.0 * (n - 1.0)) / 2.0;
    let by = y + h - bh;
    for (i, s) in super::Menu::PREVIEW.iter().enumerate() {
        let on = m.sel == i;
        let r = [bx0 + i as f32 * (bw + 20.0), by, bw, bh - 4.0];
        let fill = if on { ON } else if i == 0 { [96.0, 80.0, 30.0] } else { OFF };
        d.pill_at(r, [INK, if on { WHITE } else { [90.0; 3] }, fill], 128.0);
        d.label(s, r[0] + bw / 2.0, by + 7.0, 20.0, bw - 16.0, if on { INK } else { WHITE });
        d.hit(r, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [r[0] - 56.0 + hand_x, by + (bh - 4.0) / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
}

// ---- F38 (concept K8, option A "Centre court at night"): the bracket page ----

/// The night stadium's sky, top to foot.
const SKY: [[f32; 3]; 3] = [[10.0, 13.0, 30.0], [21.5, 14.5, 42.5], [37.5, 17.5, 43.5]];
/// A bracket line still to be played along, and one a winner went along.
const LINE: [f32; 3] = [56.0, 54.0, 74.0];
const LIT: [f32; 3] = [128.0, 108.0, 37.0];
/// A winner's name plate.
const WON: [f32; 3] = [128.0, 116.0, 64.0];
/// The VS bar's fill and its small print.
const BAR: [f32; 3] = [6.0, 7.5, 19.0];
const META: [f32; 3] = [102.0, 105.0, 119.0];

/// Seconds since the menu first drew a bracket (the next match's pulse).
fn seconds() -> f32 {
    static T0: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_secs_f32()
}

/// The screen's frame with the night stadium in place of its wall.
fn night_frame(d: &mut Draw, view: [f32; 4]) {
    let from = d.out.len();
    d.frame(11, super::WALL);
    let n = d.out.len();
    night(d, view);
    let sky: Vec<_> = d.out.drain(n..).collect();
    d.out.splice(from..from + 1, sky);
}

/// The sky: deep blue to plum, a field of stars, floodlight beams fanning down from above the middle.
fn night(d: &mut Draw, [l, t0, r, b]: [f32; 4]) {
    let (w, h) = (r - l, b - t0);
    let bands = 48;
    let step = h / bands as f32;
    for k in 0..bands {
        let f = k as f32 / (bands - 1) as f32;
        let (a, z, g) = if f < 0.55 { (SKY[0], SKY[1], f / 0.55) } else { (SKY[1], SKY[2], (f - 0.55) / 0.45) };
        let c = [0, 1, 2].map(|i| a[i] + (z[i] - a[i]) * g);
        d.q(Tex::Solid, [0.0; 4], [l, t0 + step * k as f32, w, step + 1.0], c, 128.0);
    }
    let mut s = 0x2545_f491u32;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s % 10_000) as f32 / 10_000.0
    };
    for _ in 0..90 {
        let (x, y, size) = (l + rnd() * w, t0 + rnd() * h * 0.75, 0.6 + rnd() * 1.2);
        rounded(d, [x, y, size, size], size / 2.0, WHITE, 20.0 + 40.0 * rnd());
    }
    // F50: the Milky Way photo over the drawn sky (which shows if it can't be read), the beams over both
    super::backdrop::draw(d, super::backdrop::Backdrop::Night, [l, t0, r, b]);
    // the beams: two each side, from a light above the top edge, each a soft band with a brighter core
    let (cx, ay) = (l + w / 2.0, t0 - h * 0.1);
    let len = (w.max(h)) * 2.0;
    for (deg, spread) in [(31.0f32, 3.5f32), (63.0, 3.0)] {
        let (a, half) = (deg.to_radians(), (spread / 2.0).to_radians());
        let width = 2.0 * half.tan() * len / 2.0;
        for side in [-1.0, 1.0] {
            let (mx, my) = (cx + side * a.sin() * len / 2.0, ay + a.cos() * len / 2.0);
            for (k, alpha) in [(1.0, 3.0), (0.4, 4.0)] {
                let bw = width * k;
                d.q(Tex::Solid, [0.0; 4], [mx - bw / 2.0, my - len / 2.0, bw, len], WHITE, alpha);
                d.out.last_mut().unwrap().angle = -side * a;
            }
        }
    }
}

/// The bracket page: the round up next over the bracket closing in from both sides on the cup, the VS bar with Play
/// at the foot (the next match: faces, names, round, length, court), the standings table over it all on Tab.
fn standings(d: &mut Draw, m: &Menu, text: &Text, [x, y, w, h]: [f32; 4]) {
    let Some(c) = m.tour.cup.as_ref() else { return };
    let next = m.tour_next();
    let title = next.map_or("Final".to_string(), |(at, _)| c.round_name(at.0));
    d.outlined(|d| d.label(&title, x + w / 2.0, y, 22.0, w * 0.5, WHITE));
    let bar_h = 36.0;
    let bracket = [x, y + 32.0, w, h - 32.0 - bar_h - 26.0];
    draw_bracket(d, m, c, bracket, next.map(|n| n.0));
    vs_bar(d, m, c, text, [x, y + h - bar_h, w, bar_h], next);
    if m.tour.table {
        table(d, m, c, [x, y + 32.0, w, h - 32.0 - bar_h - 8.0], next.map(|n| n.0));
    }
}

/// Where each match's plate goes (by round, then match), and the cup (its centre x, top and height).
struct Places {
    plates: Vec<Vec<[f32; 4]>>,
    cup: [f32; 3],
}

/// One name's height on a plate in `places`.
fn row_h(p: &Places) -> f32 {
    p.plates.last().and_then(|r| r.first()).map_or(16.0, |r| (r[3] - 3.0) / 2.0)
}

/// The bracket laid out on `[x, y, w, h]` (always wider than tall: the menu's page area): the draw's top half closing
/// in from the left, its bottom half from the right, every round a column nearer the middle, the final in the middle
/// under the cup. The outer round's plates shrink to fit a big draw.
fn places(c: &Cup, [x, y, w, h]: [f32; 4]) -> Places {
    let rounds = c.rounds();
    let size = c.lines.len();
    let sides = rounds.saturating_sub(1).max(1) as f32;
    let fw = (w * if rounds > 3 { 0.2 } else { 0.24 }).clamp(110.0, 200.0);
    let colw = (w - fw) / 2.0 / sides;
    let pw = (colw - if colw < 110.0 { 10.0 } else { 16.0 }).min(160.0);
    let outer = (size / 4).max(1) as f32;
    let rh = ((h / outer - 10.0) / 2.0).clamp(8.0, 19.0);
    let ph = 2.0 * rh + 3.0;
    let mut plates = Vec::with_capacity(rounds);
    for r in 0..rounds - 1 {
        let n = size >> (r + 1);
        let half = n / 2;
        let slot = h / half as f32;
        plates.push(
            (0..n)
                .map(|i| {
                    let cy = y + slot * ((i % half) as f32 + 0.5);
                    let col = if i < half { x + colw * r as f32 } else { x + w - colw * (r + 1) as f32 };
                    [col + (colw - pw) / 2.0, cy - ph / 2.0, pw, ph]
                })
                .collect(),
        );
    }
    let fpw = (fw - 12.0).min(170.0);
    let cy = y + h / 2.0 + rh;
    let final_rect = [x + (w - fpw) / 2.0, cy - ph / 2.0, fpw, ph];
    let s = (cy - ph / 2.0 - y - 10.0).min(fw * 0.7).clamp(0.0, 90.0);
    let cup = [x + w / 2.0, cy - ph / 2.0 - 8.0 - s, s];
    plates.push(vec![final_rect]);
    Places { plates, cup }
}

/// A bracket line from a match's plate on to the plate of the match its winner plays next: out of its inner edge,
/// along to halfway, across to the next plate's height, and into its outer edge.
fn link(d: &mut Draw, from: [f32; 4], to: [f32; 4], rgb: [f32; 3], t: f32) {
    let mid = |r: [f32; 4]| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
    let (a, b) = (mid(from), mid(to));
    let mut seg = |p: [f32; 2], q: [f32; 2]| {
        let (x0, y0) = (p[0].min(q[0]) - t / 2.0, p[1].min(q[1]) - t / 2.0);
        d.q(Tex::Solid, [0.0; 4], [x0, y0, (p[0] - q[0]).abs() + t, (p[1] - q[1]).abs() + t], rgb, 128.0);
    };
    let (x0, x1) = if b[0] > a[0] { (from[0] + from[2], to[0]) } else { (from[0], to[0] + to[2]) };
    let xm = (x0 + x1) / 2.0;
    seg([x0, a[1]], [xm, a[1]]);
    seg([xm, a[1]], [xm, b[1]]);
    seg([xm, b[1]], [x1, b[1]]);
}

/// `s` from `x` at `size`, squeezed across (not cut) to fit `max` wide.
fn squeezed(d: &mut Draw, s: &str, x: f32, y: f32, size: f32, max: f32, rgb: [f32; 3]) {
    let w = d.width(s, size).min(max.max(1.0));
    d.label(s, x + w / 2.0, y, size, max.max(1.0), rgb);
}

/// How a name's line on a plate looks.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Plain,
    /// The next match's (pulsing gold).
    Now,
    Won,
    Lost,
    /// Not decided yet (who it might be), or a bye.
    Open,
}

/// The face beside a name: the character it played on last, else the select's "?" (not picked yet).
fn face_of(c: &Cup, e: usize) -> (Tex, [f32; 4]) {
    face_or_random(c.played.get(e).copied().flatten())
}

fn face_or_random(pick: Option<(usize, usize)>) -> (Tex, [f32; 4]) {
    match pick {
        Some((ch, _)) => (Tex::Face(Who::Disc(ch)), [0.0, 0.0, 64.0, 64.0]),
        None => (super::C02, super::RANDOM_TILE),
    }
}

/// F61: the faces beside an entrant's name: its character, or in a doubles cup the team's two (each "?" until played).
fn faces_of(c: &Cup, e: usize) -> Vec<(Tex, [f32; 4])> {
    let mut v = vec![face_of(c, e)];
    if c.doubles() {
        v.push(face_or_random(c.partners.get(e).copied().flatten()));
    }
    v
}

/// F61: how far a team's second face sits from its first, for faces `size` across (they overlap a little).
const PAIR_STEP: f32 = 0.7;

/// F61: an entrant's faces centred at `[x, y]`, the second (a doubles team's) `dir` of the first (−1 left, +1 right);
/// the width they take past one face.
fn pair_frames(d: &mut Draw, faces: &[(Tex, [f32; 4])], [x, y]: [f32; 2], size: f32, dir: f32, tint: [f32; 3]) -> f32 {
    for (k, &f) in faces.iter().enumerate().rev() {
        face_frame(d, f, x + dir * k as f32 * size * PAIR_STEP, y, size, tint);
    }
    faces.len().saturating_sub(1) as f32 * size * PAIR_STEP
}

/// One name's line: a rounded plate, the face, the name and what it won.
fn name_line(d: &mut Draw, rect: [f32; 4], faces: &[(Tex, [f32; 4])], words: &str, score: Option<(String, bool)>, look: Look) {
    let [x, y, w, h] = rect;
    let r = h / 2.0;
    match look {
        Look::Now => {
            let p = 0.5 + 0.5 * (seconds() * 4.0).sin();
            rounded(d, [x - 3.0, y - 3.0, w + 6.0, h + 6.0], r + 3.0, LIT, 30.0 + 60.0 * p);
            rounded(d, [x - 1.5, y - 1.5, w + 3.0, h + 3.0], r + 1.5, LIT, 128.0);
            rounded(d, rect, r, PAPER, 128.0);
        }
        Look::Plain => rounded(d, rect, r, PAPER, 122.0),
        Look::Won => rounded(d, rect, r, WON, 128.0),
        Look::Lost => rounded(d, rect, r, PAPER, 64.0),
        Look::Open => {
            rounded(d, rect, r, WHITE, 20.0);
            dashed(d, rect, r, 1.0, 4.0, [96.0, 94.0, 110.0]);
        }
    }
    let mut tx = x + r * 0.7;
    if !faces.is_empty() {
        let more = pair_frames(d, faces, [x + r + 0.5, y + r], h - 2.0, 1.0, if look == Look::Lost { [80.0; 3] } else { WHITE });
        tx = x + h + 3.0 + more;
    }
    let ts = h * if look == Look::Open { 0.55 } else { 0.62 };
    let ink = match look {
        Look::Lost => FADED,
        Look::Open => WHITE,
        _ => INK,
    };
    let mut room = x + w - r * 0.6 - tx;
    if let Some((s, won)) = score {
        let sw = d.width(&s, ts);
        d.text(&s, x + w - r * 0.7 - sw, y + (h - ts) / 2.0, ts, if won { INK } else { FADED });
        room -= sw + 4.0;
    }
    squeezed(d, words, tx, y + (h - ts) / 2.0, ts, room, ink);
}

/// The bracket: every match's plate (faces, names and what each won, the winners gold, the losers faded, the next
/// match pulsing), the lines between them (gold where a winner went on), the cup glowing over the final.
fn draw_bracket(d: &mut Draw, m: &Menu, c: &Cup, area: [f32; 4], next: Option<(usize, usize)>) {
    let p = places(c, area);
    let rounds = c.rounds();
    let rh = row_h(&p);
    let reveal = m.tour.revealed.map_or(f32::MAX, |t| crate::bug_record::instant().duration_since(t).as_secs_f32());
    let won = |r: usize, i: usize| c.results[r][i].is_some_and(|s| !s.bye);
    // the lines: the plain ones first, the gold over them
    for gold in [false, true] {
        for r in 0..rounds - 1 {
            for (i, &from) in p.plates[r].iter().enumerate() {
                if won(r, i) == gold {
                    let (rgb, t) = if gold { (LIT, 2.0) } else { (LINE, 1.2) };
                    link(d, from, p.plates[r + 1][i / 2], rgb, t);
                }
            }
        }
    }
    // the cup over the final, in its glow
    let [cx, cy, s] = p.cup;
    if s > 8.0 {
        let lit = c.champion().is_some();
        for (k, g) in [1.0, 0.7, 0.45].into_iter().enumerate() {
            let rad = s * g;
            rounded(d, [cx - rad, cy + s * 0.4 - rad, rad * 2.0, rad * 2.0], rad, LIT, if lit { 10.0 } else { 5.0 } + 4.0 * k as f32);
        }
        super::arena::trophy(d, cx, cy, s);
    }
    for r in 0..rounds {
        for (i, &rect) in p.plates[r].iter().enumerate() {
            let sc = c.results[r][i];
            for s in 0..2 {
                let line = [rect[0], rect[1] + (rh + 3.0) * s as f32, rect[2], rh];
                match c.side(r, i, s) {
                    Side::In(e) => {
                        if r == 0 && reveal < DROP * (2 * i + s) as f32 {
                            name_line(d, line, &[], "", None, Look::Plain);
                            continue;
                        }
                        let look = match sc {
                            Some(sc) if sc.bye => Look::Plain,
                            Some(sc) if sc.winner == s => Look::Won,
                            Some(_) => Look::Lost,
                            None if next == Some((r, i)) => Look::Now,
                            None => Look::Plain,
                        };
                        let score = sc.filter(|sc| !sc.bye).map(|sc| (sc.won[s].to_string(), sc.winner == s));
                        name_line(d, line, &faces_of(c, e), &c.name(e), score, look);
                    }
                    Side::Bye => name_line(d, line, &[], "Bye", None, Look::Open),
                    Side::Open => {
                        let at = (r - 1, 2 * i + s);
                        let words = match c.sides(at.0, at.1) {
                            [Side::In(a), Side::In(b)] => format!("{} or {}", c.name(a), c.name(b)),
                            _ => format!("Winner of {}", c.match_name(at).to_lowercase()),
                        };
                        name_line(d, line, &[], &words, None, Look::Open);
                    }
                }
            }
        }
    }
}

/// The VS bar: the next match's two faces and names, its round, length and court, and Play (the cup won: the
/// champion and on to their page); the count or who should grab a controller over it.
fn vs_bar(d: &mut Draw, m: &Menu, c: &Cup, text: &Text, [x, y, w, h]: [f32; 4], next: Option<((usize, usize), [usize; 2])>) {
    let bw = w.min(620.0);
    let bx = x + (w - bw) / 2.0;
    let fs = h - 10.0;
    let r = &c.entry.rules;
    let meta = next.map(|(at, _)| {
        let court = c.court(at).map_or("Random court".to_string(), |k| m.court_short(text, k));
        let sets = if r.sets == 1 { "1 set".to_string() } else { format!("best of {} sets", r.sets) };
        format!("{} · {sets} of {} games · {court}", c.match_name(at), r.games)
    });
    let roomy = bw >= 480.0;
    let hint = match next {
        Some((_, [a, b])) => {
            let people: Vec<String> = [a, b].iter().filter(|&&e| c.entry.entrants[e].human()).map(|&e| c.name(e)).collect();
            if let Some(h) = m.cup_hint() {
                h
            } else if m.tour.skipping.is_some() {
                "Playing it out...".to_string()
            } else {
                let start = match m.tour.start_at {
                    Some(t) => format!("Starts in {}", t.saturating_duration_since(crate::bug_record::instant()).as_secs() + 1),
                    None => "Play when ready".into(),
                };
                let two = if r.doubles { "two computer teams" } else { "two computer players" };
                match people.len() {
                    0 if r.cpu == CpuMatches::Skip => format!("{start}: {two}, played out unseen"),
                    0 => format!("{start}: {two}"),
                    1 => format!("{start}. {}: grab a controller", people[0]),
                    _ => format!("{start}. Grab a controller each"),
                }
            }
        }
        None => m.cup_hint().unwrap_or_default(),
    };
    let hint = match (&meta, roomy) {
        (Some(meta), false) => format!("{meta} · {hint}"),
        _ => hint,
    };
    d.outlined(|d| d.label(&hint, x + w / 2.0, y - 20.0, 12.0, w, WHITE));
    rounded(d, [bx, y, bw, h], h / 2.0, LIT, 128.0);
    rounded(d, [bx + 2.0, y + 2.0, bw - 4.0, h - 4.0], h / 2.0 - 2.0, BAR, 124.0);
    let pw = 86.0;
    let play = [bx + bw - pw - 5.0, y + 5.0, pw, h - 10.0];
    let ty = y + (h - 15.0) / 2.0;
    let pill = |d: &mut Draw, words: &str, live: bool| {
        rounded(d, play, play[3] / 2.0, if live { LIT } else { [60.0; 3] }, 128.0);
        d.label(words, play[0] + pw / 2.0, play[1] + (play[3] - 15.0) / 2.0, 15.0, pw - 12.0, INK);
        if live && !m.tour.table {
            d.hit(play, pointer::Act::Row(0, pointer::OK));
        }
    };
    match next {
        Some((_, [a, b])) => {
            let mw = match &meta {
                Some(t) if roomy => d.width(t, 11.0).min(bw * 0.34),
                _ => 0.0,
            };
            let vsw = 40.0;
            // F61: a doubles team's two faces each side
            let more = if c.doubles() { fs * PAIR_STEP } else { 0.0 };
            let nw = ((play[0] - 8.0 - mw - (bx + 8.0) - 2.0 * (fs + more) - vsw - 16.0) / 2.0).max(10.0);
            let fa = bx + 8.0 + fs / 2.0;
            pair_frames(d, &faces_of(c, a), [fa, y + h / 2.0], fs, 1.0, WHITE);
            let na = fa + more + fs / 2.0 + 4.0 + nw / 2.0;
            d.label(&c.name(a), na, ty - 1.0, 17.0, nw, WHITE);
            let vx = na + nw / 2.0 + vsw / 2.0;
            d.label("VS", vx, ty - 2.0, 20.0, vsw, LIT);
            let nb = vx + vsw / 2.0 + nw / 2.0;
            d.label(&c.name(b), nb, ty - 1.0, 17.0, nw, WHITE);
            pair_frames(d, &faces_of(c, b), [nb + nw / 2.0 + 4.0 + more + fs / 2.0, y + h / 2.0], fs, -1.0, WHITE);
            if let Some(meta) = meta.filter(|_| roomy) {
                squeezed(d, &meta, play[0] - 8.0 - mw, y + (h - 11.0) / 2.0, 11.0, mw, META);
            }
            if m.tour.skipping.is_some() {
                pill(d, "Playing...", false);
            } else {
                pill(d, "Play >", true);
            }
        }
        None => {
            let Some(e) = c.champion() else { return };
            let more = pair_frames(d, &faces_of(c, e), [bx + 8.0 + fs / 2.0, y + h / 2.0], fs, 1.0, WHITE);
            let left = bx + 16.0 + fs + more;
            d.label(&format!("{} wins the cup!", c.name(e)), (left + play[0]) / 2.0, ty - 1.0, 17.0, play[0] - left - 8.0, LIT);
            pill(d, "Champion >", true);
        }
    }
}

/// The standings table over the bracket (Tab): the last result, the match count, the rules, then everyone (the ones
/// still in first, then by wins and games) with their wins, losses and games.
fn table(d: &mut Draw, m: &Menu, c: &Cup, [x, y, w, h]: [f32; 4], next: Option<(usize, usize)>) {
    let pw = w.min(440.0);
    let px = x + (w - pw) / 2.0;
    d.box3([px, y, pw, h], 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 124.0);
    let (ix, iw) = (px + 16.0, pw - 32.0);
    let mut cy = y + 12.0;
    d.label("Standings", px + pw / 2.0, cy, 20.0, iw, INK);
    cy += 26.0;
    if let Some(at) = next {
        let (n, all) = c.number(at);
        d.label(&format!("MATCH {n} OF {all} NEXT"), px + pw / 2.0, cy, 10.0, iw, MUTED);
        cy += 16.0;
    }
    if let Some(at) = c.last
        && let Some(sc) = c.results[at.0][at.1]
        && let (Side::In(a), Side::In(b)) = (c.side(at.0, at.1, sc.winner), c.side(at.0, at.1, 1 - sc.winner))
    {
        fit_text(d, &format!("LAST RESULT · {}", c.match_name(at).to_uppercase()), ix, cy, 10.0, iw, MUTED);
        fit_text(d, &format!("{} beat {} {}-{}", c.name(a), c.name(b), sc.won[sc.winner], sc.won[1 - sc.winner]), ix, cy + 13.0, 14.0, iw, INK);
        cy += 36.0;
    }
    let r = &c.entry.rules;
    let sets = if r.sets == 1 { "1 set".to_string() } else { format!("best of {} sets", r.sets) };
    let saved = if m.tour.online { "" } else { " · saved" };
    fit_text(d, &format!("{sets} · {} games · still in {} of {}{saved}", r.games, c.still_in(), c.entry.size), ix, cy, 10.0, iw, MUTED);
    cy += 18.0;
    let mut t = c.table();
    t.retain(|row| row.entrant < c.entry.entrants.len());
    t.sort_by_key(|row| (row.out, -row.won, row.lost, -(row.games[0] - row.games[1])));
    let room = y + h - 10.0 - cy;
    let rh = (room / (t.len() + 1) as f32).min(18.0);
    if rh < 8.0 {
        return;
    }
    let ts = rh - 4.0;
    let col = |k: f32| ix + iw - k;
    let head = |d: &mut Draw, s: &str, at: f32, y: f32| {
        let sw = d.width(s, ts);
        d.text(s, at - sw, y, ts, MUTED);
    };
    head(d, "W", col(78.0), cy);
    head(d, "L", col(56.0), cy);
    head(d, "GAMES", col(0.0), cy);
    for (k, row) in t.iter().enumerate() {
        let ry = cy + rh * (k + 1) as f32;
        let rgb = if row.out { FADED } else { INK };
        let fx = ix + ts / 2.0;
        face_frame(d, face_of(c, row.entrant), fx, ry + ts / 2.0, ts + 2.0, if row.out { [80.0; 3] } else { WHITE });
        fit_text(d, &c.name(row.entrant), ix + ts + 6.0, ry, ts, iw - 106.0 - ts, rgb);
        for (s, at) in [(row.won.to_string(), 78.0), (row.lost.to_string(), 56.0), (format!("{}-{}", row.games[0], row.games[1]), 0.0)] {
            let sw = d.width(&s, ts);
            d.text(&s, col(at) - sw, ry, ts, rgb);
        }
    }
}

/// Champion!: the winner, the cup's size and the road there; Same names, new draw or Main menu.
fn champion(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4], hand_x: f32) {
    let Some(c) = m.tour.cup.as_ref() else { return };
    let Some(e) = c.champion() else { return };
    let bw = w.min(420.0);
    let bx = x + (w - bw) / 2.0;
    let road = c.road(e);
    let bh = (150.0 + 18.0 * road.len() as f32 + 90.0).min(h);
    let by = y + (h - bh) / 2.0;
    d.box3([bx, by, bw, bh], 16.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    d.label("Champion!", x + w / 2.0, by + 12.0, 34.0, bw - 30.0, GOLD);
    // F61: a doubles team's two faces side by side
    let picks = c.faces(e);
    let half = picks.len().saturating_sub(1) as f32 * 44.0 * PAIR_STEP / 2.0;
    let faces: Vec<_> = picks.into_iter().map(|p| face_or_random(Some(p))).collect();
    pair_frames(d, &faces, [x + w / 2.0 - half, by + 78.0], 44.0, 1.0, WHITE);
    d.label(&c.name(e), x + w / 2.0, by + 104.0, 22.0, bw - 30.0, INK);
    d.label(&format!("{}-player cup", c.entry.size), x + w / 2.0, by + 130.0, 12.0, bw - 30.0, MUTED);
    let mut ry = by + 152.0;
    for (r, o, won) in road {
        let s = format!("{} · {} {}-{}", c.round_name(r).trim_end_matches('s'), c.name(o), won[0], won[1]);
        d.label(&s, x + w / 2.0, ry, 12.0, bw - 30.0, INK);
        ry += 18.0;
    }
    let pw = (bw - 48.0) / 2.0;
    for (i, &words) in m.cup_champion_rows().unwrap_or(&["Same names, new draw", "Main menu"]).iter().enumerate() {
        let rect = [bx + 16.0 + (pw + 16.0) * i as f32, by + bh - 46.0, pw, 30.0];
        let on = m.sel == i;
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        d.label(words, rect[0] + pw / 2.0, rect[1] + 7.0, 13.0, pw - 12.0, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rect[0] - 40.0 + hand_x, rect[1] - 1.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
}

/// The computer-match pop-up: the person plays it after all, watch the computer play it, or skip to its result.
fn ask(d: &mut Draw, m: &Menu, hand_x: f32) {
    let (Some(c), Some((at, [a, b]))) = (m.tour.cup.as_ref(), m.tour_next()) else { return };
    d.popup(Some(pointer::press(|k| k.back = true)));
    d.anchor = super::Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 70.0);
    d.anchor = super::Anchor::Centre;
    let pills = m.ask_pills();
    let person = [a, b].into_iter().find(|&e| c.entry.entrants[e].human()).map(|e| c.name(e).to_string());
    let (bw, bh) = (440.0, 170.0);
    let (bx, by) = (320.0 - bw / 2.0, 224.0 - bh / 2.0);
    d.box3([bx, by, bw, bh], 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 128.0);
    d.label(&c.match_name(at).to_uppercase(), 320.0, by + 12.0, 12.0, bw - 30.0, MUTED);
    d.label(&format!("{} vs {}", c.name(a), c.name(b)), 320.0, by + 30.0, 22.0, bw - 30.0, INK);
    let words = match &person {
        Some(p) => format!("{p} isn't here? Let the computer play for {p}, or skip straight to the result."),
        None => "Two computer players: play it yourself, watch them play it out, or skip straight to the result.".into(),
    };
    para(d, &words, bx + 20.0, by + 64.0, bw - 40.0, 13.0, 3, MUTED);
    let n = pills.len() as f32;
    let pw = (bw - 32.0 - 10.0 * (n - 1.0)) / n;
    for (i, p) in pills.iter().enumerate() {
        let rect = [bx + 16.0 + (pw + 10.0) * i as f32, by + bh - 44.0, pw, 30.0];
        let on = m.tour.ask_sel == i;
        let words = match p {
            // F90: a computer players' match: someone takes a seat on the select
            Pill::Plays => person.as_deref().map_or("Play it".into(), |p| format!("{p} plays")),
            Pill::Watch => "Watch it".into(),
            Pill::Skip => "Skip to result".into(),
        };
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        d.label(&words, rect[0] + pw / 2.0, rect[1] + 7.0, 13.0, pw - 10.0, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rect[0] - 30.0 + hand_x, rect[1] - 1.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
}

/// F60: the Quit the cup? pop-up, laid out as the in-match quit's (`menu.rs`): its question over a column of pills in
/// the pause dialog's colours, the chosen one's note under them; centred on the view at any aspect.
fn quit(d: &mut Draw, sel: usize, hand_x: f32) {
    quit_popup(d, sel, hand_x, "Quit the cup?", ["Keep this cup to continue later", "End this cup and delete its save", "Back to the standings"]);
}

/// The quit pop-up with its question and each choice's note ([`QUIT_CHOICES`] order): the cup's, and the Gauntlet's
/// (B832a).
pub(super) fn quit_popup(d: &mut Draw, sel: usize, hand_x: f32, title: &str, notes: [&str; 3]) {
    use crate::play::menu::{CHOSEN, PANEL, UNCHOSEN};
    d.popup(Some(pointer::press(|k| k.back = true)));
    d.anchor = super::Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 70.0);
    d.anchor = super::Anchor::Centre;
    // the in-match dialog's box: 320 wide, 288×32 pills 40 apart under the title, the note, 20 px under it
    let (bw, first, step, ph, note_h) = (320.0, 46.0, 40.0, 32.0, 15.0);
    let end = first + step * QUIT_CHOICES.len() as f32 - (step - ph);
    let bh = end + 6.0 + note_h + 20.0;
    let (bx, by) = (320.0 - bw / 2.0, 224.0 - bh / 2.0);
    d.box3([bx, by, bw, bh], 16.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
    d.label(title, 320.0, by + 14.0, 20.0, bw - 32.0, WHITE);
    let sel = sel.min(QUIT_CHOICES.len() - 1);
    for (i, c) in QUIT_CHOICES.iter().enumerate() {
        let rect = [bx + 16.0, by + first + step * i as f32, 288.0, ph];
        let on = sel == i;
        let words = match c {
            QuitChoice::Save => "Save and Quit",
            QuitChoice::Drop => "Quit without Saving",
            QuitChoice::Cancel => "Cancel",
        };
        d.pill_at(rect, [INK, WHITE, if on { CHOSEN } else { UNCHOSEN }], 128.0);
        d.label(words, rect[0] + rect[2] / 2.0, rect[1] + 8.0, 16.0, 160.0, if on { WHITE } else { UNCHOSEN.map(|c| c + 34.0) });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rect[0] - 48.0 + hand_x, rect[1] + 8.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    let note = notes[sel];
    d.label(note, 320.0, by + end + 6.0, 12.0, bw - 32.0, UNCHOSEN.map(|c| c + 24.0));
}
