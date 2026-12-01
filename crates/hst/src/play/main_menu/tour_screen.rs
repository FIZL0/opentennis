//! F8: Tournament mode's pages laid out (the person's mockup v3), kept apart from the cup and its flow (`tour.rs`,
//! `play::tournament`) as the look may still change. Every page lays out on the view's width and height (`Grid`):
//! wide, the list or bracket beside its panel; narrow, one over the other.

use web_time::Instant;

use super::home::{self, MUTED, OFF, ON, PAPER, fit_text, para};
use super::tour::{DROP, Line, Page, Pill};
use super::{Draw, GOLD, INK, Menu, Tex, Text, WHITE, Who, face_frame, osk, pointer};
use crate::play::tournament::{Cup, CpuMatches, Side};

/// A faded (knocked out) name's ink.
const FADED: [f32; 3] = [80.0, 76.0, 86.0];
/// The next match's glow.
const GLOW: [f32; 3] = [128.0, 116.0, 50.0];

pub(super) fn layout(d: &mut Draw, m: &Menu, text: &Text, hand_x: f32) {
    d.frame(11, super::WALL);
    let (top, foot) = home::span(&m.grid);
    let area = [m.grid.view[0] + 20.0, top, m.grid.view[2] - m.grid.view[0] - 40.0, foot - top];
    match m.tour.page {
        Page::Setup => setup(d, m, text, area, hand_x),
        Page::Standings => standings(d, m, text, area),
        Page::Champion => champion(d, m, area, hand_x),
    }
    if m.tour.ask.is_some() {
        ask(d, m, hand_x);
    }
    if let Some((_, t, true)) = &m.tour.typing {
        osk::draw(d, t, m.sel, hand_x, osk::Look { title: Some("Player's name"), space: "Space", done: "Next name", full: t.chars().count() >= crate::play::tournament::NAME_MAX });
    }
}

/// A rule's value in words.
fn value(m: &Menu, text: &Text, l: Line) -> String {
    let e = &m.tour.entry;
    let r = &e.rules;
    let court = |c: Option<usize>, none: &str| c.map_or(none.to_string(), |c| m.court_short(text, c));
    match l {
        Line::Size => format!("{}", e.size),
        Line::Courts => court(r.court, "Random each round"),
        Line::Final => court(r.final_court, "Random"),
        Line::Sets => format!("{}", r.sets),
        Line::Games => format!("{}", r.games),
        Line::Cpu => r.cpu.word().to_string(),
        _ => String::new(),
    }
}

/// Who's playing?: the names, one to a line (past them, up to the draw size, Computer), + Add name, the rules, Draw.
fn setup(d: &mut Draw, m: &Menu, text: &Text, [x, y, w, h]: [f32; 4], hand_x: f32) {
    let e = &m.tour.entry;
    let lines = m.tour_lines();
    let wide = w >= 520.0;
    let lw = if wide { (w * 0.56).min(360.0) } else { w.min(420.0) };
    let lx = if wide { x + 40.0 } else { x + (w - lw) / 2.0 };
    d.outlined(|d| d.text("Who's playing?", lx, y, 24.0, WHITE));
    let foot = format!("{} name{} · {} computer player{}{}", e.people(), if e.people() == 1 { "" } else { "s" }, e.computers(), if e.computers() == 1 { "" } else { "s" }, match e.byes() {
        0 => String::new(),
        1 => " · 1 bye".into(),
        n => format!(" · {n} byes"),
    });
    let room = h - 34.0 - 22.0;
    let hs: Vec<f32> = lines.iter().map(|l| if matches!(l, Line::Name(_) | Line::Add | Line::Saved(_)) { 28.0 } else if *l == Line::Draw { 44.0 } else { 32.0 }).collect();
    let tops = home::scrolled(d, &hs, m.sel, y + 34.0, room, lx + lw + 6.0);
    let typing = m.tour.typing.as_ref();
    let saved = m.tour_saved();
    for (i, (l, at)) in lines.iter().zip(&tops).enumerate() {
        let Some(ry) = *at else { continue };
        let on = i == m.sel && m.tour.typing.as_ref().is_none_or(|t| !t.2);
        let rh = hs[i] - 4.0;
        let rect = [lx, ry, lw, rh];
        match *l {
            Line::Name(k) => {
                let ent = &e.entrants[k];
                let editing = typing.filter(|t| !t.2 && (t.0 == k || t.0 == super::tour::NEW && !ent.human() && e.entrants.iter().position(|x| !x.human()) == Some(k)));
                d.box3(rect, 8.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(if on { ON } else { OFF })], 128.0);
                d.text(&format!("{}", k + 1), lx + 10.0, ry + 5.0, 14.0, if on { INK } else { [100.0; 3] });
                match editing {
                    Some(t) => fit_text(d, &format!("{}_", t.1), lx + 40.0, ry + 4.0, 16.0, lw - 50.0, if on { INK } else { WHITE }),
                    None if ent.human() => fit_text(d, &ent.name, lx + 40.0, ry + 4.0, 16.0, lw - 50.0, if on { INK } else { WHITE }),
                    None => fit_text(d, "Computer", lx + 40.0, ry + 5.0, 14.0, lw - 50.0, if on { MUTED } else { [90.0; 3] }),
                }
            }
            Line::Add => {
                let editing = typing.filter(|t| !t.2 && t.0 == super::tour::NEW && e.computers() == 0);
                d.box3(rect, 8.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(if on { ON } else { [40.0, 40.0, 48.0] })], 110.0);
                let s = editing.map_or("+ Add name".to_string(), |t| format!("{}_", t.1));
                fit_text(d, &s, lx + 40.0, ry + 4.0, 16.0, lw - 50.0, if on { INK } else { WHITE });
            }
            Line::Saved(j) => {
                // a saved name, ready to pick
                let name = saved.get(j).map_or("", String::as_str);
                d.box3(rect, 8.0, [Some(INK), Some(if on { WHITE } else { [70.0; 3] }), Some(if on { ON } else { [40.0, 40.0, 48.0] })], 110.0);
                fit_text(d, &format!("+ {name}"), lx + 40.0, ry + 4.0, 16.0, lw - 50.0, if on { INK } else { WHITE });
            }
            Line::Draw => {
                let ready = e.ready();
                d.pill_at(rect, [INK, if on { WHITE } else { [90.0; 3] }, if ready { if on { ON } else { [96.0, 80.0, 30.0] } } else { [50.0; 3] }], 128.0);
                d.label("Draw  >", lx + lw / 2.0, ry + 8.0, 22.0, lw - 20.0, if on { INK } else { WHITE });
            }
            l => {
                let name = match l {
                    Line::Size => "Draw size",
                    Line::Courts => "Courts",
                    Line::Final => "Final on",
                    Line::Sets => "Sets",
                    Line::Games => "Games",
                    _ => "Computer matches",
                };
                d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
                fit_text(d, &name.to_uppercase(), lx + 16.0, ry + 8.0, 13.0, lw * 0.45, if on { INK } else { [100.0; 3] });
                let v = format!("<  {}  >", value(m, text, l));
                let vw = d.width(&v, 15.0).min(lw * 0.5);
                fit_text(d, &v, lx + lw - 16.0 - vw, ry + 7.0, 15.0, lw * 0.5, if on { INK } else { WHITE });
            }
        }
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [lx - 60.0 + hand_x, ry + rh / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    d.outlined(|d| fit_text(d, &foot, lx, y + h - 18.0, 13.0, lw, WHITE));
    if wide {
        let px = lx + lw + 30.0;
        let pw = (x + w - px).min(300.0);
        if pw < 150.0 {
            return;
        }
        d.box3([px, y + 34.0, pw, (h - 34.0).min(250.0)], 14.0, [Some(INK), Some(WHITE), Some(PAPER)], 118.0);
        d.text(&format!("{}-player cup", e.size), px + 16.0, y + 48.0, 24.0, INK);
        let words = "Pick a saved name, or type a new one, Enter, then the next. The lines past the last name are computer players. Everyone gets a random character at the draw and keeps it for the cup; the matches then play one after another.";
        para(d, words, px + 16.0, y + 84.0, pw - 32.0, 13.0, 9, MUTED);
    }
}

/// The Standings: the bracket (finished matches with what each side won, the losers faded, the next match glowing),
/// the table (wins, losses, games), the last result and the next match.
fn standings(d: &mut Draw, m: &Menu, text: &Text, [x, y, w, h]: [f32; 4]) {
    let Some(c) = m.tour.cup.as_ref() else { return };
    let next = m.tour_next();
    let title = next.map_or("Final".to_string(), |(at, _)| c.round_name(at.0));
    d.outlined(|d| d.text(&title, x + 40.0, y, 24.0, WHITE));
    if let Some((at, _)) = next {
        let (n, all) = c.number(at);
        let s = format!("Match {n} of {all}");
        let sw = d.width(&s, 15.0);
        d.outlined(|d| d.text(&s, x + w - sw, y + 6.0, 15.0, WHITE));
    }
    let y = y + 34.0;
    let h = h - 34.0;
    let wide = w >= 560.0;
    let (bracket, panel) = if wide {
        let pw = (w * 0.36).clamp(220.0, 300.0);
        ([x, y, w - pw - 16.0, h], [x + w - pw, y, pw, h])
    } else {
        let bh = (h * 0.5).max(150.0);
        ([x, y, w, bh], [x, y + bh + 10.0, w, h - bh - 10.0])
    };
    draw_bracket(d, m, c, text, bracket, next.map(|n| n.0));
    side_panel(d, m, c, text, panel, next);
}

fn draw_bracket(d: &mut Draw, m: &Menu, c: &Cup, text: &Text, [x, y, w, h]: [f32; 4], next: Option<(usize, usize)>) {
    let rounds = c.rounds();
    let gap = 14.0;
    let cw = (w - gap * (rounds as f32 - 1.0)) / rounds as f32;
    let size = c.lines.len();
    let reveal = m.tour.revealed.map_or(f32::MAX, |t| Instant::now().duration_since(t).as_secs_f32());
    // the final's court over its column
    let fy = y;
    let court = c.court((rounds - 1, 0)).map_or("Random court".to_string(), |k| m.court_short(text, k));
    fit_text(d, &format!("Final · {court}"), x + (cw + gap) * (rounds as f32 - 1.0), fy, 10.0, cw, WHITE);
    let (y, h) = (y + 16.0, h - 16.0);
    for r in 0..rounds {
        let n = size >> (r + 1);
        let slot = h / n as f32;
        let bh = (slot - 4.0).min(34.0);
        let bx = x + (cw + gap) * r as f32;
        let ts = (bh / 2.0 - 3.0).min(11.0);
        for i in 0..n {
            let cy = y + slot * (i as f32 + 0.5);
            let rect = [bx, cy - bh / 2.0, cw, bh];
            let glow = next == Some((r, i));
            d.box3(rect, 5.0, [Some(INK), Some(if glow { GOLD } else { [60.0; 3] }), Some(if glow { GLOW } else { PAPER })], 128.0);
            let sc = c.results[r][i];
            for s in 0..2 {
                let ty = rect[1] + 2.0 + (bh / 2.0) * s as f32;
                let (words, rgb) = match c.side(r, i, s) {
                    Side::In(e) => {
                        let lost = sc.is_some_and(|sc| sc.winner != s);
                        let shown = r > 0 || reveal >= DROP * (2 * i + s) as f32;
                        (if shown { c.name(e).to_string() } else { String::new() }, if lost { FADED } else { INK })
                    }
                    Side::Bye => ("Bye".into(), FADED),
                    Side::Open => {
                        let (k, _) = c.number((r - 1, 2 * i + s));
                        (format!("Winner of match {k}"), FADED)
                    }
                };
                fit_text(d, &words, rect[0] + 5.0, ty, ts, cw - 26.0, rgb);
                if let Some(sc) = sc.filter(|sc| !sc.bye) {
                    let v = sc.won[s].to_string();
                    let vw = d.width(&v, ts);
                    d.text(&v, rect[0] + cw - 6.0 - vw, ty, ts, if sc.winner == s { INK } else { FADED });
                }
            }
            if r + 1 < rounds {
                // the line on to the next round's match
                let nx = bx + cw;
                d.q(Tex::Solid, [0.0; 4], [nx, cy - 0.75, gap / 2.0, 1.5], WHITE, 100.0);
                if i % 2 == 0 {
                    d.q(Tex::Solid, [0.0; 4], [nx + gap / 2.0 - 0.75, cy, 1.5, slot], WHITE, 100.0);
                    d.q(Tex::Solid, [0.0; 4], [nx + gap / 2.0, cy + slot / 2.0 - 0.75, gap / 2.0, 1.5], WHITE, 100.0);
                }
            } else {
                trophy(d, bx + cw / 2.0, cy + bh / 2.0 + 8.0, c.champion().is_some());
            }
        }
    }
}

/// A small cup under the final.
fn trophy(d: &mut Draw, cx: f32, y: f32, won: bool) {
    let rgb = if won { GOLD } else { [96.0, 84.0, 40.0] };
    d.box3([cx - 11.0, y, 22.0, 14.0], 6.0, [Some(INK), None, Some(rgb)], 128.0);
    d.q(Tex::Solid, [0.0; 4], [cx - 2.0, y + 14.0, 4.0, 5.0], rgb, 128.0);
    d.box3([cx - 8.0, y + 19.0, 16.0, 5.0], 2.0, [Some(INK), None, Some(rgb)], 128.0);
}

fn side_panel(d: &mut Draw, m: &Menu, c: &Cup, text: &Text, [x, y, w, h]: [f32; 4], next: Option<((usize, usize), [usize; 2])>) {
    d.box3([x, y, w, h], 14.0, [Some(INK), Some(WHITE), Some(PAPER)], 118.0);
    let (ix, iw) = (x + 14.0, w - 28.0);
    let mut cy = y + 12.0;
    if let Some(at) = c.last
        && let Some(sc) = c.results[at.0][at.1]
        && let (Side::In(a), Side::In(b)) = (c.side(at.0, at.1, sc.winner), c.side(at.0, at.1, 1 - sc.winner))
    {
        fit_text(d, &format!("LAST RESULT · {}", c.match_name(at).to_uppercase()), ix, cy, 10.0, iw, MUTED);
        fit_text(d, &format!("{} beat {} {}-{}", c.name(a), c.name(b), sc.won[sc.winner], sc.won[1 - sc.winner]), ix, cy + 13.0, 14.0, iw, INK);
        cy += 36.0;
    }
    if let Some((at, [a, b])) = next {
        fit_text(d, &format!("NEXT MATCH · {}", c.match_name(at).to_uppercase()), ix, cy, 10.0, iw, MUTED);
        let court = c.court(at).map_or("Random court".to_string(), |k| m.court_short(text, k));
        fit_text(d, &court, ix, cy + 12.0, 11.0, iw, MUTED);
        let fs = 34.0;
        // F10: each side's character from their last match (picked again on the select before this one)
        for (e, fx) in [(a, ix + fs / 2.0), (b, ix + iw - fs / 2.0)] {
            if let Some((ch, _)) = c.played.get(e).copied().flatten() {
                face_frame(d, (Tex::Face(Who::Disc(ch)), [0.0, 0.0, 64.0, 64.0]), fx, cy + 28.0 + fs / 2.0, fs, WHITE);
            }
        }
        let vs = format!("{}  VS  {}", c.name(a), c.name(b));
        d.label(&vs, x + w / 2.0, cy + 38.0, 14.0, iw - 2.0 * fs - 8.0, INK);
        cy += 28.0 + fs + 6.0;
        let r = &c.entry.rules;
        let people: Vec<String> = [a, b].iter().filter(|&&e| c.entry.entrants[e].human()).map(|&e| c.name(e)).collect();
        let hint = if let Some(h) = m.cup_hint() {
            h
        } else if m.tour.skipping.is_some() {
            "Playing it out...".to_string()
        } else {
            let start = match m.tour.start_at {
                Some(t) => format!("Starts in {}", t.saturating_duration_since(Instant::now()).as_secs() + 1),
                None => "Play when ready".into(),
            };
            match people.len() {
                0 if r.cpu == CpuMatches::Skip => format!("{start}: two computer players, played out unseen"),
                0 => format!("{start}: two computer players"),
                1 => format!("{start}. {}: grab a controller", people[0]),
                _ => format!("{start}. Grab a controller each"),
            }
        };
        fit_text(d, &hint, ix, cy, 11.0, iw, INK);
        cy += 16.0;
        let sets = if r.sets == 1 { "1 set".to_string() } else { format!("best of {} sets", r.sets) };
        let saved = if m.tour.online { "" } else { " · saved" };
        fit_text(d, &format!("{sets} · {} games · still in {} of {}{saved}", r.games, c.still_in(), c.entry.size), ix, cy, 10.0, iw, MUTED);
        cy += 16.0;
        if m.tour.skipping.is_none() {
            let rect = [ix, cy, iw, 28.0];
            d.pill_at(rect, [INK, WHITE, ON], 128.0);
            d.label(&format!("Play >  {} vs {}", c.name(a), c.name(b)), x + w / 2.0, cy + 6.0, 14.0, iw - 16.0, INK);
            d.hit(rect, pointer::Act::Row(0, pointer::OK));
        }
        cy += 36.0;
    }
    // the table: everyone, the ones still in first, then by wins and games
    let mut t = c.table();
    t.retain(|row| row.entrant < c.entry.entrants.len());
    t.sort_by_key(|row| (row.out, -row.won, row.lost, -(row.games[0] - row.games[1])));
    let room = y + h - 10.0 - cy;
    let rh = (room / (t.len() + 1) as f32).min(16.0);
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
        fit_text(d, &c.name(row.entrant), ix, ry, ts, iw - 100.0, rgb);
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
    if let Some((ch, _)) = c.played.get(e).copied().flatten() {
        face_frame(d, (Tex::Face(Who::Disc(ch)), [0.0, 0.0, 64.0, 64.0]), x + w / 2.0, by + 78.0, 44.0, WHITE);
    }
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
        None => "Two computer players: watch them play it out, or skip straight to the result.".into(),
    };
    para(d, &words, bx + 20.0, by + 64.0, bw - 40.0, 13.0, 3, MUTED);
    let n = pills.len() as f32;
    let pw = (bw - 32.0 - 10.0 * (n - 1.0)) / n;
    for (i, p) in pills.iter().enumerate() {
        let rect = [bx + 16.0 + (pw + 10.0) * i as f32, by + bh - 44.0, pw, 30.0];
        let on = m.tour.ask_sel == i;
        let words = match p {
            Pill::Plays => format!("{} plays", person.as_deref().unwrap_or("")),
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
