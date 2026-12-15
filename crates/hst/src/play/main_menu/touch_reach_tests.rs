//! F135a: on a touch screen nothing is reachable only by a pad button. Every press a screen's key legend names that the
//! face buttons, shoulders, Select or Start send (△, □, L1/R1, L2/R2, Select, Start, R3, L3) has a drawn hit a tap
//! finds that does what the button does (a pill, a star, a row's tap area). Directions, ✕ (a tap on the row) and ○
//! (the header's Back, F135) are the screens' own.

use super::super::pointer::Act as P;
use super::super::pointer::tests::hits;
use super::super::safe_reach::touch_grid;
use super::super::{Dev, Menu, Press, Screen, default, online};
use bevy::math::Vec2;
use super::{Act, acts};

/// The presses `a`'s button sends (L1/R1 and L2/R2: either way).
fn presses(a: Act) -> Vec<Press> {
    let k = |f: fn(&mut Press)| {
        let mut p = Press::default();
        f(&mut p);
        p
    };
    match a {
        Act::Card => vec![k(|p| p.card = true)],
        Act::Page => vec![k(|p| p.page = true)],
        Act::Hand => vec![k(|p| p.hand = true)],
        Act::Name | Act::Go => vec![k(|p| p.name = true)],
        Act::Costume => vec![k(|p| p.next = true), k(|p| p.prev = true)],
        Act::Kind => vec![k(|p| p.kind_next = true), k(|p| p.kind_prev = true)],
        Act::Settings => vec![k(|p| p.settings = true)],
        Act::Mode => vec![k(|p| p.mode = true)],
        _ => vec![],
    }
}

/// Whether tapping hit `h` on `m` leaves the menu as pressing `k` does: the hit is `k`'s button on the screen.
fn same(m: &Menu, h: P, k: Press) -> bool {
    match h {
        P::Press(x) | P::Row(_, x) | P::Lobby(_, x) if x == k => return true,
        _ => {}
    }
    let (mut tapped, mut pressed) = (m.clone(), m.clone());
    let fx = tapped.point(Dev::Keys, h, true);
    let by = pressed.step(Dev::Keys, k);
    // a row's tap area focuses its row on the way (the Mode pill in the lobby's top bar)
    tapped.sel = pressed.sel;
    tapped.net.status.clone_from(&pressed.net.status);
    // (the seat card's ✕ keeps an undo of the seats as □ does not)
    tapped.assign_was.clone_from(&pressed.assign_was);
    // (Tournament's Draw: a fresh draw each time)
    if tapped.tour.preview.is_some() && pressed.tour.preview.is_some() {
        tapped.tour.preview.clone_from(&pressed.tour.preview);
    }
    let mut idle = m.clone();
    idle.step(Dev::Keys, Press::default());
    let did = format!("{pressed:?}") != format!("{idle:?}") || !by.is_empty();
    let (a, b) = (unopened(format!("{tapped:?}")), unopened(format!("{pressed:?}")));
    did && a == b && fx.ends_with(&by)
}

/// `menu` (debug-printed) without the Clubhouse's note of which tile opened the page up (the Settings tile vs Start).
fn unopened(menu: String) -> String {
    match menu.find("opener: ") {
        Some(i) => {
            let end = menu[i..].find(", ").map_or(menu.len(), |e| i + e);
            format!("{}{}", &menu[..i], &menu[end..])
        }
        None => menu,
    }
}

/// The legend acts on `m` (1P on the screen's taps, `Dev::Keys`) whose press no drawn hit sends, with their words.
fn unreached(m: &Menu) -> Vec<(Act, String)> {
    let drawn = hits(m).0;
    // hit `i`'s middle isn't under one drawn later (in the same corner's units)
    let found = |i: usize| {
        let [x, y, w, hh] = drawn[i].rect;
        let (cx, cy) = (x + w / 2.0, y + hh / 2.0);
        !drawn[i + 1..].iter().any(|o| o.anchor == drawn[i].anchor && o.act != drawn[i].act && (o.rect[0]..o.rect[0] + o.rect[2]).contains(&cx) && (o.rect[1]..o.rect[1] + o.rect[3]).contains(&cy))
    };
    acts(m, Dev::Keys)
        .into_iter()
        .filter(|(a, _)| {
            let ks = presses(*a);
            !ks.is_empty()
                && !ks.iter().any(|k| {
                    // found where it's drawn (nothing on top of it), and it is the button
                    drawn.iter().enumerate().any(|(i, h)| found(i) && same(m, h.act, *k))
                })
        })
        .collect()
}

fn base(screen: Screen) -> Menu {
    let mut m = Menu { screen, seats: [Some(Dev::Keys), None, None, None], p1: Some(Dev::Keys), ..default() };
    m.players[0].cursor = 6;
    m
}

/// The screens the task names, as their `--shot` samples stand.
fn screens() -> Vec<(&'static str, Menu)> {
    let mut v = vec![];
    v.push(("roster", base(Screen::Chars)));
    let mut m = base(Screen::Chars);
    m.doubles = true;
    v.push(("roster doubles", m));
    for s in ["gauntlet-setup", "gauntlet-ladder", "gauntlet-over", "gauntlet-roster"] {
        let mut m = base(Screen::Gauntlet);
        super::super::gauntlet::sample(&mut m, s);
        v.push((s, m));
    }
    let mut m = base(Screen::Main);
    super::super::contest::challenge_sample(&mut m, false);
    (m.screen, m.challenge.page) = (Screen::Challenge, super::super::challenge_screen::Page::List);
    v.push(("challenge-list", m));
    let mut m = base(Screen::Main);
    super::super::contest::challenge_sample(&mut m, true);
    v.push(("challenge-roster doubles", m));
    for s in ["tour-setup", "tour-six", "tour-standings", "tour-pick"] {
        let mut m = base(Screen::Tournament);
        super::super::tour::sample(&mut m, s);
        v.push((s, m));
    }
    let mut m = base(Screen::Online);
    super::super::daily_challenge::sample(&mut m);
    m.screen = Screen::Online;
    v.push(("online-daily", m));
    let mut m = base(Screen::Confirm);
    for p in &mut m.players {
        p.ready = true;
    }
    v.push(("confirm", m.clone()));
    (m.sel, m.court, m.umpire, m.picking) = (4, 8, 2, Some(2));
    v.push(("umpires", m));
    v.push(("controls", base(Screen::Controls)));
    v.push(("assign", base(Screen::Assign)));
    let mut m = base(Screen::Lobby);
    online::sample(&mut m);
    // every seat taken, so the host's Start fills no seat with a random computer player (tap and press would differ)
    if let Some(r) = m.net.room.as_mut() {
        r.seats[3] = Some(crate::net::Seat { peer: crate::net::CPU.into(), pick: crate::net::Pick::disc(4, 0) });
    }
    v.push(("lobby", m));
    let mut m = super::super::continue_screen::tests::with_saves(3);
    m.saved.open = true;
    v.push(("continue", m));
    v.push(("clubhouse", base(Screen::Main)));
    v
}

/// Phones on their sides (notch and home bar insets, none) and a tablet.
const TOUCH: [(f32, f32, [f32; 4]); 3] = [(852.0, 393.0, [59.0, 0.0, 59.0, 21.0]), (874.0, 402.0, [0.0; 4]), (1180.0, 820.0, [0.0; 4])];

/// The task's test: every legend action on each touch screen has a hit rect that does it.
#[test]
fn every_legend_action_has_a_tap() {
    let mut missing = vec![];
    for (name, m) in screens() {
      for (w, h, safe) in TOUCH {
        let mut m = Menu { grid: touch_grid(Vec2::new(w, h), safe, 1.0), ..m.clone() };
        m.skip_taken();
        for (a, word) in unreached(&m) {
            // the lobby's rows scroll where they don't fit (a finger's drag): what is off the view counts as reached
            // once the rows scrolled to their foot show it
            let scrolled = m.screen == Screen::Lobby && !unreached(&Menu { lobby_top: 1e6, ..m.clone() }).iter().any(|u| u.0 == a);
            if scrolled {
                continue;
            }
            missing.push(format!("{name} ({:?} sel {}) {w}x{h}: {a:?} \"{word}\"", m.screen, m.sel));
        }
      }
    }
    assert!(missing.is_empty(), "only a pad button reaches:\n{}", missing.join("\n"));
}

/// The user's note: on a touch screen the roster card has a Favorite button for the highlighted character, big enough
/// to see and tap (not just the tile's corner star), toggling what △ does; the card's Rename and Leave pills take taps.
#[test]
fn roster_card_has_favorite_rename_and_leave_buttons() {
    for (w, h, safe) in TOUCH {
        let mut m = Menu { grid: touch_grid(Vec2::new(w, h), safe, 1.0), ..base(Screen::Chars) };
        m.skip_taken();
        // F147: a face tapped, so the card shows it
        m.players[0].shown = true;
        let all = hits(&m).0;
        let star = |k: Press| k.card && !k.ok;
        let fav = all.iter().filter(|h| matches!(h.act, P::Press(k) if star(k))).max_by(|a, b| a.rect[2].total_cmp(&b.rect[2])).expect("a Favorite tap");
        assert!(fav.rect[2] >= 32.0 && fav.rect[3] >= 32.0, "{w}x{h}: the Favorite button is too small: {:?}", fav.rect);
        let cell = m.grid_cell(0).expect("a character under the cursor");
        let was = m.favorite(cell);
        let mut t = m.clone();
        t.point(Dev::Keys, fav.act, true);
        assert_ne!(t.favorite(cell), was, "{w}x{h}: the Favorite button's tap didn't toggle the favorite");
        let name = |k: Press| k.name && !k.ok;
        let rename = all.iter().filter(|h| matches!(h.act, P::Press(k) if name(k))).count();
        assert!(rename >= 2, "{w}x{h}: the header's name and its Rename pill take taps ({rename})");
        let back = all.iter().any(|h| matches!(h.act, P::Press(k) if k.back && !k.ok) && h.rect[1] > m.grid.view[1] + 40.0);
        assert!(!m.droppable(0) || back, "{w}x{h}: the card's Leave pill takes a tap");
    }
}
