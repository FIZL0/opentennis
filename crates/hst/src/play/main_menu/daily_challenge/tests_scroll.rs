//! B1080: the Daily page at a big Menu Size scrolls so nothing is cut off: every row the cursor goes to (each tier,
//! Play, Leaderboard) shows whole above the legend, and nothing takes a tap below it.

use super::super::controls::Bindings;
use super::super::{Dev, Grid, home, pointer};
use super::*;

/// The Daily page open on today's runs, player 1 on the keyboard, on a window `aspect` wide at Menu Size `k`.
fn page(aspect: f32, k: f32) -> Menu {
    let net = super::super::online::View { cfg: Some(crate::net::Online { name: "Robin".into(), ..Default::default() }), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    let _ = m.net.daily.today(&super::page::daily_day());
    m.net.daily.open = true;
    m.grid = Grid::fit_at(aspect, k);
    m
}

#[test]
fn b1080_every_row_shows_whole_at_a_big_menu_size() {
    let text = pointer::tests::text_with_mods(0);
    for aspect in [19.5 / 9.0, 16.0 / 9.0, 4.0 / 3.0, 9.0 / 19.5] {
        for k in [1.0, 1.2, 1.5] {
            let mut m = page(aspect, k);
            // the page's room: under the title to the legend (a tall view's stacked page has the whole window's height)
            let (top, foot) = home::span(&m.grid);
            let [_, t, _, b] = m.grid.view;
            let (top, foot) = (top.min(t + home::TOP), foot.max(b - (432.0 - home::FOOT)));
            for sel in 0..=BOARD_ROW {
                m.sel = sel;
                let d = super::super::drawn(&m, &text, &Bindings::default(), &[], 0, 0.0);
                let rows: Vec<(usize, [f32; 4])> = d.hits.iter().filter_map(|h| match h.act {
                    pointer::Act::Row(i, _) => Some((i, h.rect)),
                    _ => None,
                }).collect();
                let at = rows.iter().find(|(i, _)| *i == sel).map(|r| r.1);
                let Some([_, y, _, h]) = at else { panic!("{aspect} {k}: row {sel} has no tap on it") };
                assert!(y >= top - 0.5 && y + h <= foot + 0.5, "{aspect} {k}: row {sel} at {y}..{} is cut off ({top}..{foot})", y + h);
                for (i, [_, y, _, h]) in rows {
                    assert!(y + h <= foot + 0.5, "{aspect} {k} on {sel}: row {i}'s tap runs under the legend ({} > {foot})", y + h);
                }
            }
        }
    }
}

/// B1100: the stacked Daily page (a narrow window at a big Menu Size) on a window too short for the panel's 120-unit
/// floor under Leaderboard and the run line: with Leaderboard chosen, the panel under it (the board, the name line at
/// its foot) shows whole over the legend, and Leaderboard's row with it.
#[test]
fn b1100_the_stacked_panel_shows_whole_on_a_short_window() {
    let text = pointer::tests::text_with_mods(0);
    let mut short = 0;
    for aspect in [4.0 / 3.0, 5.0 / 4.0, 3.0 / 2.0, 16.0 / 9.0] {
        for k in [1.5, 1.75, 2.0, 2.5] {
            let mut m = page(aspect, k);
            m.sel = BOARD_ROW;
            let (top, foot) = home::span(&m.grid);
            let d = super::super::drawn(&m, &text, &Bindings::default(), &[], 0, 0.0);
            let row = d.hits.iter().find_map(|h| matches!(h.act, pointer::Act::Row(BOARD_ROW, _)).then_some(h.rect));
            let name = d.hits.iter().find_map(|h| matches!(&h.act, pointer::Act::Press(p) if p.name).then_some(h.rect));
            let Some([_, y, _, h]) = row else { panic!("{aspect} {k}: Leaderboard has no tap") };
            assert!(y >= top - 0.5 && y + h <= foot + 0.5, "{aspect} {k}: Leaderboard at {y}..{} cut off ({top}..{foot})", y + h);
            let Some([_, ny, _, nh]) = name else { panic!("{aspect} {k}: the panel's name line is scrolled out of view") };
            assert!((nh - super::name::NAME_H).abs() < 0.01 && ny + nh <= foot + 0.5, "{aspect} {k}: the panel's name line at {ny}..{} is cut off ({top}..{foot})", ny + nh);
            short += (foot - top < 204.0) as usize;
        }
    }
    assert!(short > 0, "no window in the sweep is short enough for the floor");
}
