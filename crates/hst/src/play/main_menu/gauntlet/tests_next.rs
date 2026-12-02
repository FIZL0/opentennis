//! B834: the result screen's two choices after a run's match: Next Match goes on with the run, Return to the Menu
//! goes home with the run left as it is.

use super::tests::ranks;
use super::*;
use crate::play::match_stats::next::{Next, pills_for};

fn launched() -> Menu {
    set_ranks(&ranks());
    let l = ladder(&ranks());
    let mut m = Menu::default();
    m.gauntlet.run = Some(Run::new(&l, 3, Some(Char::Disc(0)), 4, 7));
    let mut out = Vec::new();
    m.gauntlet_open(&mut out);
    m.gauntlet_launch(&mut out);
    assert!(m.gauntlet.playing);
    m.screen = Screen::Main;
    m.gauntlet.playing = false;
    m
}

/// A run's match ends on Next Match and Return to the Menu only; Next Match after a win is the Ladder a rung up,
/// after a loss the Run over page; Return to the Menu is the main menu on the Gauntlet tile, a win kept in the run
/// (saved), a loss leaving the run over.
#[test]
fn gauntlet_result_menu_goes_on_or_home() {
    assert_eq!(pills_for(false, true), [Next::NextMatch, Next::Menu]);
    for (pick, winner) in [(Next::NextMatch, 0), (Next::NextMatch, 1), (Next::Menu, 0), (Next::Menu, 1)] {
        let mut m = launched();
        let mut out = Vec::new();
        m.gauntlet_back(Some(pick), Some((winner, if winner == 0 { [4, 1] } else { [1, 4] })), &mut out);
        assert!(out.contains(&Effect::GauntletSave), "{pick:?} {winner}");
        match pick {
            Next::Menu => assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(home::Row::Gauntlet)), "{winner}"),
            _ => assert_eq!(m.screen, Screen::Gauntlet),
        }
        let page = if winner == 0 { Page::Ladder } else { Page::Over };
        assert_eq!(m.gauntlet.page, page, "{pick:?}");
        assert_eq!(m.gauntlet.run.as_ref().map(|r| r.wins()), (winner == 0).then_some(1), "{pick:?}");
        // home: opening Gauntlet again finds the run where it was
        if pick == Next::Menu && winner == 0 {
            m.gauntlet_open(&mut out);
            assert_eq!((m.screen, m.gauntlet.page, m.gauntlet.run.as_ref().map(|r| r.wins())), (Screen::Gauntlet, Page::Ladder, Some(1)));
        }
    }
}
