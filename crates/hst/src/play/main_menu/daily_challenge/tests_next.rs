//! B894: the end-of-match menu after a Daily challenge tier: Next Match (a win, tiers left) and Return to the Menu,
//! Return to the Menu only after a loss or the last tier; Next Match plays the next tier (F92: on the run's locked pick).

use super::super::Dev;
use super::*;
use crate::play::match_stats::next::{Next, daily_pills};

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// The Daily page open on today's runs, player 1 on the keyboard: the Doubles daily (`duo`), the Modded one
/// (`modded`).
fn page(duo: bool, modded: bool) -> Menu {
    let net = super::super::online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.daily_open(&mut Vec::new());
    let d = &mut m.net.daily;
    (d.duo, d.modded) = (duo, modded);
    (d.you, d.mate) = (Some((Who::Disc(2), 0)), Some((Who::Disc(5), 0)));
    m.sel = d.first_row();
    m
}

/// ✕ on the roster until the tier launches (your pick, then the partner's on the Doubles daily).
fn ready(m: &mut Menu) {
    for _ in 0..4 {
        if m.net.daily.playing {
            break;
        }
        m.step(Dev::Keys, press(|k| k.ok = true));
    }
    assert!(m.net.daily.playing && m.screen == Screen::Playing);
}

/// Tier `t` launched from the page (or Next Match's roster) and played: the pills its end-of-match menu shows, and
/// the result in the run.
fn played(m: &mut Menu, t: usize, won: bool) -> &'static [Next] {
    assert_eq!(m.net.daily.next_tier(), Some(t));
    ready(m);
    let last = m.daily_end_menu().expect("an offline Daily tier");
    assert_eq!(last, t + 1 == TIERS);
    m.screen = Screen::Main;
    m.daily_record(Some((won, if won { [4, 1] } else { [1, 4] }, Some(80))));
    daily_pills(won, last)
}

/// Singles and Doubles, Stock and Modded: a win with tiers left offers Next Match and Return to the Menu, and Next
/// Match launches the next tier against its computer players, as Play on the page would (F92: on the run's locked
/// pick, no roster); a loss offers Return to
/// the Menu only (the run over, Next Match goes nowhere); the last tier won offers Return to the Menu only (F84: then
/// the celebration).
#[test]
fn daily_next_match_after_win_loss_and_last_tier() {
    for duo in [false, true] {
        for modded in [false, true] {
            let mut m = page(duo, modded);
            m.step(Dev::Keys, press(|k| k.ok = true));
            let mut out = Vec::new();
            for t in 0..TIERS - 1 {
                assert_eq!(played(&mut m, t, true), [Next::NextMatch, Next::Menu], "{duo} {modded} tier {t}");
                m.daily_after_menu(Some(Next::NextMatch), &mut out);
                let s = m.daily_next_setup().unwrap();
                assert_eq!((m.screen, m.contest, m.doubles, m.net.daily.next_tier()), (Screen::Playing, None, duo, Some(t + 1)));
                assert_eq!((m.who(0), (duo).then(|| m.who(1))), (Who::Disc(2), duo.then_some(Who::Disc(5))), "{duo} {modded} tier {t}: the run's pick");
                let first = if duo { 2 } else { 1 };
                if !modded {
                    for (q, c) in s.cpus.iter().enumerate() {
                        assert_eq!(m.players[first + q].char(), c.character as usize, "{duo} {modded} tier {t}");
                    }
                }
                assert!(m.daily_pick_title().contains(&format!("tier {}", t + 2)));
            }
            assert_eq!(played(&mut m, TIERS - 1, true), [Next::Menu], "{duo} {modded}: the last tier");
            assert!(m.net.daily.shown().unwrap().over);
            // F84: the celebration, not home (`tests_celebrate`)
            m.daily_after_menu(Some(Next::Menu), &mut out);
            assert_eq!((m.screen, m.net.daily.open, m.net.daily.celebrate), (Screen::Online, true, true), "the celebration");

            // a loss: the run over, Return to the Menu only
            let mut m = page(duo, modded);
            m.step(Dev::Keys, press(|k| k.ok = true));
            assert_eq!(played(&mut m, 0, false), [Next::Menu], "{duo} {modded}: a loss");
            m.daily_after_menu(Some(Next::NextMatch), &mut out);
            assert_eq!((m.screen, m.net.daily.open, m.net.daily.next_tier()), (Screen::Online, true, None), "no tier after a loss");
        }
    }
}

/// A Team up run's tier is online (the lobby's menu); a match that isn't a Daily tier has none of its own.
#[test]
fn daily_end_menu_only_offline() {
    let mut m = Menu::default();
    assert_eq!(m.daily_end_menu(), None);
    let _ = m.net.daily.today("20261201");
    m.net.daily.team = true;
    m.net.daily.setup = team_setup_of("20261201", 0);
    m.net.daily.playing = true;
    assert_eq!(m.daily_end_menu(), None);
}
