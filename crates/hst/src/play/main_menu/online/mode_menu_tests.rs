//! B938: the online lobby's one Mode menu: the host's mode pill opens it from every mode, on that mode; each choice
//! takes the lobby to its mode; no other mode popup is left; it fits at any aspect ratio and on a phone.

use super::super::pointer::tests::{hits, text_with_mods};
use super::super::pointer::{Act, OK};
use super::super::{Dev, Effect, Grid, Menu, Press, Screen};
use super::mode_menu::{Choice, choice, count};
use super::{Fx, Item, sample};
use crate::net::daily::TEAM_DAILY;
use crate::net::{Cmd, TEAM_CHALLENGE, TEAM_GAUNTLET};

const NONE: Press = Press { ok: false, ..OK };

fn host_lobby() -> Menu {
    let mut m = Menu { screen: Screen::Lobby, seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
    sample(&mut m);
    m.net.hosting = true;
    m.sel = m.items().iter().position(|&it| it == Item::Seat(1)).unwrap();
    m
}

/// A host's lobby in mode `ch`.
fn lobby_in(ch: Choice) -> Menu {
    let mut m = host_lobby();
    let r = m.net.room.as_mut().unwrap();
    (r.team, r.tour, r.doubles) = (0, false, false);
    match ch {
        Choice::Match(d) => r.doubles = d,
        Choice::Tour(d) => {
            (r.tour, r.doubles) = (true, true);
            m.net.team.cup_doubles = d;
        }
        Choice::Team(t) => (r.team, r.doubles) = (t, true),
    }
    m
}

fn modes() -> Vec<Choice> {
    (0..count()).filter_map(choice).collect()
}

fn nets(fx: &[Effect]) -> Vec<Cmd> {
    fx.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

/// The choices read Match Singles / Doubles, Tournament Singles / Doubles, Gauntlet / Challenge / Daily challenge; F82:
/// no Cancel pill (○ cancels).
#[test]
fn the_menu_has_every_mode_once() {
    let all: Vec<_> = (0..count()).filter_map(choice).collect();
    let want = [Choice::Match(false), Choice::Match(true), Choice::Tour(false), Choice::Tour(true), Choice::Team(TEAM_GAUNTLET), Choice::Team(TEAM_CHALLENGE), Choice::Team(TEAM_DAILY)];
    assert_eq!(all, want);
}

/// The host's mode pill (L3 in the lobby, ✕ or a tap on the Mode pill, L3 on the online select; F81) opens the Mode menu
/// from every mode, on that mode, sending nothing (no cycling); ○ closes it with the lobby as it was.
#[test]
fn pill_opens_the_menu_from_every_mode() {
    for now in modes() {
        for how in 0..4 {
            let mut m = lobby_in(now);
            let focus = m.sel;
            let fx = match how {
                0 => m.step(Dev::Keys, Press { mode: true, ..NONE }),
                1 => {
                    m.sel = m.items().iter().position(|&it| it == Item::Mode).unwrap();
                    m.step(Dev::Keys, OK)
                }
                2 => {
                    m.sel = m.items().iter().position(|&it| it == Item::Mode).unwrap();
                    m.point(Dev::Keys, Act::Press(OK), true)
                }
                _ => {
                    m.screen = Screen::Chars;
                    m.step(Dev::Keys, Press { mode: true, ..NONE })
                }
            };
            assert!(m.net.team.ask && m.screen == Screen::Lobby, "{now:?} {how}: the menu is up");
            assert_eq!(nets(&fx), vec![], "{now:?} {how}: nothing sent");
            assert_eq!(choice(m.net.ask_row), Some(now), "{now:?} {how}: on the lobby's mode");
            assert_eq!(m.mode_now(), Some(now), "{now:?} {how}: the mode marked");
            let fx = m.step(Dev::Keys, Press { back: true, ..NONE });
            assert!(!m.net.team.ask && nets(&fx).is_empty(), "{now:?} {how}: ○ changes nothing");
            if how == 0 {
                assert_eq!((m.screen, m.sel), (Screen::Lobby, focus));
            }
            if how == 3 {
                assert_eq!(m.screen, Screen::Chars, "back on the select");
            }
        }
    }
}

/// Every choice takes the lobby to its mode, picked with ✕ or tapped, from every other mode; its own mode sends
/// nothing.
#[test]
fn every_choice_switches_to_its_mode() {
    for from in modes() {
        for i in 0..count() {
            let to = choice(i).unwrap();
            for tap in [false, true] {
                let mut m = lobby_in(from);
                m.step(Dev::Keys, Press { mode: true, ..NONE });
                let fx = if tap {
                    m.point(Dev::Keys, Act::Row(i, OK), true)
                } else {
                    let mut fx = Vec::new();
                    // the arrows reach it: ↑↓ to its group, ←→ along it
                    for _ in 0..12 {
                        if m.net.ask_row == i {
                            break;
                        }
                        let k = if super::mode_menu::spot_of(m.net.ask_row).0 != super::mode_menu::spot_of(i).0 {
                            Press { down: true, ..NONE }
                        } else if m.net.ask_row < i {
                            Press { right: true, ..NONE }
                        } else {
                            Press { left: true, ..NONE }
                        };
                        fx.extend(m.step(Dev::Keys, k));
                    }
                    assert_eq!(m.net.ask_row, i, "{from:?} → {to:?}: the arrows reach it");
                    fx.extend(m.step(Dev::Keys, OK));
                    fx
                };
                let at = format!("{from:?} → {to:?} (tap {tap})");
                assert!(!m.net.team.ask, "{at}: closed");
                let sent = nets(&fx);
                let want = match to {
                    _ if to == from => vec![],
                    Choice::Match(d) => vec![Cmd::Doubles(d)],
                    // in Tournament already only the cup's format changes
                    Choice::Tour(d) if matches!(from, Choice::Tour(_)) => {
                        assert_eq!(m.net.team.cup_doubles, d, "{at}");
                        vec![]
                    }
                    Choice::Tour(d) => {
                        assert_eq!(m.net.team.cup_doubles, d, "{at}");
                        vec![Cmd::Tour(true)]
                    }
                    Choice::Team(t) => vec![Cmd::TeamUp(t)],
                };
                assert_eq!(sent, want, "{at}");
            }
        }
    }
}

/// The arrows move in 2D: ← → along a group, ↑ ↓ between groups on the nearest column, round from Team up to Match.
#[test]
fn arrows_move_across_and_down() {
    let mut m = lobby_in(Choice::Match(false));
    m.step(Dev::Keys, Press { mode: true, ..NONE });
    let mut go = |k: Press| {
        m.step(Dev::Keys, k);
        choice(m.net.ask_row).unwrap()
    };
    let (up, down, left, right) = (Press { up: true, ..NONE }, Press { down: true, ..NONE }, Press { left: true, ..NONE }, Press { right: true, ..NONE });
    assert_eq!(go(left), Choice::Match(false), "no wrap along a group");
    assert_eq!(go(right), Choice::Match(true));
    assert_eq!(go(right), Choice::Match(true));
    assert_eq!(go(down), Choice::Tour(true));
    assert_eq!(go(down), Choice::Team(TEAM_CHALLENGE));
    assert_eq!(go(right), Choice::Team(TEAM_DAILY));
    assert_eq!(go(up), Choice::Tour(true), "the nearest column");
    assert_eq!(go(down), Choice::Team(TEAM_CHALLENGE));
    assert_eq!(go(down), Choice::Match(true), "round to the top, the nearest column");
    assert_eq!(go(up), Choice::Team(TEAM_CHALLENGE));
}

/// F82: ○ closes the menu with the lobby as it was, and there's no Cancel pill to tap.
#[test]
fn circle_cancels() {
    for now in modes() {
        let mut m = lobby_in(now);
        m.step(Dev::Keys, Press { mode: true, ..NONE });
        let fx = m.step(Dev::Keys, Press { back: true, ..NONE });
        assert!(!m.net.team.ask && nets(&fx).is_empty(), "{now:?}");
        assert_eq!(m.mode_now(), Some(now));
    }
}

/// F82 (concept K19's option C): every pill the same size, each group's pills on the same columns from the left, and
/// every choice's words whole (Daily challenge too), never squeezed.
#[test]
fn pills_are_equal_and_words_whole() {
    use super::super::{Bindings, Tex, drawn};
    let t = text_with_mods(0);
    let mut m = lobby_in(Choice::Match(false));
    m.step(Dev::Keys, Press { mode: true, ..NONE });
    let d = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0);
    let rows: Vec<_> = d.hits.iter().filter(|h| matches!(h.act, Act::Row(..))).map(|h| h.rect).collect();
    assert_eq!(rows.len(), count());
    for (i, r) in rows.iter().enumerate() {
        assert!((r[2] - rows[0][2]).abs() < 0.01 && (r[3] - rows[0][3]).abs() < 0.01, "{:?}: one size", choice(i));
        let col = super::mode_menu::spot_of(i).1;
        // Team up (the last group) has every column
        let team = count() - 3;
        assert!((r[0] - rows[team + col][0]).abs() < 0.01, "{:?}: on column {col}", choice(i));
    }
    // a glyph squeezed across is narrower for its height than the unsqueezed ones (the headings)
    let fonts: Vec<_> = d.out.iter().filter(|q| q.tex == Tex::Font).map(|q| q.dst).collect();
    let whole = fonts.iter().map(|q| q[2] / q[3]).fold(0.0, f32::max);
    for (i, r) in rows.iter().enumerate() {
        let inside: Vec<_> = fonts.iter().filter(|q| q[0] + q[2] / 2.0 > r[0] && q[0] + q[2] / 2.0 < r[0] + r[2] && q[1] + q[3] / 2.0 > r[1] && q[1] + q[3] / 2.0 < r[1] + r[3]).collect();
        assert!(!inside.is_empty(), "{:?}: its words on it", choice(i));
        for q in inside {
            assert!((q[2] / q[3] - whole).abs() < 1e-4, "{:?}: words whole", choice(i));
        }
    }
}

/// No other mode popup is left: the Mode menu is the only one up, the Clubhouse's Tournament tile opens it (on
/// Tournament) over Who's playing?, and there its Match and Team up choices take the lobby to that mode.
#[test]
fn no_other_mode_popup_is_left() {
    use super::super::home::Row;
    for now in modes() {
        let mut m = lobby_in(now);
        m.step(Dev::Keys, Press { mode: true, ..NONE });
        assert_eq!((m.net.team.ask, m.net.team.format_page), (true, None), "{now:?}: one popup");
        // drawn as the Mode menu: one tap target per choice and nothing else
        let rows = hits(&m).0.iter().filter(|h| matches!(h.act, Act::Row(..))).count();
        assert_eq!(rows, count(), "{now:?}");
    }
    let tile = || {
        let mut m = Menu::default();
        m.seats[0] = Some(Dev::Keys);
        m.club_online(Row::Tournament, &mut Vec::new());
        m
    };
    let m = tile();
    assert!(m.mode_menu_page_up() && !m.net.team.ask, "the tile: the Mode menu over Who's playing?");
    assert_eq!(m.net.team.format_page.and_then(choice), Some(Choice::Tour(false)), "on Tournament");
    assert_eq!(hits(&m).0.iter().filter(|h| matches!(h.act, Act::Row(..))).count(), count(), "the same menu");
    for to in [Choice::Match(true), Choice::Team(TEAM_DAILY)] {
        let mut m = tile();
        let mut out = Vec::new();
        *m.tour_cursor() = (0..count()).position(|i| choice(i) == Some(to)).unwrap();
        m.tour_step(Dev::Keys, OK, &mut out);
        let want = if let Choice::Team(t) = to { Cmd::TeamUp(t) } else { Cmd::Doubles(true) };
        assert!(nets(&out).contains(&want), "{to:?}: {out:?}");
        assert!(!m.mode_menu_page_up() && m.screen == Screen::Lobby && !m.cup_page(), "{to:?}: into the lobby");
    }
}

/// `a` and `b` overlap (more than a hair).
fn meet(a: [f32; 4], b: [f32; 4]) -> bool {
    a[0] < b[0] + b[2] - 0.01 && b[0] < a[0] + a[2] - 0.01 && a[1] < b[1] + b[3] - 0.01 && b[1] < a[1] + a[3] - 0.01
}

/// At any aspect ratio, desktop or phone, over the lobby and over Who's playing?: every choice is on screen under the
/// lobby's header, none over another, each a usable size and its own shape (never stretched).
#[test]
fn the_menu_fits_any_aspect_and_phones() {
    let _ = text_with_mods(0);
    let views = [(4.0 / 3.0, 1.0), (16.0 / 9.0, 1.0), (21.0 / 9.0, 1.0), (19.5 / 9.0, 1.3), (16.0 / 9.0, 1.3), (9.0 / 16.0, 1.3), (9.0 / 19.5, 1.5)];
    for (aspect, k) in views {
        let mut m = lobby_in(Choice::Team(TEAM_GAUNTLET));
        m.grid = Grid::fit_at(aspect, k);
        m.step(Dev::Keys, Press { mode: true, ..NONE });
        let [l, _, r, b] = m.grid.view;
        let [top, _] = m.popup_room();
        let rows: Vec<_> = hits(&m).0.into_iter().filter(|h| matches!(h.act, Act::Row(..))).map(|h| h.rect).collect();
        assert_eq!(rows.len(), count(), "{aspect} {k}");
        let h0 = rows[0][3];
        for (i, &q) in rows.iter().enumerate() {
            let at = format!("{aspect} k {k}: {:?} {q:?}", choice(i));
            assert!(q[0] >= l && q[0] + q[2] <= r && q[1] >= top - 0.01 && q[1] + q[3] <= b + 0.01, "{at}: off the room {l} {top} {r} {b}");
            assert!((q[3] - h0).abs() < 0.01 && q[3] >= 12.0, "{at}: every pill the same usable height");
            for &o in &rows[i + 1..] {
                assert!(!meet(q, o), "{at}: over {o:?}");
            }
        }
    }
}
