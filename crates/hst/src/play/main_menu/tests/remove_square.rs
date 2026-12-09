//! Menu tests: B880, □ is Remove on every screen: the online lobby's computer-player Remove and Kick on □ (the host's
//! Mode on L3 (F81), a guest's Swap team on △), Mods → My packs' Remove on □ (Move down on Select).
use super::*;
use crate::net::{CPU, Cmd, Pick, Seat};

/// The online host's lobby, 4P a computer player, the cursor on seat `p`'s card.
fn host_on(p: usize) -> Menu {
    let mut m = Menu { screen: Screen::Lobby, seats: [Some(Dev::Keys), None, None, None], ..default() };
    online::sample(&mut m);
    m.net.hosting = true;
    m.net.room.as_mut().unwrap().seats[3] = Some(Seat { peer: CPU.into(), pick: Pick::disc(9, 4) });
    m.sel_seat(p);
    assert_eq!(m.lobby_focus(), Some(p));
    m
}

fn net(fx: &[Effect]) -> Option<Cmd> {
    fx.iter().find_map(|e| match e {
        Effect::Online(online::Fx::Net(c)) => Some(c.clone()),
        _ => None,
    })
}

/// □ takes the computer player off, L3 there opens Mode instead (F81: △ no longer); the legend and the card's hint say □.
#[test]
fn lobby_square_removes_a_computer_triangle_is_mode() {
    let m = host_on(3);
    let acts = legend::acts(&m, Dev::Keys);
    assert!(acts.contains(&(legend::Act::Page, "Remove".into())) && acts.contains(&(legend::Act::Mode, "Mode".into())), "{acts:?}");
    assert!(!acts.iter().any(|(a, l)| *a == legend::Act::Card && l == "Remove"), "{acts:?}");
    assert_eq!(super::super::card_remove::hint(&m, 3, true).and_then(|h| h.1).map(|s| s.1), Some(roster::MODE_GLYPH));
    let mut c = m.clone();
    assert_eq!(net(&c.step(Dev::Keys, press(|p| &mut p.page))), Some(Cmd::Bot(3, None)));
    let mut c = m.clone();
    let cmd = net(&c.step(Dev::Keys, press(|p| &mut p.card)));
    assert!(cmd.is_none() && !c.net.team.ask, "△ is nothing for the host: {cmd:?}");
    let mut c = m.clone();
    let cmd = net(&c.step(Dev::Keys, press(|p| &mut p.mode)));
    // (B938: the Mode menu, nothing sent until a mode is picked)
    assert!(cmd.is_none() && c.net.team.ask, "L3 is Mode: {cmd:?}");
}

/// □ on a guest's card asks to kick them; △ there is the host's Mode, no kick asked.
#[test]
fn lobby_square_kicks_a_guest() {
    let m = host_on(1);
    let acts = legend::acts(&m, Dev::Keys);
    assert!(acts.contains(&(legend::Act::Page, "Kick".into())), "{acts:?}");
    let mut c = m.clone();
    c.step(Dev::Keys, press(|p| &mut p.page));
    assert!(c.net.kick.is_some());
    let mut c = m.clone();
    c.step(Dev::Keys, press(|p| &mut p.card));
    assert!(c.net.kick.is_none());
}
