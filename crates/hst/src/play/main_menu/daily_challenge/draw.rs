//! F58: the Daily challenge page, drawn as Challenge's and Gauntlet's are: the title bar, the day's tiers as match
//! cards down the left with Play and Leaderboard under them, and beside them (under them on a narrow view) the
//! highlighted tier's Match conditions panel: its court, umpire and length, its computer players big in 3D with their
//! stats for the day; on the Leaderboard row, the shown run's board instead.

use super::super::home::{self, MUTED, OFF, ON, PAPER, fit_text, para};
use super::super::{Anchor, Draw, GOLD, INK, Tex, WHITE, pointer};
use super::*;

/// The page's title band colour (the Clubhouse's Daily tile's).
const BAND: [f32; 3] = [40.0, 96.0, 104.0];
/// A cleared tier's fill, the tier that ended a run's, the next tier's.
const WON_FILL: [f32; 3] = [70.0, 100.0, 70.0];
const LOST_FILL: [f32; 3] = [110.0, 48.0, 44.0];
/// The narrowest area the panel sits beside the cards in.
const WIDE: f32 = 560.0;
/// The panel's height under the cards on a narrow view.
const PANEL_H: f32 = 300.0;
const CARD: f32 = 34.0;

/// F78: the player's zone at the next day's start (00:00 UTC; a clock change before then counted), in seconds east of
/// UTC.
fn reset_offset() -> i32 {
    let next = (crate::bug_record::unix_micros() / 1_000_000).div_euclid(86_400) * 86_400 + 86_400;
    #[cfg(not(target_arch = "wasm32"))]
    {
        use chrono::{Local, Offset, TimeZone};
        Local.timestamp_opt(next, 0).single().map_or(0, |t| t.offset().fix().local_minus_utc())
    }
    // the browser's offset is minutes west of UTC
    #[cfg(target_arch = "wasm32")]
    {
        let at = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(next as f64 * 1000.0));
        (-at.get_timezone_offset() * 60.0) as i32
    }
}

/// F78: the day in the player's date order and when it rolls over in their time: ("12/04/2026", "Resets 7:00 PM").
fn day_words(day: &str) -> (String, String) {
    use crate::net::daily::{LocalStyle, reset_time, slashed};
    let style = LocalStyle::system();
    (slashed(day, style.order), format!("Resets {}", reset_time(reset_offset(), style.clock12)))
}

/// A tier's state in the shown run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Won,
    Lost,
    Next,
    Later,
}

fn state(d: &Daily, t: usize) -> State {
    let run = d.shown();
    match run {
        Some(r) if (r.cleared as usize) > t => State::Won,
        Some(r) if r.over && r.cleared as usize == t => State::Lost,
        _ if d.next_tier() == Some(t) => State::Next,
        _ => State::Later,
    }
}

impl Menu {
    /// The tier the panel shows: the highlighted card's, else (Play) the next one's; `None` on the Leaderboard row.
    pub(in crate::play::main_menu) fn daily_panel_tier(&self) -> Option<usize> {
        match self.sel {
            t if t < TIERS => Some(t),
            PLAY_ROW => Some(self.net.daily.next_tier().unwrap_or(TIERS - 1)),
            _ => None,
        }
    }

    /// The computer players the panel shows big in 3D (character, costume), in preview order.
    pub(in crate::play::main_menu) fn daily_big_picks(&self) -> Vec<(Who, usize)> {
        let Some(t) = self.daily_panel_tier() else { return vec![] };
        // F59: the lineup's (a store character not here yet has no preview: the ones after it move up)
        self.daily_shown(t).into_iter().filter_map(|f| Some((f.who?, f.costume))).collect()
    }

    /// Whether the Daily page is up (its previews drawn).
    pub(in crate::play::main_menu) fn daily_page_up(&self) -> bool {
        let d = &self.net.daily;
        (self.screen == Screen::Online && d.open) || (self.screen == Screen::Lobby && d.team)
    }
}

/// The page: the title, the cards, the panel beside them (or under them on a tall view).
pub(in crate::play::main_menu) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    super::super::arena::over_wall(d, m.grid.view, 0.0, &super::super::arena::ORBIT, |d| {
        d.wall(super::super::WALL);
        d.title_bar("Daily Challenge", BAND);
        d.anchor = Anchor::Centre;
    });
    let (top, foot) = home::span(&m.grid);
    let [x, y, w, h] = [m.grid.view[0] + 20.0, top, m.grid.view[2] - m.grid.view[0] - 40.0, foot - top];
    let [l, t, r, b] = m.grid.view;
    let col_h = 96.0 + CARD * TIERS as f32 + 2.0 * 38.0 + 36.0;
    let lw = w.min(420.0) - 40.0;
    // a tall view: the cards over the panel in the window's whole height
    let room = [t + home::TOP, b - (432.0 - home::FOOT)];
    let tall = room[1] - room[0] >= col_h + 16.0 + PANEL_H;
    if tall && !(w >= WIDE && b - t <= r - l) {
        let lx = x + (w - lw) / 2.0 + 20.0;
        let y0 = room[0] + (room[1] - room[0] - col_h - 16.0 - PANEL_H) / 2.0;
        column(d, m, [lx, y0, lw, col_h], hand_x);
        panel(d, m, [lx, y0 + col_h + 16.0, lw, PANEL_H]);
        return;
    }
    // side by side (a narrow short view: closer together, the panel narrower)
    let lw = (w * 0.46).min(330.0);
    let lx = x + (w * 0.06).min(50.0);
    column(d, m, [lx, y, lw, h], hand_x);
    let px = lx + lw + (w * 0.04).min(30.0);
    let pw = (x + w - px).min(360.0);
    panel(d, m, [px, y, pw, h - 10.0]);
}

/// The cards' column: heading and day, what the run is, Singles / Doubles, the tiers, Play, Leaderboard, the run so far.
fn column(d: &mut Draw, m: &Menu, [x, y, w, _h]: [f32; 4], hand_x: f32) {
    let dl = &m.net.daily;
    let kind = dl.kind();
    d.outlined(|d| d.text("Today's tiers", x, y, 22.0, WHITE));
    // F78: the day and its reset in the player's own date order and time, right of the heading
    let (day, reset) = day_words(&dl.saved.day);
    let dw = d.width(&day, 13.0);
    d.outlined(|d| d.text(&day, x + w - dw, y - 1.0, 13.0, GOLD));
    let rw = d.width(&reset, 11.0);
    d.outlined(|d| d.text(&reset, x + w - rw, y + 14.0, 11.0, WHITE));
    let about = match (kind, dl.modded) {
        (Kind::Singles, false) => "The same five tiers for every player today, stock players only. One loss ends the run.",
        (Kind::Doubles, false) => "You and a partner against two computer players a tier, stock players only.",
        (Kind::Singles, true) => "Five tiers of mod store players, the same for every player today. One loss ends the run.",
        (Kind::Doubles, true) => "You and a partner against two mod store players a tier, the same for everyone today.",
        (Kind::Team, _) => "Your lobby's first two players against two computer players a tier. One team run a day.",
    };
    para(d, about, x, y + 28.0, w, 12.0, 2, WHITE);
    // Singles / Doubles (□) and (F70) Stock / Modded (△); a Team up lobby's page has its team run only
    let ty = y + 62.0;
    if kind == Kind::Team {
        d.outlined(|d| fit_text(d, "Team run", x, ty + 2.0, 14.0, w, GOLD));
    } else {
        let gap = 12.0;
        let pill = (w - gap - 8.0) / 4.0;
        let pairs: [([&str; 2], bool, fn(&mut Press)); 2] = [(["Singles", "Doubles"], dl.duo, |p| p.page = true), (["Stock", "Modded"], dl.modded, |p| p.card = true)];
        for (g, (words, second, press)) in pairs.into_iter().enumerate() {
            let gx = x + g as f32 * (2.0 * pill + 4.0 + gap);
            for (k, word) in words.iter().enumerate() {
                let on = (k == 1) == second;
                let r = [gx + (pill + 4.0) * k as f32, ty, pill, 22.0];
                d.pill_at(r, [INK, if on { WHITE } else { [70.0; 3] }, if on { GOLD } else { OFF }], 128.0);
                d.label(word, r[0] + pill / 2.0, ty + 4.0, 13.0, pill - 8.0, if on { INK } else { WHITE });
                if !on {
                    d.hit(r, pointer::press(press));
                }
            }
        }
    }
    let cy = y + 96.0;
    for i in 0..TIERS {
        let rect = [x, cy + CARD * i as f32, w, CARD - 4.0];
        let on = m.sel == i;
        let st = state(dl, i);
        let fill = match st {
            _ if on => ON,
            State::Won => WON_FILL,
            State::Lost => LOST_FILL,
            _ => OFF,
        };
        let rim = if on { WHITE } else if st == State::Next { GOLD } else { [70.0; 3] };
        d.box3(rect, (CARD - 4.0) / 2.0, [Some(INK), Some(rim), Some(fill)], 128.0);
        let ink = if on { INK } else { WHITE };
        let foes = m.daily_shown(i).into_iter().map(|f| f.name).collect::<Vec<_>>().join(" & ");
        d.text(&format!("Tier {}", i + 1), x + 14.0, rect[1] + 8.0, 13.0, ink);
        let tag = match st {
            State::Won => "WON",
            State::Lost => "LOST",
            State::Next => "NEXT",
            State::Later => "",
        };
        let tw = d.width(tag, 11.0);
        fit_text(d, &format!("vs {foes}"), x + 70.0, rect[1] + 8.0, 13.0, w - 70.0 - tw - 24.0, ink);
        d.text(tag, x + w - 14.0 - tw, rect[1] + 9.0, 11.0, if on || st != State::Next { ink } else { GOLD });
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
        if on {
            hand(d, x, rect[1], CARD - 4.0, hand_x);
        }
    }
    let run = dl.shown();
    let play = match (run, dl.next_tier()) {
        (_, None) => "Refresh the leaderboard".to_string(),
        (None, _) => "Start the run".to_string(),
        (Some(_), Some(t)) => format!("Play tier {}", t + 1),
    };
    let py = cy + CARD * TIERS as f32 + 6.0;
    for (k, words) in [(PLAY_ROW, play.as_str()), (BOARD_ROW, "Leaderboard")] {
        let r = [x + 20.0, py + 38.0 * (k - PLAY_ROW) as f32, w - 40.0, 32.0];
        let on = m.sel == k;
        d.pill_at(r, [INK, if on { WHITE } else { [80.0; 3] }, if on { ON } else { OFF }], 128.0);
        d.label(words, r[0] + r[2] / 2.0, r[1] + 8.0, 15.0, r[2] - 14.0, if on { INK } else { WHITE });
        d.hit(r, pointer::Act::Row(k, pointer::OK));
        if on {
            hand(d, r[0], r[1], 32.0, hand_x);
        }
    }
    let status = match run {
        // F59: the tier waits on the store
        _ if m.daily_fetch_note().is_some() => m.daily_fetch_note().unwrap_or_default(),
        Some(r) if r.over => format!("Run over: {} of {TIERS} tiers, games {}-{}.", r.cleared, r.games[0], r.games[1]),
        Some(r) => format!("{} of {TIERS} tiers cleared, games {}-{}. Leaving a match is a loss.", r.cleared, r.games[0], r.games[1]),
        None if kind == Kind::Team => "Play lines tier 1 up for the lobby's first two players.".into(),
        None if kind == Kind::Doubles && dl.mate_dev.is_some() => "Player 2 is your partner: you both pick on the roster.".into(),
        None if kind == Kind::Doubles => "Player 2: press OK on another controller to be the partner.".into(),
        None if dl.modded => "Pick any player on the roster before each tier, mod characters too.".into(),
        None => "Pick any stock player on the roster before each tier.".into(),
    };
    para(d, &status, x, py + 2.0 * 38.0 + 4.0, w, 12.0, 2, WHITE);
}

/// The hand by a chosen row.
fn hand(d: &mut Draw, x: f32, y: f32, h: f32, hand_x: f32) {
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [x - 56.0 + hand_x, y + h / 2.0 - 16.0, 64.0, 32.0], WHITE, 128.0);
}

/// The panel: the highlighted tier's Match conditions, or (Leaderboard) the board.
fn panel(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4]) {
    d.box3([x, y, w, h], 14.0, [Some(INK), Some(GOLD), Some(PAPER)], 122.0);
    match m.daily_panel_tier() {
        Some(t) => conditions(d, m, t, [x, y, w, h]),
        None => leaderboard(d, m, [x + 16.0, y + 12.0, w - 32.0, h - 20.0]),
    }
}

/// Tier `t`'s Match conditions: its rows, then its computer players big in 3D with the day's stats.
fn conditions(d: &mut Draw, m: &Menu, t: usize, [x, y, w, h]: [f32; 4]) {
    let dl = &m.net.daily;
    let Some(s) = m.daily_setup_at(t) else { return };
    let shown = m.daily_shown(t);
    let mid = x + w / 2.0;
    d.label("MATCH CONDITIONS", mid, y + 10.0, 11.0, w - 30.0, MUTED);
    let title = match state(dl, t) {
        State::Won => format!("Tier {} - won", t + 1),
        State::Lost => format!("Tier {} - lost", t + 1),
        State::Next => format!("Tier {} - next", t + 1),
        State::Later => format!("Tier {}", t + 1),
    };
    d.label(&title, mid, y + 26.0, 18.0, w - 30.0, INK);
    let mut ly = y + 54.0;
    let (kx, vx) = (x + 16.0, x + 86.0);
    for (k, v) in super::pick::tier_rows(m, d.text, t, &s) {
        let label: String = k.chars().take(1).chain(k.chars().skip(1).flat_map(char::to_lowercase)).collect();
        d.text(&label, kx, ly, 12.0, MUTED);
        fit_text(d, &v, vx, ly - 1.0, 13.0, x + w - 14.0 - vx, INK);
        ly += 19.0;
    }
    let n = s.cpus.len().max(1) as f32;
    let card_h = y + h - 12.0 - ly;
    let cw = (w - 24.0 - 10.0 * (n - 1.0)) / n;
    if card_h < 90.0 {
        return;
    }
    let mut preview = 0;
    for (k, c) in s.cpus.iter().enumerate() {
        let f = shown.get(k);
        // B942: what its graded row plays at (a store character's own row once it's here)
        let who = f.and_then(|f| f.who).unwrap_or(Who::Disc((c.character as usize).min(CHARS - 1)));
        let grades = super::super::played_grades::daily_foe(m, d.text, who, c.over.stats);
        let here = f.is_none_or(|f| f.who.is_some());
        let sub = if here { format!("Computer - {}", letters(&c.over)) } else { format!("From the mod store - {}", letters(&c.over)) };
        let name = f.map_or_else(|| char_name(c.character as usize).to_string(), |f| f.name.clone());
        foe_card(d, here.then_some(preview), &name, &sub, grades, [x + 12.0 + (cw + 10.0) * k as f32, ly, cw, card_h]);
        preview += usize::from(here);
    }
}

/// A computer player's card: big in 3D (preview `i`; F59 none: a store character not downloaded yet, said instead),
/// its name, a line under it, and its stats as the tier sets them.
fn foe_card(d: &mut Draw, i: Option<usize>, name: &str, sub: &str, grades: [u8; 5], [x, y, w, h]: [f32; 4]) {
    let wide = w > h * 1.3;
    let stats_h = if wide { h - 44.0 } else { (h * 0.3).clamp(40.0, 80.0) };
    let model = if wide { [x, y, h * 0.8, h] } else { [x, y, w, h - stats_h - 40.0] };
    d.box3(model, 12.0, [Some(INK), Some(WHITE), Some([80.0, 100.0, 120.0])], 128.0);
    match i {
        Some(i) => d.q(Tex::Preview(i), super::super::previews::FIT, [model[0] + 4.0, model[1] + 4.0, model[2] - 8.0, model[3] - 8.0], WHITE, 128.0),
        None => {
            para(d, "Downloads from the mod store before the tier.", model[0] + 10.0, model[1] + model[3] / 2.0 - 14.0, model[2] - 20.0, 12.0, 3, WHITE);
        }
    }
    let [ix, ny, iw] = if wide { [x + model[2] + 12.0, y, w - model[2] - 12.0] } else { [x, y + model[3] + 4.0, w] };
    d.label(name, ix + iw / 2.0, ny, 16.0, iw, INK);
    d.label(sub, ix + iw / 2.0, ny + 18.0, 11.0, iw, MUTED);
    super::super::roster::stats(d, Some(grades), [ix, ny + 36.0, iw, stats_h]);
}

/// The shown run's board in `[x, y, w, h]`: place, name, characters, tiers, games, rating; your place under it when
/// it's off the rows shown.
fn leaderboard(d: &mut Draw, m: &Menu, [x, y, w, h]: [f32; 4]) {
    let dl = &m.net.daily;
    let kind = dl.kind();
    let b = dl.board_of(kind).lock().unwrap();
    let title = match (kind, dl.stock(kind)) {
        (Kind::Doubles, true) => "Stock doubles leaderboard",
        (Kind::Doubles, false) => "Modded doubles leaderboard",
        (_, true) => "Stock singles leaderboard",
        (_, false) => "Modded singles leaderboard",
    };
    d.label("TODAY", x + w / 2.0, y, 11.0, w, MUTED);
    d.label(title, x + w / 2.0, y + 14.0, 18.0, w, INK);
    let pitch = 20.0;
    let shown = (((h - 76.0) / pitch).floor().max(0.0) as usize).min(12);
    let note = match (&b.list, &b.why, b.busy) {
        (Some(l), _, _) if !l.is_empty() => None,
        (_, _, true) => Some("Reading the leaderboard...".to_string()),
        (_, Some(why), _) => Some(format!("Couldn't read the leaderboard: {why}")),
        _ => Some("Nobody has finished today's run yet.".to_string()),
    };
    let (Some(list), None) = (&b.list, note.as_ref()) else {
        para(d, note.as_deref().unwrap_or_default(), x, y + 46.0, w, 12.0, 4, INK);
        return;
    };
    let me = match kind {
        Kind::Singles => dl.saved.id.clone(),
        Kind::Doubles => pair_id(&dl.saved.id),
        Kind::Team => team_id(&dl.saved.id),
    };
    let row = |d: &mut Draw, place: usize, e: &Entry, ry: f32| {
        let mine = e.id == me;
        if mine {
            d.box3([x - 4.0, ry - 2.0, w + 8.0, pitch - 2.0], 6.0, [None, None, Some([200.0, 170.0, 80.0])], 128.0);
        }
        d.text(&format!("{place}"), x, ry, 12.0, INK);
        fit_text(d, &e.name, x + 22.0, ry, 12.0, w * 0.32, INK);
        let who = match (&e.names, e.partner_id()) {
            (Some(n), _) => n.clone(),
            (None, Some(p)) => format!("{} & {}", m.daily_id_name(&e.char_id()), m.daily_id_name(&p)),
            (None, None) => m.daily_id_name(&e.char_id()),
        };
        fit_text(d, &who, x + 26.0 + w * 0.32, ry, 12.0, w * 0.26, INK);
        let rating = e.rating.map_or("-".into(), |r| r.to_string());
        let stats = format!("{}/{TIERS}  {}-{}  {rating}", e.tiers, e.games[0], e.games[1]);
        let sw = d.width(&stats, 12.0).min(w * 0.38);
        fit_text(d, &stats, x + w - sw, ry, 12.0, w * 0.38, INK);
    };
    let head = "TIERS  GAMES  RATING";
    let hw = d.width(head, 10.0).min(w * 0.45);
    fit_text(d, head, x + w - hw, y + 42.0, 10.0, w * 0.45, MUTED);
    for (i, e) in list.iter().take(shown).enumerate() {
        row(d, i + 1, e, y + 58.0 + pitch * i as f32);
    }
    if let Some(at) = list.iter().position(|e| e.id == me).filter(|&at| at >= shown) {
        row(d, at + 1, &list[at], y + 62.0 + pitch * shown as f32);
    }
}
