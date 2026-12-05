use super::super::super::pointer::tests::hits;
use super::super::super::{Dev, Effect, Menu, Press, Screen};
use super::*;
use crate::net::{Cmd, TEAM_CHALLENGE, TEAM_GAUNTLET, daily::TEAM_DAILY};

const OK_PRESS: Press = Press { ok: true, ..super::super::super::pointer::OK };

/// The list menu's Online chosen (`go_online`, what its row's ✕ does), the page on row `row`.
fn on_row(row: Host) -> Menu {
    let mut m = Menu { screen: Screen::Main, ..Default::default() };
    let mut out = Vec::new();
    m.go_online(Dev::Keys, &mut out);
    assert!(out.contains(&Effect::Online(Fx::Load)), "{out:?}");
    m.sel = HOSTS.iter().position(|&h| h == row).unwrap();
    m
}

fn ok(m: &mut Menu) -> Vec<Effect> {
    let mut out = Vec::new();
    m.online_step(OK_PRESS, &mut out);
    out
}

fn net(out: &[Effect]) -> Vec<Cmd> {
    out.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

/// F57: the list menu's Online opens a page with every online way in as a row, drawn and tappable, ↑↓ moving on it.
#[test]
fn list_online_opens_the_host_page() {
    let mut m = on_row(Host::Quick);
    assert!(m.on_hosts());
    assert_eq!((m.screen, m.sel), (Screen::Online, 0));
    let rows = hits(&m).0.iter().filter(|h| matches!(h.act, Act::Row(_, k) if k == OK)).count();
    assert_eq!(rows, HOSTS.len(), "every row drawn with its hit");
    let mut out = Vec::new();
    m.online_step(Press { up: true, ..Default::default() }, &mut out);
    assert_eq!(m.sel, HOSTS.len() - 1, "↑ from the top wraps");
}

/// F57: each row opens its lobby: Quick play a quick singles match, Host a singles / doubles / Tournament lobby,
/// Team up a lobby teaming up in its mode, Find a lobby the list, Join by code the keyboard.
#[test]
fn list_online_rows_open_their_lobbies() {
    let mut m = on_row(Host::Quick);
    // B906: Quick play asks Singles or Doubles first
    assert!(net(&ok(&mut m)).is_empty());
    assert_eq!(m.screen, Screen::Mode);
    let c = net(&m.step(Dev::Keys, OK_PRESS));
    assert!(matches!(&c[..], [Cmd::Quick(r)] if !r.doubles), "{c:?}");
    for (row, doubles) in [(Host::Singles, false), (Host::Doubles, true)] {
        let mut m = on_row(row);
        let c = net(&ok(&mut m));
        assert!(matches!(&c[..], [Cmd::Host(r)] if r.doubles == doubles), "{row:?}: {c:?}");
    }
    let mut m = on_row(Host::Tournament);
    let c = net(&ok(&mut m));
    assert!(matches!(c[0], Cmd::Host(_)) && c.contains(&Cmd::Tour(true)), "{c:?}");
    // F76/B938: the Mode menu first, on Tournament: Singles, over the cup's Who's playing?
    assert_eq!((m.screen, m.net.team.format_page.and_then(super::super::mode_menu::choice)), (Screen::Tournament, Some(super::super::mode_menu::Choice::Tour(false))));
    for (row, kind) in [(Host::Challenge, TEAM_CHALLENGE), (Host::Gauntlet, TEAM_GAUNTLET), (Host::Daily, TEAM_DAILY)] {
        let mut m = on_row(row);
        let c = net(&ok(&mut m));
        assert!(c.contains(&Cmd::TeamUp(kind)), "{row:?}: {c:?}");
    }
    let mut m = on_row(Host::Find);
    let c = net(&ok(&mut m));
    assert_eq!((m.screen, &c[..]), (Screen::Lobbies, &[Cmd::Find][..]));
    let mut m = on_row(Host::Code);
    ok(&mut m);
    assert_eq!(m.screen, Screen::Code);
}

/// F57: leaving what a row opened (the lobby's select, the lobby list, the code's keyboard) comes back to the page on
/// that row; ○ on the page goes home on Online, the network let go.
#[test]
fn list_online_comes_back_to_its_row() {
    let mut m = on_row(Host::Gauntlet);
    ok(&mut m);
    assert_ne!(m.screen, Screen::Online);
    let mut out = Vec::new();
    m.chars_back(&mut out);
    assert!(m.on_hosts(), "{:?}", m.screen);
    assert_eq!(HOSTS[m.sel], Host::Gauntlet);
    for row in [Host::Find, Host::Code] {
        let mut m = on_row(row);
        ok(&mut m);
        let mut out = Vec::new();
        m.online_step(Press { back: true, ..Default::default() }, &mut out);
        assert!(m.on_hosts(), "{row:?}: {:?}", m.screen);
        assert_eq!(HOSTS[m.sel], row);
    }
    let mut out = Vec::new();
    m.online_step(Press { back: true, ..Default::default() }, &mut out);
    assert_eq!((m.screen, m.net.hosts), (Screen::Main, None));
    assert_eq!(m.sel, m.main_at(Row::Online));
    assert!(out.contains(&Effect::Online(Fx::Off)), "{out:?}");
}
