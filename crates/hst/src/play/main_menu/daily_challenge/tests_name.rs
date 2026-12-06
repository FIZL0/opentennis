//! F85: the Daily challenge asks for a name before a run goes on the leaderboard, and posts the changed one.

use super::super::Dev;
use super::super::names::NameFrom;
use super::*;

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// The Daily page open, today's Singles run over (two tiers cleared), the online name `name`.
fn finished(name: &str) -> Menu {
    let cfg = crate::net::Online { name: name.into(), ..Default::default() };
    let net = super::super::online::View { cfg: Some(cfg), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.daily_open(&mut Vec::new());
    m.net.daily.saved.run = Some(Run { cleared: 2, games: [7, 5], over: true, ..Run::default() });
    m
}

/// Types `name` on the open name keys and saves it.
fn save_name(m: &mut Menu, name: &str) -> Vec<Effect> {
    m.net.entry = name.into();
    m.sel = super::super::osk::DONE;
    m.step(Dev::Keys, press(|k| k.ok = true))
}

/// The default name: the finished run stays off the board and the name's keys open by themselves (once a visit); the
/// name typed there is saved and is the name the run goes on the board under, back on the page.
#[test]
fn daily_default_name_prompts_and_the_new_name_is_posted() {
    let mut m = finished("Player");
    assert!(m.daily_name_wanted() && m.daily_post().is_none());
    m.daily_frame(&mut Vec::new());
    assert_eq!((m.screen, m.net.naming, m.names.edit_from.clone()), (Screen::Code, true, Some(NameFrom::Daily("Player".into()))));
    let out = save_name(&mut m, "SUNNY");
    assert!(out.contains(&Effect::Online(super::super::online::Fx::SaveCfg)), "{out:?}");
    assert_eq!((m.screen, m.net.daily.open, m.names.edit_from.clone()), (Screen::Online, true, None));
    assert_eq!(m.net.cfg.as_ref().unwrap().name, "SUNNY");
    assert!(!m.daily_name_wanted());
    let posted = m.net.daily.last_post.clone().expect("posted back on the page");
    assert_eq!((posted.name.as_str(), posted.id.as_str(), posted.tiers), ("SUNNY", m.net.daily.saved.id.as_str(), 2));
}

/// ○ out of the ask leaves the run off the board and the page doesn't ask again this visit; the next visit does.
#[test]
fn daily_name_ask_once_a_visit() {
    let mut m = finished("Player");
    m.daily_frame(&mut Vec::new());
    m.step(Dev::Keys, press(|k| k.back = true));
    assert_eq!((m.screen, m.net.cfg.as_ref().unwrap().name.as_str()), (Screen::Online, "Player"));
    m.daily_frame(&mut Vec::new());
    assert_eq!(m.screen, Screen::Online);
    assert!(m.daily_post().is_none());
    let run = m.net.daily.saved.run.clone();
    m.daily_open(&mut Vec::new());
    m.net.daily.saved.run = run;
    m.daily_frame(&mut Vec::new());
    assert_eq!(m.screen, Screen::Code);
}

/// A name already set: no ask, the run goes up under it. Start (Change name) on the page types a new one any time:
/// the run goes up again under it, with the same id (the board replaces the entry), and a Doubles run's team name
/// follows it.
#[test]
fn daily_change_name_from_the_page() {
    let mut m = finished("ROBIN");
    m.daily_frame(&mut Vec::new());
    assert_eq!(m.screen, Screen::Online);
    m.daily_refresh();
    assert_eq!(m.net.daily.last_post.take().map(|e| e.name), Some("ROBIN".into()));
    m.net.daily.saved.run.as_mut().unwrap().posted = true;
    assert!(m.daily_post().is_none(), "on the board already");
    assert!(m.daily_legend().iter().any(|&(a, w)| a == super::super::legend::Act::Name && w == "Change name"));
    m.step(Dev::Keys, press(|k| k.name = true));
    assert_eq!((m.screen, m.net.entry.as_str()), (Screen::Code, "ROBIN"));
    save_name(&mut m, "KIM");
    assert_eq!(m.screen, Screen::Online);
    // the shown run went up again under the new name when the page came back (`daily_refresh`)
    let e = m.net.daily.last_post.take().expect("posted again");
    assert_eq!((e.name.as_str(), e.id.as_str()), ("KIM", m.net.daily.saved.id.as_str()));
    assert!(m.net.daily.renamed.is_empty() && !m.net.daily.held);
    m.daily_refresh();
    assert!(m.net.daily.last_post.is_none(), "once");
    let duo = Run { over: true, team: Some(team_name("ROBIN", "Computer")), partner: Some(3), ..Run::default() };
    assert_eq!(m.net.daily.entry_of(&duo, Kind::Doubles, "KIM").name, "KIM & Compute", "the partner cut short as before");
}
