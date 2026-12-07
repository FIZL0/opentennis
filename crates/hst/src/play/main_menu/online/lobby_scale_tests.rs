use super::super::super::super::{Grid, Menu, Screen, fit_scale};
use super::*;
use bevy::prelude::default;

/// The room's settings a host can change on the lobby (and the select beside it): singles / doubles, hosting or a
/// guest's view, an unfinished match on offer (the Match picker's row), the page (lobby or select).
fn rooms(a: f32, k: f32) -> Vec<(String, Menu)> {
    let mut out = Vec::new();
    for screen in [Screen::Lobby, Screen::Chars] {
        for doubles in [true, false] {
            for (hosting, resume) in [(true, false), (false, false), (true, true)] {
                let mut m = Menu { screen, ..default() };
                super::super::super::sample(&mut m);
                m.net.hosting = hosting;
                let r = m.net.room.as_mut().unwrap();
                r.doubles = doubles;
                if !doubles {
                    r.seats.truncate(2);
                }
                if resume {
                    r.resume = Some(crate::net::Resume { chip: "3-5".into(), score: "3-5".into(), on: true, saved: Box::new(r.clone()) });
                }
                m.doubles = doubles;
                // the size this page takes on the window (`fit_grid`: `fit_scale`, then the lobby's)
                let t = scale(&m, a, fit_scale(screen, a, k));
                m.grid = Grid::fit_at(a, t);
                out.push((format!("{a} {k} {screen:?} doubles {doubles} hosting {hosting} resume {resume}"), m));
            }
        }
    }
    out
}

/// B975 (the user's report: a big Menu Size on a 16:9 window): the lobby and the select take one Menu Size whatever
/// the room holds or which page is up, and at it the seats' cards keep a row of tiles over the foot (before, the
/// lobby kept 150 % and its four-row foot squeezed the cards to a sliver, the select came down to 135 %). At the size
/// that fills the screen it lays out whole at any aspect, so its rows never have to scroll.
#[test]
fn one_size_whatever_the_room_holds() {
    for a in [21.0 / 9.0, 16.0 / 9.0, 16.0 / 10.0, 4.0 / 3.0, 1.0, 3.0 / 4.0, 9.0 / 16.0, 0.4] {
        for k in [1.0, 1.2, 1.5, 2.0] {
            let rooms = rooms(a, k);
            let size = |m: &Menu| m.grid;
            let first = size(&rooms[0].1);
            for (what, m) in &rooms {
                assert_eq!(size(m), first, "{what}: another size than {}", rooms[0].0);
                let c = m.columns();
                let cards: Vec<[f32; 4]> = (0..c.n).map(|p| c.parts(p).card).collect();
                // whole at any size it lands on, the floor too: so the rows never need to scroll
                assert!(c.whole, "{what}: the cards lose their tiles ({cards:?})");
                assert!(cards.iter().all(|c| c[3] > 0.0), "{what}: a card with no height ({cards:?})");
            }
        }
    }
}

/// Off the lobby's pages, and at or under the size that fills the screen, the Menu Size stays as chosen.
#[test]
fn elsewhere_the_size_stays() {
    let local = Menu { screen: Screen::Chars, ..default() };
    assert_eq!(scale(&local, 16.0 / 9.0, 2.0), 2.0);
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::super::sample(&mut m);
    assert_eq!(scale(&m, 16.0 / 9.0, 1.0), 1.0);
    assert!(scale(&m, 16.0 / 9.0, 2.0) < 2.0);
}
