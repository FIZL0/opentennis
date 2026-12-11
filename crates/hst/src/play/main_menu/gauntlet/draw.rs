//! The Gauntlet's pages laid out and drawn.

use super::*;

const GLOW: [f32; 3] = [128.0, 116.0, 50.0];
const DONE: [f32; 3] = [70.0, 100.0, 70.0];

pub(in crate::play::main_menu) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    // B1032: the stage and its photo out to the window's edges (past the safe area and margin), the pages inside the view
    super::super::arena::over_wall(d, m.grid.reach.out_to_window(m.grid.view), 0.0, &super::super::arena::DUSK, |d| d.frame(12, super::super::WALL));
    let l = m.gauntlet_ladder();
    let area = page_area(m, &l);
    // F25: the ladder as medals up the right edge under the trophy, the rung you're on in gold
    if medals_on(m, &l) {
        let g = &m.gauntlet;
        let at = g.run.as_ref().and_then(|r| l.iter().position(|x| x.rank == r.rank)).unwrap_or(g.start).min(l.len() - 1);
        let labels: Vec<String> = (1..=l.len()).map(|k| k.to_string()).collect();
        super::super::arena::medals(d, [area[0] + area[2] + 14.0, area[1] + 4.0, 52.0, area[3] - 8.0], "LADDER", &labels, at, at);
    }
    match m.gauntlet.page {
        // F111: a local run's Setup page on the Ladder's layout, under the Singles / Doubles tabs
        Page::Setup if !m.gauntlet.team => super::page::local_setup(d, m, &l, area, hand_x),
        Page::Setup => setup(d, m, &l, area, hand_x),
        Page::Ladder => ladder_page(d, m, &l, area, hand_x),
        Page::Over => over(d, m, &l, area, hand_x),
    }
    // B1008: △'s legend entry as a pill in the top band, for the mouse (F111: Singles / Doubles are the tabs, the
    // characters a tap on your card, the rules a row of the card: no pills for them)
    {
        use super::super::{legend::Act as L, pad_pills};
        pad_pills::band(d, m.grid.view, &pad_pills::from_legend(&m.gauntlet_legend(), &[L::Card]));
    }
    // F28: the Offbeat Rules box over the Setup page
    if m.gauntlet.page == Page::Setup {
        super::super::offbeat::draw_gauntlet(d, m);
    }
    // B832a: the Quit the run? pop-up over the Ladder
    super::quit::draw(d, m, hand_x);
}

/// The view's room for the Gauntlet's pages, without the medals' column (F25) where they're up.
fn full_area(m: &Menu) -> [f32; 4] {
    let (top, foot) = home::span(&m.grid);
    [m.grid.view[0] + 20.0, top, m.grid.view[2] - m.grid.view[0] - 40.0, foot - top]
}

fn medals_on(m: &Menu, l: &[Rung]) -> bool {
    full_area(m)[2] > 480.0 && !l.is_empty()
}

/// The pages' room: the view's, less the medals' column up the right edge where they show.
pub(super) fn page_area(m: &Menu, l: &[Rung]) -> [f32; 4] {
    let mut area = full_area(m);
    if medals_on(m, l) {
        area[2] -= 66.0;
    }
    area
}

/// B858: a Setup page as laid out in `[x, y, w, h]` (F111: a team-up run's; a local run's is `page::local_setup`): the
/// list's column, Play, the strip's lines and each row's rect (by Setup row; the list's rows, the strip's cells and
/// Play).
pub(super) struct SetupGeo {
    pub wide: bool,
    pub lx: f32,
    pub lw: f32,
    pub play: [f32; 4],
    pub under: bool,
    /// The strip's panels (one per line) and its top; none without a strip (a team-up run's page).
    pub panels: Vec<[f32; 4]>,
    pub strip_top: Option<f32>,
    pub rects: Vec<[f32; 4]>,
}

pub(super) fn setup_geo(m: &Menu, rows: &[(SetupRow, &'static str)], [x, y, w, h]: [f32; 4]) -> SetupGeo {
    let wide = w >= 520.0;
    let lw = if wide { (w * 0.5).min(340.0) } else { w.min(400.0) };
    let lx = if wide { x + 50.0 } else { x + (w - lw) / 2.0 };
    // F37: four rows (Format on top) closer together than three, so the page keeps its height
    let pitch = if rows.len() > 3 { 40.0 } else { 44.0 };
    // F28: a local run's strip along the bottom, over the best line; the list's rows step over its cells
    // B832b: Play bottom right, beside the strip's last line (under it where the page is narrow)
    let mut play = play_rect(m, [x, y, w, h]);
    // beside it only where the strip's cells keep their room on two lines (as `strip` wants them), else under it
    let cells: Vec<usize> = (0..rows.len()).filter(|&i| rows[i].0.in_strip()).collect();
    let need = 124.0;
    let beside = !cells.is_empty() && (play[0] - 8.0 - x) / cells.len().div_ceil(2) as f32 >= need;
    let under = !cells.is_empty() && !beside;
    if under {
        // down in the best line's band (the line keeps left of it), the strip over it from just under the rows
        play[1] = y + h - play[3];
    }
    let mut rects = vec![[0.0; 4]; rows.len()];
    let mut at = 0.0;
    for (i, &(row, _)) in rows.iter().enumerate() {
        if !row.in_strip() && row != SetupRow::Go {
            rects[i] = [lx, y + 84.0 + pitch * at, lw, 36.0];
            at += 1.0;
        }
    }
    let (mut panels, mut strip_top) = (Vec::new(), None);
    if !cells.is_empty() {
        // the strip at the bottom of its room on one line, or two where the page is narrow (each cell kept wide
        // enough for its words: never squeezed)
        let [sx, top, sw, room] = if beside { [x, y + 216.0, play[0] - 8.0 - x, h - 216.0 - 24.0] } else { [x, y + 170.0, w, play[1] - 6.0 - y - 170.0] };
        let mut g = m.confirm_geo();
        g.k = 1.2;
        let (ch, gap) = (g.y(64.0), 6.0);
        let cols = if sw / cells.len() as f32 >= need { cells.len() } else { cells.len().div_ceil(2) };
        let n_lines = cells.len().div_ceil(cols);
        let sy = top + (room - (ch + gap) * n_lines as f32 + gap).max(0.0);
        panels = (0..n_lines).map(|k| [sx, sy + (ch + gap) * k as f32, sw, ch]).collect();
        for (j, &i) in cells.iter().enumerate() {
            let (k, col) = (j / cols, j % cols);
            let n = cols.min(cells.len() - k * cols);
            let cw = sw / n as f32;
            rects[i] = [sx + cw * col as f32, sy + (ch + gap) * k as f32, cw, ch];
        }
        strip_top = Some(sy);
    }
    if let Some(i) = rows.iter().position(|r| r.0 == SetupRow::Go) {
        rects[i] = play;
    }
    SetupGeo { wide, lx, lw, play, under, panels, strip_top, rects }
}

/// The main menu's Gauntlet picture: a staircase of ranks climbing to the right, the lowest to the highest.
pub(in crate::play::main_menu) fn picture(d: &mut Draw, [x, y, w, h]: [f32; 4]) {
    let l = rungs();
    let names: Vec<&str> = if l.len() >= 2 { [0, l.len() / 3, 2 * l.len() / 3, l.len() - 1].iter().map(|&i| rank_name(l[i].rank)).collect() } else { vec!["Lv 5", "Tier II", "Master", "King"] };
    let n = names.len() as f32;
    let room = h - 37.0 - 14.0;
    let sw = ((w - 40.0) / n).min(130.0);
    let x0 = x + (w - sw * n) / 2.0;
    for (k, name) in names.iter().enumerate() {
        let sh = room * (k as f32 + 1.0) / n;
        let r = [x0 + sw * k as f32, y + 10.0 + room - sh, sw - 6.0, sh];
        d.box3(r, 8.0, [Some(INK), Some(WHITE), Some(if k + 1 == names.len() { ON } else { OFF })], 128.0);
        d.label(name, r[0] + r[2] / 2.0, r[1] + 6.0, 13.0, r[2] - 8.0, if k + 1 == names.len() { INK } else { WHITE });
    }
}

/// A row's value in words on the Setup page (`i`: 0 the start rank, else the games).
pub(super) fn value(m: &Menu, l: &[Rung], i: usize) -> String {
    let g = &m.gauntlet;
    match i {
        0 => l.get(g.start.min(l.len().saturating_sub(1))).map_or("-".into(), |r| rank_name(r.rank).to_string()),
        // F28: a local run's sets are their own cell; a team-up run's match is one set
        _ if !g.team => GAMES[g.games.min(GAMES.len() - 1)].to_string(),
        _ => format!("{} (one set)", GAMES[g.games.min(GAMES.len() - 1)]),
    }
}

/// F37: a Setup row's value in words.
fn row_value(m: &Menu, l: &[Rung], row: SetupRow) -> String {
    match row {
        SetupRow::Start => value(m, l, 0),
        _ => value(m, l, 1),
    }
}

/// F37: a match's computer side by name ("Carol", or "Carol & Will" in doubles).
fn foes_named(m: &Menu, foe: &Char, pair: Option<&Char>) -> String {
    match pair {
        Some(p) => format!("{} & {}", m.gauntlet_name(foe), m.gauntlet_name(p)),
        None => m.gauntlet_name(foe),
    }
}

/// F37: a local doubles run's second opponent (a team-up run's `pair` is drawn the same, but its pages name it apart).
fn local_pair(r: &Run) -> Option<&Char> {
    r.mate.as_ref().and(r.pair.as_ref()).map(|p| &p.0)
}

/// A pill with its words, chosen or not; its hit row `i`, and the hand by it when chosen.
pub(super) fn pill(d: &mut Draw, rect: [f32; 4], words: &str, on: bool, i: usize, hand_x: f32) {
    d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
    d.label(words, rect[0] + rect[2] / 2.0, rect[1] + (rect[3] - 15.0) / 2.0, 15.0, rect[2] - 14.0, if on { INK } else { WHITE });
    d.hit(rect, pointer::Act::Row(i, pointer::OK));
    if on {
        d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [rect[0] - 52.0 + hand_x, rect[1] + rect[3] / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
    }
}

fn wins(n: usize) -> String {
    format!("{n} win{}", if n == 1 { "" } else { "s" })
}

/// The best run's line.
pub(super) fn best_line(b: Option<&Best>) -> String {
    b.map_or("Best run: none yet".into(), |b| format!("Best run: {} from {}, reached {}", wins(b.wins), rank_name(b.start), rank_name(b.top)))
}

/// The ladder drawn in `[x, y, w, h]`, top rank at the top: `mark` the rung that glows (the start pick or the next
/// match), `from` the run's start, `beaten` the ranks won.
fn rungs_drawn(d: &mut Draw, l: &[Rung], mark: usize, from: Option<u8>, beaten: &[Beat], rect: [f32; 4]) {
    rungs_tagged(d, l, mark, from, beaten, if from.is_some() { "NEXT" } else { "" }, rect);
}

/// F111: the ladder as [`rungs_drawn`] draws it, the glowing rung tagged `tag` (none: empty) unless it's won.
pub(super) fn rungs_tagged(d: &mut Draw, l: &[Rung], mark: usize, from: Option<u8>, beaten: &[Beat], tag: &str, [x, y, w, h]: [f32; 4]) {
    if l.is_empty() {
        return;
    }
    let pitch = (h / l.len() as f32).min(24.0);
    let rh = pitch - 3.0;
    let y0 = y + (h - pitch * l.len() as f32) / 2.0;
    for (i, r) in l.iter().enumerate().rev() {
        let ry = y0 + pitch * (l.len() - 1 - i) as f32;
        let won = beaten.iter().filter(|b| b.rank == r.rank).count();
        let below = from.is_some_and(|f| r.rank < f);
        let fill = if i == mark { GLOW } else if won > 0 { DONE } else if below { [40.0, 40.0, 46.0] } else { OFF };
        d.box3([x, ry, w, rh], rh / 2.0, [Some(INK), Some(if i == mark { WHITE } else { [70.0; 3] }), Some(fill)], 128.0);
        let ink = if i == mark { INK } else if below { [70.0; 3] } else { WHITE };
        fit_text(d, rank_name(r.rank), x + 12.0, ry + (rh - 13.0) / 2.0, 13.0, w * 0.6, ink);
        let tag = match won {
            0 if i == mark => tag.to_string(),
            0 => String::new(),
            1 => "WON".to_string(),
            n => format!("WON x{n}"),
        };
        if !tag.is_empty() {
            let tw = d.width(&tag, 11.0);
            d.text(&tag, x + w - 12.0 - tw, ry + (rh - 11.0) / 2.0, 11.0, ink);
        }
    }
}

/// The start-rank pick: Start rank, Character, Games, Start; beside them the ladder with the start glowing.
fn setup(d: &mut Draw, m: &Menu, l: &[Rung], [x, y, w, h]: [f32; 4], hand_x: f32) {
    let rows = m.gauntlet_setup_rows();
    let geo = setup_geo(m, &rows, [x, y, w, h]);
    let (wide, lx, lw) = (geo.wide, geo.lx, geo.lw);
    d.outlined(|d| d.text("Gauntlet", lx, y, 24.0, WHITE));
    let words = if m.gauntlet.doubles && !m.gauntlet.team {
        "You and a partner against computer pairs one after another, each win a rank up the ladder. One loss ends the run."
    } else {
        "Computer players one after another, each win a rank up the ladder. One loss ends the run."
    };
    para(d, words, lx, y + 32.0, lw, 13.0, 3, WHITE);
    let (play, under, strip_top) = (geo.play, geo.under, geo.strip_top);
    if strip_top.is_some() {
        strip(d, m, &rows, &geo);
    }
    if let Some(i) = rows.iter().position(|r| r.0 == SetupRow::Go) {
        play_button(d, m, play, i);
    }
    for (i, &(row, name)) in rows.iter().enumerate() {
        if row.in_strip() || row == SetupRow::Go {
            continue;
        }
        let on = i == m.sel;
        let rect = geo.rects[i];
        let ry = rect[1];
        d.pill_at(rect, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        fit_text(d, &name.to_uppercase(), lx + 16.0, ry + 10.0, 13.0, lw * 0.4, if on { INK } else { [100.0; 3] });
        let v = format!("<  {}  >", row_value(m, l, row));
        let vw = d.width(&v, 15.0).min(lw * 0.56);
        fit_text(d, &v, lx + lw - 16.0 - vw, ry + 9.0, 15.0, lw * 0.56, if on { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [lx - 60.0 + hand_x, ry + 2.0, 64.0, 32.0], WHITE, 128.0);
        }
    }
    let bw = if under { lw.min(play[0] - 8.0 - lx) } else { lw };
    d.outlined(|d| fit_text(d, &best_line(m.gauntlet.best.as_ref()), lx, y + h - 18.0, 13.0, bw, GOLD));
    if wide {
        let px = lx + lw + 40.0;
        let pw = (x + w - px).min(260.0);
        if pw >= 140.0 {
            d.outlined(|d| d.text("The ladder", px, y, 18.0, WHITE));
            let bottom = strip_top.unwrap_or(y + h).min(play[1]) - 10.0;
            rungs_drawn(d, l, m.gauntlet.start.min(l.len().saturating_sub(1)), None, &[], [px, y + 28.0, pw, bottom - y - 28.0]);
        }
    }
}

/// B832b: where the Setup page's Play button goes in `[x, y, w, h]`: the bottom right corner, over the best line, as
/// tall as a strip cell and as wide as the lobby's Start allows (the page's width bounds it where it's narrow).
pub(in crate::play::main_menu) fn play_rect(m: &Menu, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
    let mut g = m.confirm_geo();
    g.k = 1.2;
    let (bw, bh) = ((w * 0.34).clamp(g.x(130.0), g.x(200.0)).min(w), g.y(64.0));
    [x + w - bw, y + h - 24.0 - bh, bw, bh]
}

/// B832b: the Setup page's Play button, the online lobby's Start in look: Play and a play mark over "Choose your
/// player", ringed when focused (Setup row `i`); a tap presses it.
fn play_button(d: &mut Draw, m: &Menu, rect: [f32; 4], i: usize) {
    let mut g = m.confirm_geo();
    g.k = 1.2;
    g.start = rect;
    let on = i == m.sel && m.rules.is_none() && m.gauntlet.quit.is_none();
    super::super::frame::start(d, &g, "Play", "Choose your player", true, on);
    d.hit(rect, pointer::Act::Row(i, pointer::OK));
}

/// F28: a Setup strip cell's caption (the confirm strip's are capitals).
fn caption(row: SetupRow) -> &'static str {
    match row {
        SetupRow::Sets => "SETS",
        SetupRow::Games => "GAMES",
        SetupRow::Mods => "MOD OPPONENTS",
        _ => "OFFBEAT RULES",
    }
}

/// F28: a local run's Setup strip, Play's confirm strip (`frame::strip`) less Court and Umpire: Sets, Games, Offbeat
/// Rules (and Mod opponents), where `geo` lays them out.
fn strip(d: &mut Draw, m: &Menu, rows: &[(SetupRow, &'static str)], geo: &SetupGeo) {
    let cells: Vec<(usize, SetupRow)> = rows.iter().enumerate().filter(|r| r.1.0.in_strip()).map(|(i, r)| (i, r.0)).collect();
    let mut g = m.confirm_geo();
    g.k = 1.2;
    g.panels = geo.panels.clone();
    g.cells = [[0.0; 4]; 6];
    for (j, &(i, _)) in cells.iter().enumerate().take(6) {
        g.cells[j] = geo.rects[i];
    }
    let gr = &m.gauntlet.rules;
    let n = m.gauntlet_court_players();
    let shown: Vec<super::super::frame::Cell> = cells
        .iter()
        .map(|&(i, row)| {
            let value = match row {
                SetupRow::Sets => SETS[gr.sets.min(SETS.len() - 1)].to_string(),
                SetupRow::Games => GAMES[m.gauntlet.games.min(GAMES.len() - 1)].to_string(),
                SetupRow::Mods => if gr.mods { "On" } else { "Off" }.to_string(),
                _ => gr.rules_list(n),
            };
            let arrows = row != SetupRow::Rules;
            super::super::frame::Cell { label: caption(row), value, arrows, sel: m.rules.is_none() && i == m.sel, thumb: super::super::frame::Thumb::None }
        })
        .collect();
    super::super::frame::strip(d, m, &g, &shown);
    for (j, &(i, _)) in cells.iter().enumerate() {
        d.hit(g.cells[j], pointer::Act::Row(i, pointer::OK));
    }
}

/// Between matches: the ladder (the run's start up to the top, the won rungs, the next glowing) beside the next match
/// (you against the computer player, its rank), the wins so far, the last win, the best; Play or Give up.
fn ladder_page(d: &mut Draw, m: &Menu, l: &[Rung], area: [f32; 4], hand_x: f32) {
    let Some(r) = m.gauntlet.run.as_ref() else { return };
    // F111: a local run's page under the Singles / Doubles tabs, as its Setup page is laid out
    let local = !m.gauntlet.team;
    let geo = super::page::page_geo(area, local);
    if let Some(t) = geo.tabs {
        super::page::tabs(d, m, t);
    }
    if let Some(col) = geo.ladder {
        super::page::ladder_column(d, l, rung_of(l, r.rank), Some(r.start), &r.beaten, "NEXT", col);
    }
    let [cx, y, cw, ch] = geo.card;
    d.box3([cx, y, cw, ch], 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    let head = match (&r.mate, &r.pair) {
        // F37: a local doubles run names your partner
        (Some(_), Some(_)) => format!("RUN IN PROGRESS - MATCH {} - AGAINST", r.wins() + 1),
        (None, Some(_)) => format!("MATCH {} - YOUR TEAM AGAINST", r.wins() + 1),
        _ if local => format!("RUN IN PROGRESS - MATCH {}", r.wins() + 1),
        _ => format!("MATCH {}", r.wins() + 1),
    };
    d.label(&head, cx + cw / 2.0, y + 12.0, 12.0, cw - 30.0, MUTED);
    let [you, foe] = r.match_picks();
    // F25: you and the computer player big in 3D with your grades, the lines kept under them
    // F28: a line more under the cards for the run's rules
    let lines = if r.rules.is_default() || m.gauntlet.team { 4.0 } else { 5.0 };
    // F111: a local doubles run's team (you and your partner) on a line of its own, a tap changing them
    let team_line = local && r.mate.is_some();
    let card_h = (ch - 32.0 - lines * 19.0 - if team_line { 26.0 } else { 0.0 } - 10.0).max(120.0);
    let change = local && m.sel == 2 && m.gauntlet.quit.is_none();
    let bw = (cw - 60.0) / 2.0;
    // B1099: what's drawn in the card from here (the players, the team line, the lines under them) scrolls in it
    let from = super::super::daily_challenge::scroll::mark(d);
    // F34: a team-up run's next match is its two computer players, your team named over them
    // F91: past the top rung, the computer players' raised skill level and grades
    let raised = m.gauntlet_raised();
    let com = match raised.rank {
        Some(rank) => format!("COM - {} - {}", rank_name(rank), super::climb::letters(&raised)),
        None => format!("COM - {}", rank_name(r.rank)),
    };
    let cards = match &r.pair {
        Some(p) => [(&foe.0, com.clone(), true), (&p.0, com, true)],
        None => [(&you.0, if local { "You - tap to change" } else { "You" }.to_string(), false), (&foe.0, com, true)],
    };
    for (k, (who, words, is_com)) in cards.into_iter().enumerate() {
        let rect = [cx + 14.0 + (bw + 32.0) * k as f32, y + 30.0, bw, card_h];
        if local && !is_com {
            // F111: your card: a tap (or ✕ with it focused) opens the character select on the run's picks
            if change {
                d.box3([rect[0] - 5.0, rect[1] - 5.0, rect[2] + 10.0, rect[3] + 10.0], 14.0, [Some(INK), Some(ON), None], 128.0);
            }
            d.hit(rect, pointer::Act::Row(2, pointer::OK));
        }
        match raised.stats.filter(|_| is_com) {
            Some(stats) => raised_card(d, m, k, who, &words, stats, rect),
            None => super::super::clubhouse::big_card_named(d, k, m.gauntlet_face(who), &m.gauntlet_name(who), &words, rect),
        }
    }
    let vs = if r.pair.is_some() { "&" } else { "vs" };
    d.label(vs, cx + cw / 2.0, y + 30.0 + card_h * 0.3, 20.0, 40.0, INK);

    let mut ly = y + 38.0 + card_h;
    if let (true, Some(mate)) = (team_line, &r.mate) {
        let rect = [cx + 30.0, ly, cw - 60.0, 22.0];
        let words = format!("You: {} & {} - tap to change", m.gauntlet_name(&you.0), m.gauntlet_name(&mate.0));
        d.pill_at(rect, [INK, if change { WHITE } else { [80.0; 3] }, if change { ON } else { OFF }], 128.0);
        d.label(&words, rect[0] + rect[2] / 2.0, rect[1] + 4.0, 13.0, rect[2] - 20.0, if change { INK } else { WHITE });
        d.hit(rect, pointer::Act::Row(2, pointer::OK));
        ly += 26.0;
    }
    let mut line = |d: &mut Draw, s: &str, rgb: [f32; 3]| {
        d.label(s, cx + cw / 2.0, ly, 13.0, cw - 30.0, rgb);
        ly += 19.0;
    };
    line(d, &format!("{} from {}", wins(r.wins()), rank_name(r.start)), INK);
    // F28: the run's rules, while any is set
    if !r.rules.is_default() && !m.gauntlet.team {
        let n = m.gauntlet_court_players();
        line(d, &format!("{} set{} · Rules: {}", SETS[r.rules.sets.min(SETS.len() - 1)], if r.rules.sets == 0 { "" } else { "s" }, r.rules.rules_list(n)), MUTED);
    }
    if let Some(b) = r.beaten.last() {
        line(d, &format!("Last: beat {} ({}) {}-{}", foes_named(m, &b.foe, b.pair.as_ref()), rank_name(r.beat_rank(l, r.wins() - 1)), b.games[0], b.games[1]), MUTED);
    }
    // F91: the climb past the top rung (F94: a team-up run's too)
    if let Some(s) = super::climb::line(r, l) {
        line(d, &s, MUTED);
    }
    line(d, &best_line(m.gauntlet.best.as_ref()), MUTED);
    card_scroll(d, m, from, [cx, y, cw, ch], change);
    // F111: a local run's buttons say what they do
    let play = format!("Play match {}", r.wins() + 1);
    let words = if local { [play.as_str(), "Give up run"] } else { ["Play", "Give up"] };
    let [bx, by, bw2, bh] = geo.buttons;
    let pw = (bw2 - 20.0) / 2.0;
    for (i, words) in words.into_iter().enumerate() {
        pill(d, [bx + (pw + 20.0) * i as f32, by, pw, bh], words, i == m.sel, i, hand_x);
    }
}

/// B1099: the Ladder page's card where its players and lines (drawn since `from`) run past its bottom (a big Menu
/// Size, a short window): they scroll in it, its bottom (the lines down to Best run) in view while the cursor is on
/// the buttons, your card or team line (their taps, row 2) while it's on them (`mine`), cut to the card under its
/// heading and a thin bar down its right edge. Nothing moves where they fit.
/// (B1113: where a finger's drag left them, pixel for pixel, until the cursor moves.)
fn card_scroll(d: &mut Draw, m: &Menu, from: (usize, usize), [cx, y, cw, ch]: [f32; 4], mine: bool) {
    use super::super::daily_challenge::scroll;
    let band = [y + 28.0, y + ch - 2.0];
    let room = band[1] - band[0];
    let bottom = d.out[from.0..].iter().map(|q| q.dst[1] + q.dst[3]).fold(band[0], f32::max);
    let total = bottom - band[0];
    if total <= room + 0.01 {
        return;
    }
    let taps = d.hits[from.1..].iter().filter(|h| matches!(h.act, pointer::Act::Row(2, _))).map(|h| [h.rect[1] - band[0], h.rect[1] + h.rect[3] - band[0]]);
    let (off, span) = match taps.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1])]) {
        Some(span) if mine => (scroll::offset(total, room, span), span),
        _ => (total - room, [total, total]),
    };
    let off = scroll::held(d, m.screen, [cx, band[0], cw, room], total, (m.sel, span), off);
    d.out[from.0..].iter_mut().for_each(|q| q.dst[1] -= off);
    d.hits[from.1..].iter_mut().for_each(|h| h.rect[1] -= off);
    scroll::clip(d, from, band);
    scroll::bar(d, cx + cw - 9.0, band, total, off);
}

/// F91: a computer player's match card on the climb past the top rung: as [`big_card_named`] draws it, with the
/// grades its row plays at on the raised `stats` (Everyone's stats, when on, still wins).
///
/// [`big_card_named`]: super::super::clubhouse::big_card_named
fn raised_card(d: &mut Draw, m: &Menu, i: usize, who: &Char, sub: &str, stats: [u8; 5], [x, y, w, h]: [f32; 4]) {
    let face = m.gauntlet_face(who);
    let wide = w > h * 1.3;
    let stats_h = if wide { h - 44.0 } else { (h * 0.3).clamp(40.0, 80.0) };
    let model = if wide { [x, y, h * 0.8, h] } else { [x, y, w, h - stats_h - 40.0] };
    d.box3(model, 12.0, [Some(INK), Some(WHITE), Some([80.0, 100.0, 120.0])], 128.0);
    d.q(Tex::Preview(i), super::super::previews::FIT, [model[0] + 4.0, model[1] + 4.0, model[2] - 8.0, model[3] - 8.0], WHITE, 128.0);
    let [ix, ny, iw] = if wide { [x + model[2] + 12.0, y, w - model[2] - 12.0] } else { [x, y + model[3] + 4.0, w] };
    d.label(&m.gauntlet_name(who), ix + iw / 2.0, ny, 16.0, iw, INK);
    d.label(sub, ix + iw / 2.0, ny + 18.0, 11.0, iw, MUTED);
    let grades = super::super::played_grades::daily_foe(m, d.text, face, Some(stats));
    super::super::roster::stats(d, Some(grades), [ix, ny + 36.0, iw, stats_h]);
}

/// Run over: who ended it and by what, the wins and the rank reached, the best run (New best!); Try again, New start
/// rank, Main menu.
fn over(d: &mut Draw, m: &Menu, l: &[Rung], [x, y, w, h]: [f32; 4], hand_x: f32) {
    let Some(o) = m.gauntlet.over.as_ref() else { return };
    let r = &o.run;
    let bw = w.min(440.0);
    let bx = x + (w - bw) / 2.0;
    let bh = h.min(330.0);
    let by = y + (h - bh) / 2.0;
    d.box3([bx, by, bw, bh], 16.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    let mid = x + w / 2.0;
    d.label("Run over", mid, by + 12.0, 32.0, bw - 30.0, INK);
    face_frame(d, (Tex::Face(m.gauntlet_face(&r.foe.0)), [0.0, 0.0, 64.0, 64.0]), mid, by + 82.0, 44.0, WHITE);
    let foes = foes_named(m, &r.foe.0, local_pair(r));
    let ended = match o.lost {
        Some(g) => format!("Lost to {foes} ({}) {}-{}", rank_name(r.rank), g[0], g[1]),
        None => format!("Given up or left against {foes} ({})", rank_name(r.rank)),
    };
    d.label(&ended, mid, by + 112.0, 16.0, bw - 30.0, INK);
    d.label(&wins(r.wins()), mid, by + 136.0, 28.0, bw - 30.0, INK);
    let steps = rung_of(l, r.rank).saturating_sub(rung_of(l, r.start));
    d.label(&format!("From {} to {}: {} rank{} up", rank_name(r.start), rank_name(r.rank), steps, if steps == 1 { "" } else { "s" }), mid, by + 170.0, 13.0, bw - 30.0, MUTED);
    if o.new_best {
        d.outlined(|d| d.label("New best!", mid, by + 192.0, 20.0, bw - 30.0, GOLD));
    } else {
        d.label(&best_line(m.gauntlet.best.as_ref()), mid, by + 196.0, 13.0, bw - 30.0, MUTED);
    }
    let pw = (bw - 64.0) / 3.0;
    let last = if m.gauntlet.team { "Lobby" } else { "Main menu" };
    for (i, words) in ["Try again", "New start rank", last].into_iter().enumerate() {
        pill(d, [bx + 16.0 + (pw + 16.0) * i as f32, by + bh - 50.0, pw, 32.0], words, i == m.sel, i, hand_x);
    }
}

