//! F85: the Daily challenge's name: a default "Player" asks for a name before a finished run goes on the board, and
//! a changed name is the one posted.

use super::super::online::Fx;
use super::super::{Dev, osk};
use super::*;

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// The Daily page open with the online name `name`, today's Singles run finished (two tiers cleared).
fn finished(name: &str) -> Menu {
    let cfg = crate::net::Online { name: name.into(), ..Default::default() };
    let net = super::super::online::View { cfg: Some(cfg), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.daily_open(&mut Vec::new());
    m.net.daily.saved.run = Some(Run { cleared: 2, over: true, games: [12, 9], ..Run::default() });
    m
}

/// A default name: the run waits off the board and the name keys come up (blank); typed on them and saved, the name
/// is kept (online.txt) and the run's entry carries it, under the player's own id.
#[test]
fn daily_default_name_prompts_and_the_new_name_is_posted() {
    let mut m = finished("Player");
    m.sel = BOARD_ROW;
    m.daily_refresh();
    let n = m.net.daily.naming.clone().expect("the name keys up");
    assert!(n.ask && n.text.is_empty() && n.back == BOARD_ROW);
    assert!(m.daily_naming() && m.daily_post().is_none(), "nothing posted under the default name");
    assert!(!m.daily_legend().iter().any(|a| a.1 == "Save"), "a blank name can't be saved");
    // S, A on the keys (they type capitals), then Save
    for key in ["s", "a"] {
        m.sel = osk::KEYS.iter().flat_map(|r| r.chars()).position(|c| c.to_string() == key).unwrap();
        m.step(Dev::Keys, press(|k| k.ok = true));
    }
    m.daily_name_type(Some('m'));
    assert_eq!(m.net.daily.naming.as_ref().unwrap().text, "SAm");
    assert!(m.daily_legend().contains(&(super::super::legend::Act::Ok, "Save")) || m.sel != osk::DONE);
    m.sel = osk::DONE;
    let out = m.step(Dev::Keys, press(|k| k.ok = true));
    assert!(out.contains(&Effect::Online(Fx::SaveCfg)), "{out:?}");
    assert_eq!((m.net.daily.naming.is_none(), m.sel, m.daily_name().as_str()), (true, BOARD_ROW, "SAm"));
    let e = m.daily_post().expect("the run goes on the board");
    assert_eq!((e.name.as_str(), e.id.as_str()), ("SAm", m.net.daily.saved.id.as_str()));
}

/// ○ on the asking keys leaves the name and keeps the run off the board without asking again on its own; Refresh asks
/// again. A set name never asks.
#[test]
fn daily_closed_prompt_waits_for_refresh() {
    let mut m = finished("Player");
    m.daily_refresh();
    m.step(Dev::Keys, press(|k| k.back = true));
    assert!(m.net.daily.naming.is_none() && m.net.daily.name_later && m.daily_name() == "Player");
    m.daily_refresh();
    assert!(m.net.daily.naming.is_none(), "not again on its own");
    m.sel = BOARD_ROW;
    m.step(Dev::Keys, press(|k| k.ok = true));
    assert!(m.net.daily.naming.as_ref().is_some_and(|n| n.ask), "Refresh asks again");
    let mut m = finished("Robin");
    m.daily_refresh();
    assert!(m.net.daily.naming.is_none());
    assert_eq!(m.daily_post().map(|e| e.name), Some("Robin".into()));
}

/// Start (N) on the page opens the keys on the name as it is; saved, a Doubles daily's team goes by it too and the
/// default name can't be saved.
#[test]
fn daily_name_changes_from_the_page() {
    let mut m = finished("Robin");
    m.net.daily.saved.doubles = Some(Run { team: Some(team_name("Robin", "Computer")), partner: Some(1), ..Run::default() });
    m.sel = PLAY_ROW;
    assert!(m.daily_legend().contains(&(super::super::legend::Act::Name, "Change name")));
    m.step(Dev::Keys, press(|k| k.name = true));
    let n = m.net.daily.naming.clone().expect("the name keys up");
    assert_eq!((n.text.as_str(), n.ask, n.back), ("Robin", false, PLAY_ROW));
    m.net.daily.naming.as_mut().unwrap().text = "player".into();
    m.sel = osk::DONE;
    let out = m.step(Dev::Keys, press(|k| k.ok = true));
    assert!(!out.contains(&Effect::Online(Fx::SaveCfg)) && m.net.daily.naming.is_some(), "the default name isn't kept");
    m.net.daily.naming.as_mut().unwrap().text = "Kim Lee".into();
    m.step(Dev::Keys, press(|k| k.ok = true));
    assert_eq!((m.daily_name().as_str(), m.sel), ("Kim Lee", PLAY_ROW));
    assert_eq!(m.net.daily.saved.doubles.as_ref().unwrap().team.as_deref(), Some(team_name("Kim Lee", "Computer").as_str()));
    assert_eq!(m.daily_post().map(|e| e.name), Some("Kim Lee".into()));
}
