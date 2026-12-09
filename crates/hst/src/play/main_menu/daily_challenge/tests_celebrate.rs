//! F84: winning every tier of the day's run opens the celebration (not the main menu); from it Leaderboard (the page
//! on its board) or Return to the Menu (home). A loss, or a tier with more after it, never opens it.

use super::super::Dev;
use super::celebrate::{LEADERBOARD, MENU};
use super::*;
use crate::play::match_stats::next::Next;

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// The Daily page open on today's runs, player 1 on the keyboard (the Doubles daily: `duo`), your picks made.
fn page(duo: bool) -> Menu {
    let net = super::super::online::View { cfg: Some(crate::net::Online { name: "Robin".into(), ..Default::default() }), ..Default::default() }; // F85: a set name (a default one asks first)
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.daily_open(&mut Vec::new());
    let d = &mut m.net.daily;
    d.duo = duo;
    (d.you, d.mate) = (Some((Who::Disc(2), 0)), Some((Who::Disc(5), 0)));
    m.sel = d.first_row();
    m
}

/// The next tier launched (✕ on the page or Next Match's roster until it's playing), played and back with `won`,
/// the end-of-match menu's `pick` done.
fn play(m: &mut Menu, won: bool, pick: Next) {
    for _ in 0..4 {
        if m.net.daily.playing {
            break;
        }
        m.step(Dev::Keys, press(|k| k.ok = true));
    }
    assert!(m.net.daily.playing);
    m.screen = Screen::Main;
    m.daily_record(Some((won, if won { [4, 1] } else { [1, 4] }, Some(80))));
    m.daily_after_menu(Some(pick), &mut Vec::new());
}

/// Every tier won: back from the last one the celebration is up over the page (Return to the Menu or nothing picked
/// on its end-of-match menu alike), Leaderboard chosen, no computer players shown; ✕ on Leaderboard is the page on
/// its board, Return to the Menu (or ○) home.
#[test]
fn last_tier_won_opens_the_celebration() {
    for duo in [false, true] {
        for leave in [Some(LEADERBOARD), Some(MENU), None] {
            let mut m = page(duo);
            for _ in 0..TIERS - 1 {
                play(&mut m, true, Next::NextMatch);
                assert!(!m.net.daily.celebrate, "a tier with more after it");
            }
            play(&mut m, true, Next::Menu);
            assert_eq!((m.screen, m.net.daily.open, m.net.daily.celebrate, m.sel), (Screen::Online, true, true, LEADERBOARD), "{duo}: not the main menu");
            assert!(m.daily_page_up() && m.daily_big_picks().is_empty());
            assert!(m.daily_legend().contains(&(super::super::legend::Act::Ok, "Choose")));
            let run = m.net.daily.shown().unwrap();
            assert_eq!((run.cleared as usize, run.games, run.over), (TIERS, [4 * TIERS as u16, TIERS as u16], true));
            // ↑↓ between its two rows
            m.step(Dev::Keys, press(|k| k.down = true));
            assert_eq!(m.sel, MENU);
            m.step(Dev::Keys, press(|k| k.up = true));
            match leave {
                Some(LEADERBOARD) => {
                    m.step(Dev::Keys, press(|k| k.ok = true));
                    assert_eq!((m.screen, m.net.daily.open, m.net.daily.celebrate, m.sel), (Screen::Online, true, false, BOARD_ROW), "{duo}: the board");
                    assert_eq!(m.daily_panel_tier(), None);
                }
                Some(_) => {
                    m.step(Dev::Keys, press(|k| k.down = true));
                    m.step(Dev::Keys, press(|k| k.ok = true));
                    assert_eq!((m.screen, m.net.daily.open, m.net.daily.celebrate), (Screen::Main, false, false), "{duo}: home");
                }
                None => {
                    m.step(Dev::Keys, press(|k| k.back = true));
                    assert_eq!((m.screen, m.net.daily.open, m.net.daily.celebrate), (Screen::Main, false, false), "{duo}: ○ home");
                }
            }
        }
    }
}

/// A loss ends the run on the page, no celebration; the page opened again starts without it.
#[test]
fn a_loss_never_celebrates() {
    let mut m = page(false);
    play(&mut m, true, Next::NextMatch);
    play(&mut m, false, Next::Menu);
    assert!(!m.net.daily.celebrate);
    assert_eq!((m.screen, m.net.daily.open), (Screen::Main, false));
    m.net.daily.celebrate = true;
    m.daily_open(&mut Vec::new());
    assert!(!m.net.daily.celebrate);
}
