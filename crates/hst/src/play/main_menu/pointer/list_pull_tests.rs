//! B1113: the lists B1091 left stepping their cursor on a finger's drag (Settings' Controls table, the tournament's
//! people list, the online hosts list, Continue's cards, the Daily page, the Gauntlet ladder's card, the online lobby)
//! keep a scroll position of their own: a drag moves them pixel for pixel under the finger, the highlight staying on
//! its row.

use std::time::Duration;

use bevy::input::touch::{TouchInput, TouchPhase};

use super::super::{Dev, Effect, Grid, Menu, Screen};
use super::*;

const FRAME: Duration = Duration::from_millis(16);

/// A window `w`×`h` px at Menu Size `k`, its menu `m`.
struct View {
    w: f32,
    h: f32,
    k: f32,
}

/// The `pointer` system on view `v` showing `m`'s screen.
fn app(m: &Menu, v: &View) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(FRAME));
    app.init_resource::<Pending>().insert_resource(PinnedView(v.k)).add_systems(Update, pointer);
    let win = app.world_mut().spawn((Window { resolution: (v.w as u32, v.h as u32).into(), ..default() }, PrimaryWindow)).id();
    app.insert_resource(Hits(super::tests::hits(m).0, None));
    app.update();
    (app, win)
}

/// One frame with finger 9's `phase` at `p` (window px), its acts played on `m` (only sounds back).
fn frame(app: &mut App, win: Entity, m: &mut Menu, phase: TouchPhase, p: Vec2) {
    app.world_mut().write_message(TouchInput { phase, position: p, window: win, force: None, id: 9 });
    app.update();
    let acts = std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0);
    for (a, tap) in acts {
        for fx in m.point(Dev::Keys, a, tap) {
            assert!(matches!(fx, Effect::Sound(_)), "{fx:?}");
        }
    }
}

/// Hit `h`'s middle in window px on view `v`.
fn middle(h: &Hit, v: &View) -> Vec2 {
    let (share, vshare) = widescreen::menu_shares(v.w / v.h, v.k);
    let (left, wide) = widescreen::place(h.rect[0], h.rect[2], share, h.anchor);
    let (top, tall) = widescreen::vplace_in(h.rect[1], h.rect[3], vshare, h.anchor);
    Vec2::new((left + wide / 2.0) / 100.0 * v.w, (top + tall / 2.0) / 100.0 * v.h)
}

/// How far (menu units) `d` window px is on view `v`, down (`across` false) or across.
fn units(d: f32, v: &View, across: bool) -> f32 {
    let (share, vshare) = widescreen::menu_shares(v.w / v.h, v.k);
    if across { d / v.w * 640.0 / share } else { d / v.h * 448.0 / vshare }
}

/// The hit drawn on `m` for which `pick` holds.
fn find(m: &Menu, pick: &dyn Fn(&Hit) -> bool) -> Option<Hit> {
    super::tests::hits(m).0.into_iter().find(|h| pick(h))
}

/// A finger down on the middle of the hit `pick` finds on `m` (view `v`), moved `step` px a frame for five frames
/// (`across`: sideways), then held and lifted: the hit moved the finger's distance (less the slop) its way, pixel for
/// pixel, and the cursor stayed where it was. `edge`: which side of the hit to measure (0 its top / left, 1 its foot /
/// right; the side away from where the list cuts it).
fn follows(what: &str, mut m: Menu, v: &View, pick: &dyn Fn(&Hit) -> bool, step: f32, across: bool, edge: usize) -> Menu {
    let h = find(&m, pick).unwrap_or_else(|| panic!("{what}: nothing to drag"));
    let side = |r: [f32; 4]| if across { r[0] + edge as f32 * r[2] } else { r[1] + edge as f32 * r[3] };
    let (sel, from) = (m.sel, side(h.rect));
    let (mut app, win) = app(&m, v);
    let p = middle(&h, v);
    let way = if across { Vec2::new(step, 0.0) } else { Vec2::new(0.0, step) };
    frame(&mut app, win, &mut m, TouchPhase::Started, p);
    for i in 1..=5 {
        frame(&mut app, win, &mut m, TouchPhase::Moved, p + way * i as f32);
    }
    for _ in 0..10 {
        frame(&mut app, win, &mut m, TouchPhase::Moved, p + way * 5.0);
    }
    frame(&mut app, win, &mut m, TouchPhase::Ended, p + way * 5.0);
    assert_eq!(m.sel, sel, "{what}: the highlight stays on its row");
    let now = find(&m, pick).unwrap_or_else(|| panic!("{what}: the row went off view"));
    let gone = side(now.rect) - from;
    let want = units((5.0 * step.abs() - fling::SLOP_DRAG) * step.signum(), v, across);
    assert!((gone - want).abs() < 0.6, "{what}: the row moved {gone}, the finger {want}");
    m
}

/// The hit's act is a row with index `i`.
fn row(i: usize) -> impl Fn(&Hit) -> bool {
    move |h: &Hit| matches!(h.act, Act::Row(r, _) if r == i)
}

/// The rows' indices on view, top to bottom.
fn rows_on(m: &Menu) -> Vec<usize> {
    let mut rows: Vec<(f32, usize)> = super::tests::hits(m).0.iter().filter_map(|h| match h.act {
        Act::Row(r, _) => Some((h.rect[1], r)),
        _ => None,
    }).collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.dedup_by_key(|r| r.1);
    rows.into_iter().map(|r| r.1).collect()
}

const WIDE: View = View { w: 800.0, h: 450.0, k: 1.25 };

#[test]
fn the_controls_table_follows_the_finger() {
    let m = Menu { screen: Screen::Controls, grid: Grid::fit_at(WIDE.w / WIDE.h, WIDE.k), ..default() };
    let n = super::super::controls::action_names().count();
    assert!(find(&m, &row(super::super::options::controls_cell(n - 1, false))).is_none(), "the table scrolls");
    // the third action's Controller cell, dragged up
    let _ = follows("Controls", m, &WIDE, &row(super::super::options::controls_cell(2, false)), -5.0, false, 0);
}

#[test]
fn the_hosts_list_follows_the_finger() {
    let v = View { w: 800.0, h: 450.0, k: 2.0 };
    let mut m = Menu { screen: Screen::Online, grid: Grid::fit_at(v.w / v.h, v.k), ..default() };
    m.net.hosts = Some(0);
    let on = rows_on(&m);
    assert!(on.len() >= 2 && find(&m, &row(on.len())).is_none(), "the list scrolls: {on:?}");
    let _ = follows("Hosts", m, &v, &row(1), -5.0, false, 0);
}

#[test]
fn the_tournament_list_follows_the_finger() {
    let v = View { w: 800.0, h: 450.0, k: 2.0 };
    let mut m = Menu { screen: Screen::Tournament, grid: Grid::fit_at(v.w / v.h, v.k), ..default() };
    super::super::tour::sample(&mut m, "tour-six");
    m.sel = 0;
    let on = rows_on(&m);
    let lines = m.tour_lines().len();
    assert!(on.len() >= 3 && on.len() < lines, "the list scrolls: {on:?} of {lines}");
    // a person's line in the middle of the list, dragged up
    let _ = follows("Tournament", m, &v, &row(on[on.len() / 2]), -5.0, false, 0);
}

#[test]
fn the_daily_page_follows_the_finger() {
    let v = View { w: 800.0, h: 450.0, k: 1.5 };
    let net = super::super::online::View { cfg: Some(crate::net::Online { name: "Robin".into(), ..Default::default() }), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    super::super::daily_challenge::sample(&mut m);
    m.net.daily.open = true;
    m.grid = Grid::fit_at(v.w / v.h, v.k);
    let on = rows_on(&m);
    assert!(on.len() >= 2, "{on:?}");
    let _ = follows("Daily", m, &v, &row(on[1]), -5.0, false, 0);
}

#[test]
fn the_gauntlet_card_follows_the_finger() {
    super::super::gauntlet::set_ranks(&gauntlet_ranks());
    let v = View { w: 800.0, h: 450.0, k: 1.5 };
    let mut m = Menu { screen: Screen::Gauntlet, grid: Grid::fit_at(v.w / v.h, v.k), ..default() };
    super::super::gauntlet::sample(&mut m, "gauntlet-ladder-rules");
    // the cursor on Play: the card shows its foot; a finger down it pulls the players' cards down into view
    let _ = follows("Gauntlet", m, &v, &row(2), 5.0, false, 1);
}

#[test]
fn the_continue_cards_follow_the_finger() {
    let v = View { w: 640.0, h: 480.0, k: 1.5 };
    let mut m = super::super::continue_screen::tests::with_saves(12);
    m.saved.open = true;
    m.grid = Grid::fit_at(v.w / v.h, v.k);
    // (a card past the room's right edge: the row scrolls)
    let right = find(&m, &row(m.saved.list.len() - 1)).map_or(f32::INFINITY, |h| h.rect[0]);
    assert!(right > m.grid.view[2], "the row scrolls: the last card at {right}");
    // the chosen first card, dragged left
    let _ = follows("Continue", m, &v, &row(0), -5.0, true, 0);
}

#[test]
fn the_lobby_follows_the_finger() {
    let (a, k) = (21.0 / 9.0, 2.0);
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::online::sample(&mut m);
    m.net.joinable = false;
    m.net.hosting = true;
    let k = super::super::online::lobby_scale::scale(&m, a, super::super::fit_scale(Screen::Lobby, a, k));
    m.grid = Grid::fit_at(a, k);
    let v = View { w: 1050.0, h: 450.0, k };
    assert!(m.lobby_rows().extra > 0.0, "the lobby scrolls");
    // a seat's card or a setting under the area's top (not cut by it), a finger up it
    let top = m.lobby_area()[0];
    let pick = move |h: &Hit| matches!(h.act, Act::Row(..)) && h.rect[1] > top + 20.0;
    let mut m = follows("Lobby", m, &v, &pick, -4.0, false, 0);
    // the menu's every-frame follow leaves it there; the cursor moving makes it the cursor's again
    let off = m.lobby_rows().off;
    assert!(off > 0.0);
    assert!(!super::super::online::lobby_scroll::follow(&mut m) && m.lobby_rows().off == off, "the drag stays");
    m.sel = if m.sel == 0 { 1 } else { 0 };
    super::super::online::lobby_scroll::follow(&mut m);
    assert!(!super::pull::lobby_held(&m), "the cursor's again");
}

#[test]
fn the_challenge_list_follows_the_finger() {
    let v = View { w: 800.0, h: 450.0, k: 1.5 };
    let mut m = Menu { grid: Grid::fit_at(v.w / v.h, v.k), ..default() };
    // twenty first-class matches
    use hst_data::challenge::{Match, Opponent};
    let foe = Opponent { ai_row: 4, formation: 0, costume: Some(1), handicap: None, weak_row: None };
    let t: Vec<Match> = (0..20)
        .map(|id| Match { id, rank: 0, wins_needed: 1, needs: [None, None], doubles: false, court: None, sets: 1, games: 4, grade: None, handicap: None, reward: None, fixed_camera: false, markers_off: false, opponents: vec![foe] })
        .collect();
    m.challenge.progress = Some(crate::play::challenge::Progress::new(&t));
    m.challenge.table = std::sync::Arc::new(t);
    (m.screen, m.challenge.page) = (Screen::Challenge, super::super::challenge_screen::Page::List);
    m.sel = 0;
    let n = m.challenge.rows(m.challenge.class).len();
    assert!(find(&m, &row(n - 1)).is_none(), "the list scrolls ({n} matches)");
    let _ = follows("Challenge", m, &v, &row(1), -5.0, false, 0);
}

/// The Gauntlet tests' made-up ladder (`gauntlet::tests::ranks`: they share the menu's ranks).
fn gauntlet_ranks() -> Vec<u8> {
    let mut v = vec![0u8; 14 * 10];
    for ch in 0..14 {
        v[ch] = ch as u8;
        v[14 + ch] = ch as u8 + 1;
        v[42 + ch] = ch as u8 + 2;
        for row in [84, 98, 126] {
            v[row + ch] = (ch / 4) as u8;
        }
    }
    v
}


#[test]
fn a_drag_above_the_lobby_rows_leaves_them() {
    // B1114: a finger going down on the top bar (above the rows area) and dragged up doesn't scroll the rows
    let (a, k) = (21.0 / 9.0, 2.0);
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::online::sample(&mut m);
    m.net.joinable = false;
    m.net.hosting = true;
    let k = super::super::online::lobby_scale::scale(&m, a, super::super::fit_scale(Screen::Lobby, a, k));
    m.grid = Grid::fit_at(a, k);
    let v = View { w: 1050.0, h: 450.0, k };
    assert!(m.lobby_rows().extra > 0.0, "the lobby scrolls");
    let top = m.lobby_area()[0];
    let h = find(&m, &|h: &Hit| h.rect[1] + h.rect[3] < top && h.rect[3] > 0.0).expect("something above the rows");
    let (mut app, win) = app(&m, &v);
    let p = middle(&h, &v);
    frame(&mut app, win, &mut m, TouchPhase::Started, p);
    for i in 1..=5 {
        frame(&mut app, win, &mut m, TouchPhase::Moved, p + Vec2::new(0.0, -4.0 * i as f32));
    }
    frame(&mut app, win, &mut m, TouchPhase::Ended, p + Vec2::new(0.0, -20.0));
    assert_eq!(m.lobby_top, 0.0, "a drag from {h:?} scrolled the rows");
}
