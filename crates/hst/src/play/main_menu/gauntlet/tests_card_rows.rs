//! B1081: the new run card's settings rows (Start rank, Sets, Games, Offbeat Rules, Mod opponents) drawn as big as
//! the other menus' rows on every shape, a phone on its side too: each row tall enough to read and tap, its ‹ and ›
//! tap targets of their own, all inside the card.

use super::super::pointer::Act;
use super::super::pointer::tests::hits;
use super::tests_mods::menu_with_mods;
use super::*;

/// The other menus' rows are 36 units tall (the team-up Setup page's); none shorter than this.
const ROW_H: f32 = 32.0;

/// The grids to check: 4:3, 19.5:9, 21:9 and an upright 9:19.5 window at Menu Size 1 (and 1.5), and a phone on its side (874×402, notch and home bar
/// insets) at its Auto Menu Size and the largest.
fn grids() -> Vec<(String, super::super::Grid)> {
    let mut v: Vec<_> = [(4.0 / 3.0, "4:3"), (19.5 / 9.0, "19.5:9"), (21.0 / 9.0, "21:9"), (9.0 / 19.5, "9:19.5")].into_iter().map(|(a, n)| (n.to_string(), super::super::Grid::fit_at(a, 1.0))).collect();
    v.push(("9:19.5 at 1.5".to_string(), super::super::Grid::fit_at(9.0 / 19.5, 1.5)));
    for k in [440.0 / 381.0, 1.3] {
        v.push((format!("phone {k:.2}"), super::super::safe_reach::touch_grid(bevy::math::Vec2::new(874.0, 402.0), [62.0, 0.0, 62.0, 21.0], k)));
    }
    v
}

fn setup(grid: super::super::Grid, doubles: bool) -> Menu {
    let mut m = menu_with_mods();
    m.grid = grid;
    m.gauntlet_open(&mut Vec::new());
    if doubles != m.gauntlet.doubles {
        m.gauntlet_format(doubles, &mut Vec::new());
    }
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
    m
}

#[test]
fn the_card_rows_are_menu_sized_on_every_shape() {
    for (name, grid) in grids() {
        for doubles in [false, true] {
            let m = setup(grid, doubles);
            let l = m.gauntlet_ladder();
            let card = page::page_geo(draw::page_area(&m, &l), true).card;
            let rows = m.gauntlet_setup_rows();
            let go = rows.iter().position(|r| r.0 == SetupRow::Go).unwrap();
            let (h, _) = hits(&m);
            for i in (0..rows.len()).filter(|&i| i != go) {
                let mine: Vec<[f32; 4]> = h.iter().filter(|x| matches!(x.act, Act::Row(r, _) if r == i)).map(|x| x.rect).collect();
                assert!(!mine.is_empty(), "{name} {doubles}: row {:?} drawn", rows[i].0);
                let r = mine[0];
                assert!(r[3] >= ROW_H, "{name} {doubles}: row {:?} only {} tall ({r:?})", rows[i].0, r[3]);
                assert!(r[0] >= card[0] - 0.5 && r[1] >= card[1] - 0.5 && r[0] + r[2] <= card[0] + card[2] + 0.5 && r[1] + r[3] <= card[1] + card[3] + 0.5, "{name} {doubles}: row {r:?} in the card {card:?}");
                // ‹ and › their own tap targets (Offbeat Rules has only ›: it opens its box)
                let left = h.iter().any(|x| matches!(x.act, Act::Row(r, p) if r == i && p.left) && x.rect[2] >= ROW_H && x.rect[3] >= ROW_H);
                let right = h.iter().any(|x| matches!(x.act, Act::Row(r, p) if r == i && p.right) && x.rect[2] >= ROW_H && x.rect[3] >= ROW_H);
                assert!(right && (left || rows[i].0 == SetupRow::Rules), "{name} {doubles}: row {:?} has tap-sized ‹ › ({left} {right})", rows[i].0);
            }
        }
    }
}


#[test]
fn a_tap_on_the_arrows_steps_the_value() {
    let (_, grid) = grids().pop().unwrap();
    let mut m = setup(grid, true);
    let rows = m.gauntlet_setup_rows();
    let sets = rows.iter().position(|r| r.0 == SetupRow::Sets).unwrap();
    let arrow = |m: &Menu, right: bool| hits(m).0.into_iter().find(|x| matches!(x.act, Act::Row(r, p) if r == sets && p.right == right && p.left != right)).unwrap().act;
    let before = m.gauntlet.rules.sets;
    m.point(Dev::Keys, arrow(&m, true), true);
    assert_eq!(m.sel, sets);
    assert_ne!(m.gauntlet.rules.sets, before, "› steps Sets on");
    m.point(Dev::Keys, arrow(&m, false), true);
    assert_eq!(m.gauntlet.rules.sets, before, "‹ steps it back");
}
