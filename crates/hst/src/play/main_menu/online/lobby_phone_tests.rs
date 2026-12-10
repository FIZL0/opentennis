//! B1098: the online lobby's top bar on a phone on its side is drawn as tall as the select's Back pill, and nothing
//! in it overlaps.

use super::super::super::safe_reach::touch_grid;
use super::super::super::{Menu, Screen, roster::PY};
use bevy::math::Vec2;
use bevy::prelude::default;

/// Phones on their sides (with and without the notch and home bar insets), and a 4:3 tablet that keeps the mockup's
/// size.
const PHONES: [(f32, f32, [f32; 4]); 3] = [(874.0, 402.0, [0.0; 4]), (874.0, 402.0, [62.0, 0.0, 62.0, 21.0]), (852.0, 393.0, [59.0, 0.0, 59.0, 21.0])];

fn apart(a: [f32; 4], c: [f32; 4]) -> bool {
    a[0] + a[2] <= c[0] + 0.01 || c[0] + c[2] <= a[0] + 0.01 || a[1] + a[3] <= c[1] + 0.01 || c[1] + c[3] <= a[1] + 0.01
}

/// The top bar's pills (Settings, Copy link, Public, the code's place, Singles / Doubles) on a phone are about as tall
/// as the Back pill, inside the view, clear of each other and of the title tab, at Menu Size 100 % and bigger.
#[test]
fn the_top_bar_pills_are_as_tall_as_back_on_a_phone() {
    for (w, h, safe) in PHONES {
        for k in [1.0, 1.4] {
            for (screen, hosting) in [(Screen::Lobby, true), (Screen::Lobby, false), (Screen::Chars, true)] {
                let mut m = Menu { screen, grid: touch_grid(Vec2::new(w, h), safe, k), ..default() };
                super::super::sample(&mut m);
                m.screen = screen;
                m.net.hosting = hosting;
                // the size the lobby lands on (`fit_grid`): a step smaller at a time till it lays out whole
                let k = super::scale::scale(&m, (w - safe[0] - safe[2]) / (h - safe[1] - safe[3]), k);
                m.grid = touch_grid(Vec2::new(w, h), safe, k);
                let at = format!("{w}x{h} {safe:?} {k} {screen:?} hosting {hosting}");
                let g = m.lobby_geo();
                let mut pills = vec![g.code, g.copy, g.public, g.mode];
                if m.settings_pill_shows() {
                    pills.push(m.lobby_settings());
                }
                let pills: Vec<_> = pills.into_iter().filter(|p| p[2] > 0.0).collect();
                // the Back pill's height (mockup px 40, `frame::back_rect`)
                let back = 40.0 * PY;
                let [l, t, r, _] = m.grid.view;
                for (i, &p) in pills.iter().enumerate() {
                    assert!(p[3] >= back * 0.9, "{at}: pill {p:?} {} tall, Back {back}", p[3]);
                    assert!(p[0] >= l - 0.01 && p[1] >= t - 0.01 && p[0] + p[2] <= r + 0.01, "{at}: pill {p:?} off the view {:?}", m.grid.view);
                    assert!(p[0] >= m.lobby_tab_end() - 0.01, "{at}: pill {p:?} into the title tab (to {})", m.lobby_tab_end());
                    for &o in &pills[i + 1..] {
                        assert!(apart(p, o), "{at}: {p:?} over {o:?}");
                    }
                    // under the top bar's pills the players' cards start
                    let cards = g.plates.iter().map(|c| c[1]).fold(f32::MAX, f32::min);
                    assert!(p[1] + p[3] <= cards + 0.01, "{at}: pill {p:?} into the cards at {cards}");
                }
                // the code pill's place has room for the code alone (`online::corner_fit` draws nothing under two heights)
                assert!(g.code[2] >= 2.0 * g.code[3], "{at}: code place {:?} too narrow to draw the code", g.code);
            }
        }
    }
}

/// A 4:3 tablet's lobby keeps the mockup's 30 px pills (its top bar has no room for taller ones).
#[test]
fn a_tablet_keeps_the_mockup_pills() {
    let mut m = Menu { screen: Screen::Lobby, grid: touch_grid(Vec2::new(1024.0, 768.0), [0.0, 24.0, 0.0, 20.0], 1.0), ..default() };
    super::super::sample(&mut m);
    let g = m.lobby_geo();
    assert!((g.copy[3] - 30.0 * PY).abs() < 0.01, "{:?}", g.copy);
}
