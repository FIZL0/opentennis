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
/// B1080: the narrowest the panel beside the cards reads at; narrower, a page that doesn't fit stacks them instead.
const SIDE_MIN: f32 = 200.0;
const CARD: f32 = 34.0;

/// F78: the player's zone at the next day's start (F97: the next US Eastern midnight; a clock change before then
/// counted), in seconds east of UTC.
fn reset_offset(now: i64) -> i32 {
    let next = crate::net::daily::next_reset(now);
    #[cfg(not(target_arch = "wasm32"))]
    {
        jiff::Timestamp::from_second(next).map_or(0, |t| jiff::tz::TimeZone::system().to_offset(t).seconds())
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
    let now = crate::bug_record::unix_micros() / 1_000_000;
    (slashed(day, style.order), format!("Resets {}", reset_time(now, reset_offset(now), style.clock12)))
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
        // F85: under the name keys, the row they came from
        match self.daily_row() {
            t if t < TIERS => Some(t),
            PLAY_ROW => Some(self.net.daily.next_tier().unwrap_or(TIERS - 1)),
            _ => None,
        }
    }

    /// The computer players the panel shows big in 3D (character, costume), in preview order.
    pub(in crate::play::main_menu) fn daily_big_picks(&self) -> Vec<(Who, usize)> {
        // F84: the celebration shows no computer players
        let Some(t) = self.daily_panel_tier().filter(|_| !self.net.daily.celebrate) else { return vec![] };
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
    // B1049: the stage and its photo out to the window's edges (past the safe area and margin), the page inside the view
    super::super::arena::over_wall(d, m.grid.reach.out_to_window(m.grid.view), 0.0, &super::super::arena::ORBIT, |d| {
        d.wall(super::super::WALL);
        d.title_bar("Daily Challenge", BAND);
        d.anchor = Anchor::Centre;
    });
    // F84: every tier won: the celebration in the page's place
    if m.net.daily.celebrate {
        return super::celebrate::layout(d, m, hand_x);
    }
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
    let (sw, sx) = ((w * 0.46).min(330.0), x + (w * 0.06).min(50.0));
    let gap = (w * 0.04).min(30.0);
    let px = sx + sw + gap;
    let pw = (x + w - px).min(360.0);
    // B1080: a column too tall for the view beside a panel too narrow to read (a big Menu Size on a narrow window):
    // one over the other, the panel short enough to show whole under Leaderboard and the run line, and the whole page
    // scrolled to the cursor
    if col_h > h && pw < SIDE_MIN {
        let lx = x + (w - lw) / 2.0 + 20.0;
        let below = col_h - followed(BOARD_ROW, col_h)[0];
        // (B1100: no floor past the room under the run line, so on a very short window it never runs past the page)
        let ph = PANEL_H.min(h - below - 16.0).max(0.0);
        let total = col_h + 16.0 + ph;
        let off = scroll::offset(total, h, followed(m.sel, total));
        // B1113: where a finger's drag left it
        let off = scroll::held(d, m.screen, [lx, y, lw, h], total, (m.sel, followed(m.sel, total)), off);
        let at = scroll::mark(d);
        column(d, m, [lx, y - off, lw, col_h], hand_x);
        panel(d, m, [lx, y - off + col_h + 16.0, lw, ph]);
        scroll::clip(d, at, [y, y + h]);
        scroll::bar(d, lx + lw + 8.0, [y, y + h], total, off);
        return;
    }
    // B1080: a column taller than the view scrolls in it to the cursor
    let off = scroll::offset(col_h, h, followed(m.sel, col_h));
    // B1113: where a finger's drag left it
    let off = scroll::held(d, m.screen, [sx, y, sw, h], col_h, (m.sel, followed(m.sel, col_h)), off);
    let at = scroll::mark(d);
    column(d, m, [sx, y - off, sw, h], hand_x);
    scroll::clip(d, at, [y, y + h]);
    scroll::bar(d, sx + sw + gap / 2.0 - 2.0, [y, y + h], col_h, off);
    panel(d, m, [px, y, pw, h - 10.0]);
}

/// B1080: what a scrolled page keeps on view with row `sel` chosen, down from the column's top (its rows as `column`
/// places them): a tier's card or Play; Leaderboard down to the page's `end` (the run line under it, and stacked, the
/// panel, which shows the board on that row).
fn followed(sel: usize, end: f32) -> [f32; 2] {
    let py = 96.0 + CARD * TIERS as f32 + 6.0;
    match sel {
        PLAY_ROW => [py, py + 32.0],
        BOARD_ROW => [py + 38.0, end],
        t => [96.0 + CARD * t as f32, 96.0 + CARD * (t + 1) as f32 - 4.0],
    }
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
pub(super) fn hand(d: &mut Draw, x: f32, y: f32, h: f32, hand_x: f32) {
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
    // F135a: the name the runs go under, along the foot here too, so a touch screen reaches it from every tier
    let foot = if dl.team { 0.0 } else { super::name::NAME_H + 6.0 };
    super::name::name_line(d, m, [x + 16.0, y + h - 8.0 - super::name::NAME_H, w - 32.0]);
    let n = s.cpus.len().max(1) as f32;
    let card_h = y + h - 12.0 - foot - ly;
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

/// F86: the board's medal colours, first to third.
pub(super) const MEDALS: [[f32; 3]; 3] = [[128.0, 102.0, 16.0], [76.0, 80.0, 90.0], [108.0, 62.0, 28.0]];
/// F86: a tier bar's cleared and missed segments.
const BAR_ON: [f32; 3] = [44.0, 96.0, 52.0];
const BAR_OFF: [f32; 3] = [100.0, 98.0, 104.0];
/// F86: the player's own row.
pub(super) const MINE: [f32; 3] = [128.0, 116.0, 60.0];

impl Menu {
    /// F86: the character a board entry names as a roster face: a disc character, or a mod character on this machine
    /// (`None`: one this machine doesn't have).
    fn daily_board_who(&self, c: &board::CharId) -> Option<Who> {
        match c {
            board::CharId::Disc(n) => Some(Who::Disc((*n as usize).min(CHARS - 1))),
            board::CharId::Mod(id) => (0..self.own_mods()).find(|&i| self.mods[i].id == *id).map(Who::Mod),
        }
    }

    /// F86: the mod characters' faces the Leaderboard shows (a disc character's comes off the disc's sheet), for the
    /// face baker while the Daily page is up.
    pub(in crate::play::main_menu) fn daily_board_faces(&self) -> Vec<Who> {
        let d = &self.net.daily;
        if !d.open && !d.team || self.daily_panel_tier().is_some() {
            return vec![];
        }
        let b = d.board_of(d.kind()).lock().unwrap();
        let list = b.list.as_deref().unwrap_or_default();
        let mut seen = std::collections::HashSet::new();
        list.iter().flat_map(|e| [Some(e.char_id()), e.partner_id()]).flatten().filter_map(|c| self.daily_board_who(&c)).filter(|w| matches!(w, Who::Mod(_)) && seen.insert(*w)).collect()
    }
}

/// The shown run's board in `[x, y, w, h]`: how many are on it and when it resets; each row's place (a medal for the
/// top three), face(s), name, tiers as a bar, games and rating; your row highlighted, and your place under the rows
/// when it's off them.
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
    let reset = crate::net::daily::reset_in(crate::bug_record::unix_micros() / 1_000_000);
    d.label("TODAY", x + w / 2.0, y, 11.0, w, MUTED);
    d.label(title, x + w / 2.0, y + 14.0, 18.0, w, INK);
    let note = match (&b.list, &b.why, b.busy) {
        (Some(l), _, _) if !l.is_empty() => None,
        (_, _, true) => Some("Reading the leaderboard...".to_string()),
        (_, Some(why), _) => Some(format!("Couldn't read the leaderboard: {why}")),
        _ => Some("Nobody has finished today's run yet.".to_string()),
    };
    // F85: the name the runs go under, along the bottom
    super::name::name_line(d, m, [x, y + h - super::name::NAME_H, w]);
    let h = h - super::name::NAME_H;
    let (Some(list), None) = (&b.list, note.as_ref()) else {
        d.label(&reset, x + w / 2.0, y + 38.0, 11.0, w, MUTED);
        para(d, note.as_deref().unwrap_or_default(), x, y + 58.0, w, 12.0, 4, INK);
        return;
    };
    let count = match list.len() {
        1 => "1 player".to_string(),
        n => format!("{n} players"),
    };
    d.label(&format!("{count}  -  {reset}"), x + w / 2.0, y + 38.0, 11.0, w, MUTED);
    let me = match kind {
        Kind::Singles => dl.player_id(),
        Kind::Doubles => pair_id(&dl.player_id()),
        Kind::Team => team_id(&dl.player_id()),
    };
    let mine = list.iter().position(|e| e.id == me);
    // the columns from the right: rating, games, the tier bar; the place, faces and name from the left
    let pitch = 24.0;
    let rate_w = d.width("100", 12.0).max(d.width("RATING", 9.0));
    let games_w = d.width("00-00", 12.0).max(d.width("GAMES", 9.0));
    let seg = ((w * 0.13 - 4.0 * 1.5) / TIERS as f32).clamp(3.0, 8.0);
    let bar_w = seg * TIERS as f32 + 1.5 * (TIERS - 1) as f32;
    let rate_x = x + w - rate_w / 2.0;
    let games_x = rate_x - rate_w / 2.0 - 8.0 - games_w / 2.0;
    let bar_x = games_x - games_w / 2.0 - 10.0 - bar_w;
    let two = list.iter().any(|e| e.partner_id().is_some());
    let face = 20.0;
    let faces_w = if two { face * 1.6 } else { face };
    let name_x = x + 24.0 + faces_w + 6.0;
    let name_w = (bar_x - 8.0 - name_x).max(10.0);
    let head_y = y + 56.0;
    for (word, cx) in [("TIERS", bar_x + bar_w / 2.0), ("GAMES", games_x), ("RATING", rate_x)] {
        d.label(word, cx, head_y, 9.0, games_w + 10.0, MUTED);
    }
    let top = head_y + 14.0;
    // the footer line: your place (always), under the rows
    let foot_h = 18.0;
    let room = ((y + h - foot_h - top) / pitch).floor().max(0.0) as usize;
    let off = mine.is_some_and(|at| at >= room);
    let shown = if off { room.saturating_sub(1) } else { room }.min(list.len());
    let row = |d: &mut Draw, place: usize, e: &Entry, ry: f32| {
        let ink = INK;
        if e.id == me {
            d.box3([x - 6.0, ry, w + 12.0, pitch - 2.0], (pitch - 2.0) / 2.0, [None, None, Some(MINE)], 128.0);
        }
        let mid = ry + (pitch - 2.0) / 2.0;
        match MEDALS.get(place - 1) {
            Some(&medal) => {
                d.disc([x - 1.0, mid - 9.5, 19.0, 19.0], INK);
                d.disc([x + 0.5, mid - 8.0, 16.0, 16.0], medal);
                d.label(&place.to_string(), x + 8.5, mid - 6.5, 11.0, 16.0, WHITE);
            }
            None => d.label(&place.to_string(), x + 8.5, mid - 7.0, 12.0, 22.0, ink),
        }
        let picks = [Some(e.char_id()), e.partner_id()];
        let fx = x + 24.0 + face / 2.0;
        for (k, c) in picks.iter().enumerate().rev() {
            let Some(c) = c else { continue };
            let cx = fx + face * 0.6 * k as f32;
            match m.daily_board_who(c) {
                Some(w) => super::super::face_frame(d, super::super::cell_face(Some(w)), cx, mid, face, WHITE),
                // a mod character this machine doesn't have: its name's first letter
                None => {
                    d.disc([cx - face / 2.0, mid - face / 2.0, face, face], INK);
                    d.disc([cx - face / 2.0 + 1.5, mid - face / 2.0 + 1.5, face - 3.0, face - 3.0], [62.0, 60.0, 75.0]);
                    // the entry's shown names (F58) carry a mod character's name; its id otherwise
                    let name = e.names.as_deref().and_then(|n| n.split(" & ").nth(k)).map_or_else(|| m.daily_id_name(c), str::to_string);
                    let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
                    d.label(&initial, cx, mid - 6.0, 11.0, face, WHITE);
                }
            }
        }
        let who = match (&e.names, e.partner_id()) {
            (Some(n), _) => n.clone(),
            (None, Some(p)) => format!("{} & {}", m.daily_id_name(&e.char_id()), m.daily_id_name(&p)),
            (None, None) => m.daily_id_name(&e.char_id()),
        };
        // F113: a run signed under an account wears its ID's tag
        let name = e.account_tag().map_or_else(|| e.name.clone(), |t| format!("{} {t}", e.name));
        fit_text(d, &name, name_x, ry + 1.0, 12.0, name_w, ink);
        fit_text(d, &who, name_x, ry + 13.0, 8.0, name_w, MUTED);
        for t in 0..TIERS {
            let fill = if t < e.tiers as usize { BAR_ON } else { BAR_OFF };
            d.box3([bar_x + (seg + 1.5) * t as f32, mid - 4.0, seg, 8.0], 1.5, [None, None, Some(fill)], 128.0);
        }
        d.label(&format!("{}-{}", e.games[0], e.games[1]), games_x, mid - 7.0, 12.0, games_w + 6.0, ink);
        d.label(&e.rating.map_or("-".into(), |r| r.to_string()), rate_x, mid - 7.0, 12.0, rate_w + 4.0, ink);
    };
    for (i, e) in list.iter().take(shown).enumerate() {
        row(d, i + 1, e, top + pitch * i as f32);
    }
    if let Some(at) = mine.filter(|_| off) {
        let gap_y = top + pitch * shown as f32;
        if shown > 0 {
            d.label("...", x + 8.5, gap_y - 8.0, 11.0, 20.0, MUTED);
        }
        row(d, at + 1, &list[at], gap_y);
    }
    let you = match mine {
        Some(at) => format!("Your place: {} of {}", at + 1, list.len()),
        None => "You're not on today's board yet: finish a run to join it.".into(),
    };
    d.label(&you, x + w / 2.0, y + h - foot_h + 2.0, 12.0, w, INK);
}
