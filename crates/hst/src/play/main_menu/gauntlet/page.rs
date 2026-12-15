//! F111 (concept K24, option A, approved 2026-12-09): a local run's Setup and Ladder pages as one layout: the Singles /
//! Doubles tabs along the top (each saying what waits on it: the run's next match, or New), the ladder down the left,
//! one card on the right (the new run's settings, or the next match), its buttons under it. Switching tabs swaps the
//! card's contents and nothing else moves. A team-up run's pages keep their own layout, without tabs.

use super::*;

/// The tabs' height and the gap under them.
const TAB_H: f32 = 26.0;
const TAB_GAP: f32 = 8.0;
/// B1081: a card shorter than this is a short page's: its ladder narrowed to `SHORT_LADDER`.
const SHORT_CARD: f32 = 250.0;
const SHORT_LADDER: f32 = 130.0;
/// B1081: a settings row's height and the gap under it, as the other menus' rows (36 units), and its words' sizes.
const ROW_H: f32 = 36.0;
const ROW_GAP: f32 = 5.0;
/// The card's header (its title, your faces) and its foot (the best line) at full size, and compact (no title,
/// smaller faces) where the rows need the room.
const HEAD: f32 = 84.0;
const FOOT: f32 = 28.0;
const HEAD_COMPACT: f32 = 44.0;
const FOOT_COMPACT: f32 = 24.0;
/// The faces' size under the full header and the compact one.
const FACE: f32 = 40.0;
const FACE_COMPACT: f32 = 30.0;
/// The gap between two columns of rows, and the narrowest card that takes two.
const COL_GAP: f32 = 8.0;
const TWO_COLS: f32 = 340.0;

/// Where a page's parts go in its room.
pub(super) struct PageGeo {
    /// Singles' and Doubles' tabs (none on a team-up run's pages).
    pub tabs: Option<[[f32; 4]; 2]>,
    /// The ladder's column, under its heading (none where the page is too narrow for it beside the card).
    pub ladder: Option<[f32; 4]>,
    pub card: [f32; 4],
    /// The row of buttons under the card.
    pub buttons: [f32; 4],
}

/// The page laid out in `[x, y, w, h]`, with the tabs along its top or not.
pub(super) fn page_geo([x, y, w, h]: [f32; 4], tabs: bool) -> PageGeo {
    let wide = w >= 520.0;
    // B1081: a short page (a phone on its side) narrows the ladder so the card is wide enough for its rows in two
    // columns
    let short = wide && h - if tabs { TAB_H + TAB_GAP } else { 0.0 } - 60.0 < SHORT_CARD;
    let cw = if short {
        (w - 60.0 - SHORT_LADDER - 40.0).min(420.0)
    } else if wide {
        (w * 0.52).min(360.0)
    } else {
        w.min(400.0)
    };
    // wide: the ladder and the card side by side, the pair centred (extra width goes around it, not between)
    let lw = (w - 60.0 - cw - 40.0).min(240.0);
    let lx = x + ((w - lw - 40.0 - cw) / 2.0).max(30.0);
    let cx = if wide { lx + lw + 40.0 } else { x + (w - cw) / 2.0 };
    let top = if tabs { y + TAB_H + TAB_GAP } else { y };
    let tabs = tabs.then(|| {
        let tx = if wide { lx } else { cx };
        let tw = ((cx + cw - tx) / 2.0 - 4.0).min(190.0);
        [[tx, y, tw, TAB_H], [tx + tw + 8.0, y, tw, TAB_H]]
    });
    let ladder = (wide && lw >= 120.0).then_some([lx, top + 28.0, lw, y + h - top - 28.0]);
    // B1081: a short page's card nearer its buttons (the room goes to its rows)
    let gap = if short { 8.0 } else { 16.0 };
    let ch = y + h - top - 44.0 - gap;
    PageGeo { tabs, ladder, card: [cx, top, cw, ch], buttons: [cx + 10.0, top + ch + gap, cw - 20.0, 36.0] }
}

/// A tab's words: the format, then the run waiting on it ("Match 4") or "New".
pub(super) fn tab_words(doubles: bool, run: Option<&Run>) -> String {
    let format = if doubles { "Doubles" } else { "Singles" };
    match run {
        Some(r) => format!("{format} - Match {}", r.wins() + 1),
        None => format!("{format} - New"),
    }
}

impl Menu {
    /// Each format's run waiting on its tab: the shown format's own, the other's as kept.
    pub(super) fn gauntlet_tab_runs(&self) -> [Option<Run>; 2] {
        let g = &self.gauntlet;
        let other = saved().of(!g.doubles).0;
        if g.doubles { [other, g.run.clone()] } else { [g.run.clone(), other] }
    }
}

/// The Singles / Doubles tabs: the shown one lit, a gold dot on one with a run in progress; a tap on the other
/// switches to it (□, or L1 / R1, on a pad).
pub(super) fn tabs(d: &mut Draw, m: &Menu, rects: [[f32; 4]; 2]) {
    let runs = m.gauntlet_tab_runs();
    for (k, rect) in rects.into_iter().enumerate() {
        let on = m.gauntlet.doubles == (k == 1);
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        let words = tab_words(k == 1, runs[k].as_ref());
        let dot = runs[k].is_some();
        let pad = if dot { 14.0 } else { 0.0 };
        let size = 14.0;
        let tw = d.width(&words, size).min(rect[2] - 20.0 - pad);
        let tx = rect[0] + (rect[2] - tw - pad) / 2.0;
        if dot {
            let r = 4.0;
            super::super::frame::rounded(d, [tx, rect[1] + rect[3] / 2.0 - r, 2.0 * r, 2.0 * r], r, if on { INK } else { GOLD }, 128.0);
        }
        fit_text(d, &words, tx + pad, rect[1] + (rect[3] - size) / 2.0, size, rect[2] - 20.0 - pad, if on { INK } else { WHITE });
        if !on {
            d.hit(rect, pointer::Act::Press(Press { page: true, ..default() }));
        }
    }
}

/// The ladder's heading and rungs in its column: `mark` the rung that glows, tagged `tag` unless won (`from` the run's
/// start, `beaten` the ranks won).
pub(super) fn ladder_column(d: &mut Draw, l: &[Rung], mark: usize, from: Option<u8>, beaten: &[Beat], tag: &str, [x, y, w, h]: [f32; 4]) {
    d.outlined(|d| d.text("The ladder", x, y - 28.0, 18.0, WHITE));
    super::draw::rungs_tagged(d, l, mark, from, beaten, tag, [x, y, w, h]);
}

/// The Setup card's rows (Start rank, Sets, Games, Offbeat Rules, Mod opponents) in the card, under its header and
/// your faces; the rest of the card's foot holds the best line.
#[cfg(test)]
pub(super) fn setup_rows(card: [f32; 4], n: usize) -> Vec<[f32; 4]> {
    card_layout(card, n).rows
}

/// B1081: how the Setup card is laid out: its header full or compact, and the rows' rects.
pub(super) struct CardLayout {
    pub compact: bool,
    pub rows: Vec<[f32; 4]>,
}

/// B1081: the card's `n` rows, each `ROW_H` tall: one column under the full header where they fit, else under the
/// compact header, else in two columns (the first holding the first half, down then across) where the card is wide
/// enough; past that they share what height there is.
pub(super) fn card_layout([cx, cy, cw, ch]: [f32; 4], n: usize) -> CardLayout {
    let n = n.max(1);
    let pitch = ROW_H + ROW_GAP;
    let column = |head: f32, foot: f32, lines: usize| (ch - head - foot) / lines as f32;
    let full = column(HEAD, FOOT, n) >= pitch;
    let one = full || column(HEAD_COMPACT, FOOT_COMPACT, n) >= pitch || cw < TWO_COLS;
    let lines = if one { n } else { n.div_ceil(2) };
    let (head, foot) = if full { (HEAD, FOOT) } else { (HEAD_COMPACT, FOOT_COMPACT) };
    let p = column(head, foot, lines).min(pitch);
    // under the compact header the rows sit in the middle of their room (no band left empty over the best line)
    let head = if full { head } else { head + (ch - head - foot - p * lines as f32) / 2.0 };
    let cols = if one { 1 } else { 2 };
    let w = (cw - 28.0 - COL_GAP * (cols - 1) as f32) / cols as f32;
    let rows = (0..n)
        .map(|i| {
            let (col, line) = (i / lines, i % lines);
            [cx + 14.0 + (w + COL_GAP) * col as f32, cy + head + p * line as f32, w, p - ROW_GAP]
        })
        .collect();
    CardLayout { compact: !full, rows }
}

/// B1081: a settings row's ‹ and › tap squares (as tall as the row, at least `ROW_H` wide) round its value drawn
/// `vw` wide at its right end: ‹ from the value's start, › at the row's end.
pub(super) fn arrow_rects([x, y, w, h]: [f32; 4], vw: f32) -> [[f32; 4]; 2] {
    let s = h.max(ROW_H);
    let right = [x + w - s, y, s, h];
    // from just left of the value's ‹ (never over the label's words, which end 8 units before it)
    let left = [(x + w - 14.0 - vw - 6.0).min(right[0] - s), y, s, h];
    [left, right]
}

/// A local run's Setup page: the tabs, the ladder with the start rank glowing, and the new run's card: your
/// character(s) (a tap: the character select, as Start run), the settings, the best run; Start run under it.
pub(super) fn local_setup(d: &mut Draw, m: &Menu, l: &[Rung], area: [f32; 4], hand_x: f32) {
    let geo = page_geo(area, true);
    if let Some(t) = geo.tabs {
        tabs(d, m, t);
    }
    let g = &m.gauntlet;
    if let Some(col) = geo.ladder {
        ladder_column(d, l, g.start.min(l.len().saturating_sub(1)), None, &[], "START", col);
    }
    let [cx, cy, cw, ch] = geo.card;
    d.box3(geo.card, 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    let rows = m.gauntlet_setup_rows();
    let go = rows.iter().position(|r| r.0 == SetupRow::Go).unwrap_or(rows.len());
    // your character (and your partner): faces and names, a tap opening the character select
    let side: Vec<Option<Who>> = if g.doubles { vec![g.you, g.partner] } else { vec![g.you] };
    let names: Vec<String> = side.iter().map(|w| w.and_then(|w| m.gauntlet_char(w)).map_or("Random".into(), |c| m.gauntlet_name(&c))).collect();
    let list: Vec<usize> = (0..rows.len()).filter(|&i| i != go).collect();
    let lay = card_layout(geo.card, list.len());
    let fs = if lay.compact { FACE_COMPACT } else { FACE };
    if !lay.compact {
        let head = if g.doubles { "NEW DOUBLES RUN" } else { "NEW SINGLES RUN" };
        d.label(head, cx + cw / 2.0, cy + 12.0, 12.0, cw - 30.0, MUTED);
    }
    let face_y = if lay.compact { cy + 7.0 + fs / 2.0 } else { cy + 52.0 };
    let mut fx = cx + 14.0 + fs / 2.0 + 2.0;
    for w in &side {
        let face = match w {
            Some(w) => (Tex::Face(*w), [0.0, 0.0, 64.0, 64.0]),
            None => (super::super::C02, super::super::RANDOM_TILE),
        };
        face_frame(d, face, fx, face_y, fs, WHITE);
        fx += fs + 4.0;
    }
    let (tx, tw) = (fx - fs / 2.0 + 6.0, cx + cw - 14.0 - (fx - fs / 2.0 + 6.0));
    fit_text(d, &names.join(" & "), tx, face_y - 17.0, 15.0, tw, INK);
    fit_text(d, "tap to change", tx, face_y + 3.0, 12.0, tw, MUTED);
    let face_hit = if lay.compact { [cx + 10.0, cy + 4.0, cw - 20.0, fs + 8.0] } else { [cx + 10.0, cy + 30.0, cw - 20.0, 44.0] };
    d.hit(face_hit, pointer::Act::Row(go, pointer::OK));
    // the settings, one row each (B1081: as big as the other menus' rows): ←→, or a tap on ‹ ›, change them; a tap
    // on the row steps it on; Offbeat Rules opens its box
    let busy = m.rules.is_some() || g.quit.is_some();
    let two = lay.rows.iter().any(|r| r[0] > lay.rows[0][0]);
    let (label, value) = if two { (12.0, 14.0) } else { (13.0, 15.0) };
    for (&i, &rect) in list.iter().zip(&lay.rows) {
        let (row, name) = rows[i];
        let on = i == m.sel && !busy;
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        let v = match row {
            SetupRow::Rules => format!("{}  >", setup_value(m, l, row)),
            _ => format!("<  {}  >", setup_value(m, l, row)),
        };
        let vw = d.width(&v, value).min(rect[2] * 0.5);
        let lw = rect[2] - 16.0 - 14.0 - vw - 8.0;
        fit_text(d, &name.to_uppercase(), rect[0] + 16.0, rect[1] + (rect[3] - label) / 2.0, label, lw, if on { INK } else { [100.0; 3] });
        fit_text(d, &v, rect[0] + rect[2] - 14.0 - vw, rect[1] + (rect[3] - value) / 2.0, value, rect[2] * 0.5, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        let [left, right] = arrow_rects(rect, vw);
        if row != SetupRow::Rules {
            d.hit(left, pointer::Act::Row(i, Press { left: true, ..default() }));
        }
        d.hit(right, pointer::Act::Row(i, Press { right: true, ..default() }));
        // the hand by the focused row (the first column's: a second column's would cover the first)
        if on && rect[0] <= lay.rows[0][0] {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rect[0] - 52.0 + hand_x, rect[1] + rect[3] / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    let best = best_named(g.doubles, g.best.as_ref());
    let foot = if lay.compact { FOOT_COMPACT } else { FOOT };
    d.label(&best, cx + cw / 2.0, cy + ch - foot + 4.0, 13.0, cw - 30.0, MUTED);
    if go < rows.len() {
        super::draw::pill(d, geo.buttons, "Start run", go == m.sel && !busy, go, hand_x);
    }
}

/// A Setup row's value in words.
pub(super) fn setup_value(m: &Menu, l: &[Rung], row: SetupRow) -> String {
    let g = &m.gauntlet;
    match row {
        SetupRow::Start => super::draw::value(m, l, 0),
        SetupRow::Sets => SETS[g.rules.sets.min(SETS.len() - 1)].to_string(),
        SetupRow::Games => GAMES[g.games.min(GAMES.len() - 1)].to_string(),
        SetupRow::Mods => if g.rules.mods { "On" } else { "Off" }.into(),
        SetupRow::Rules => g.rules.rules_list(m.gauntlet_court_players()),
        SetupRow::Go => String::new(),
    }
}

/// The format's best run in words ("Best doubles run: none yet").
pub(super) fn best_named(doubles: bool, b: Option<&Best>) -> String {
    let line = super::draw::best_line(b);
    line.replacen("Best run", if doubles { "Best doubles run" } else { "Best singles run" }, 1)
}
