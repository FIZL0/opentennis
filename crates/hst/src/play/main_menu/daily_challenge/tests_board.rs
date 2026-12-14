//! F86: the Daily page's Leaderboard: medals for the top three, a face a row, the player's own row highlighted and
//! kept under the rows when their place is off them, at any aspect.

use super::super::controls::Bindings;
use super::super::{Dev, Tex};
use super::draw::{MEDALS, MINE};
use super::*;

/// The Daily page on its Leaderboard row with a Singles board of `n` players, this player last.
fn board_page(n: usize, view: [f32; 4]) -> Menu {
    let net = super::super::online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.grid.view = view;
    let d = &mut m.net.daily;
    let _ = d.today(&super::page::daily_day());
    d.open = true;
    d.saved.id = "me".into();
    let list = (0..n)
        .map(|i| Entry { name: format!("P{i}"), id: if i + 1 == n { "me".into() } else { format!("p{i}") }, character: (i % CHARS) as u8, partner: None, names: None, mod_id: None, partner_mod: None, tiers: (5 - i.min(29) / 6) as u8, games: [60 - i as u16, i as u16], rating: Some(90) })
        .collect();
    let kind = d.kind();
    *d.board_of(kind).lock().unwrap() = Board { day: d.saved.day.clone(), list: Some(board::ranked(list)), ..Board::default() };
    m.sel = BOARD_ROW;
    m
}

#[test]
fn daily_board_medals_faces_and_own_place() {
    let text = super::super::pointer::tests::text_with_mods(0);
    for view in [[0.0, 0.0, 640.0, 448.0], [-200.0, 0.0, 840.0, 448.0], [0.0, -160.0, 300.0, 608.0]] {
        for n in [4, 40] {
            let m = board_page(n, view);
            let out = super::super::drawn(&m, &text, &Bindings::default(), &[], 0, 0.0).out;
            let faces: Vec<[f32; 4]> = out.iter().filter(|q| matches!(q.tex, Tex::Icon(_))).map(|q| q.dst).collect();
            let mine: Vec<[f32; 4]> = out.iter().filter(|q| q.tex == Tex::Solid && q.rgb == MINE).map(|q| q.dst).collect();
            assert!(faces.len() >= 4 && faces.len() <= n, "{view:?} {n}: a face a row shown: {}", faces.len());
            for medal in MEDALS {
                assert!(out.iter().any(|q| q.rgb == medal), "{view:?} {n}: the top three's medals");
            }
            assert_eq!(mine.len(), 1, "{view:?} {n}: the player's own row, once");
            // the own row is the last row drawn (last place), on view
            let lowest = faces.iter().map(|f| f[1]).fold(f32::MIN, f32::max);
            assert!(mine[0][1] <= lowest && lowest < mine[0][1] + mine[0][3], "{view:?} {n}: the own row is the bottom one");
            for f in &faces {
                assert!(f[0] >= view[0] && f[0] + f[2] <= view[2] && f[1] >= view[1] && f[1] + f[3] <= view[3], "{view:?} {n}: {f:?} on view");
            }
        }
    }
}
