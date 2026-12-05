//! B908: the lobby (hosted or joined) stays open while the player goes round the menus: Back on it asks first, Keep
//! open goes home with the lobby and its connection alive, and Online's Match opens that same lobby again, no search.
//! It ends only on the prompt's Leave or when online is quit.

use super::super::home::Row;
use super::super::{Dev, Effect, Menu, Press, Screen};
use super::*;

fn net(out: &[Effect]) -> Vec<Cmd> {
    out.iter().filter_map(|e| if let Effect::Online(Fx::Net(c)) = e { Some(c.clone()) } else { None }).collect()
}

const NONE: Press = Press { up: false, down: false, left: false, right: false, ok: false, back: false, card: false, prev: false, next: false, page: false, name: false, hand: false, kind_prev: false, kind_next: false, settings: false };
const OK: Press = Press { ok: true, ..NONE };
const BACK: Press = Press { back: true, ..NONE };
const UP: Press = Press { up: true, ..NONE };

/// Online's Match (Singles) from the Clubhouse, its lobby opened (hosted, code AB23), on the select.
fn in_lobby() -> Menu {
    let dev = Dev::Keys;
    let mut m = Menu { seats: [Some(dev), None, None, None], p1: Some(dev), net: View { cfg: Some(Online::default()), ..Default::default() }, ..Default::default() };
    m.club.came = Some(Row::Local);
    m.club_online(Row::Local, &mut Vec::new());
    m.step(dev, OK);
    for e in [Event::Hosting, Event::Code("TICKET".into()), Event::Short("AB23".into()), Event::Room(m.room())] {
        m.heard(e);
    }
    assert_eq!((m.screen, m.net.short.as_str(), m.net.room.is_some()), (Screen::Chars, "AB23", true));
    m
}

/// Match again from the Clubhouse, as its tile does (`online_prep`, then the tile).
fn match_again(m: &mut Menu) -> Vec<Effect> {
    let mut fx = Vec::new();
    m.online_prep(Dev::Keys, &mut fx);
    m.club.came = Some(Row::Local);
    m.club_online(Row::Local, &mut fx);
    fx
}

/// Back, Keep open: home with the lobby open; Match again: the same lobby, no search; it ends on Leave.
#[test]
fn back_home_and_match_again_is_the_same_lobby() {
    let mut m = in_lobby();
    let fx = m.step(Dev::Keys, BACK);
    assert!(m.net.leave.is_some() && !net(&fx).contains(&Cmd::Leave), "Back asks first: {fx:?}");
    let fx = m.step(Dev::Keys, OK);
    assert_eq!(m.screen, Screen::Main, "Keep open goes home: {fx:?}");
    // B919: the host only marks itself stepped away
    assert!(net(&fx) == [Cmd::SteppedAway(true)] && !fx.contains(&Effect::Online(Fx::Off)), "the lobby and its network stay: {fx:?}");
    // meanwhile someone joins: the room still follows
    let mut r = m.net.room.clone().unwrap();
    r.names.insert("g1".into(), "Guest".into());
    m.heard(Event::Room(r));
    let fx = match_again(&mut m);
    assert_eq!(m.screen, Screen::Chars, "{fx:?}");
    assert_eq!(net(&fx), [Cmd::SteppedAway(false)], "no search, no new lobby: {fx:?}");
    assert_eq!((m.net.short.as_str(), m.net.hosting), ("AB23", true));
    assert!(m.net.room.as_ref().is_some_and(|r| r.names.contains_key("g1")), "the room as it is now");
    assert_ne!(super::super::roster::open_line(&m), "Finding a lobby...");
    // Leave on the prompt ends it
    let fx = m.step(Dev::Keys, BACK);
    assert!(m.net.leave.is_some(), "asks again: {fx:?} {:?} first {}", m.screen, m.net.first);
    m.step(Dev::Keys, UP);
    let fx = m.step(Dev::Keys, OK);
    assert!(net(&fx).contains(&Cmd::Leave), "{fx:?}");
    assert!(m.net.room.is_none() && m.net.away.is_none());
}

/// Kept open: the prompt's default row (Back then ✕ keeps it), home on the tile that opened it.
fn keep(m: &mut Menu) -> Vec<Effect> {
    keep_as(m, Dev::Keys)
}

/// Kept open as `dev` presses.
fn keep_as(m: &mut Menu, dev: Dev) -> Vec<Effect> {
    // ○ steps back one at a time (a ready player's pick undone first)
    let mut fx = Vec::new();
    while m.net.leave.is_none() && fx.len() < 6 {
        fx.extend(m.step(dev, BACK));
    }
    assert!(m.net.leave.is_some(), "{fx:?}");
    fx.extend(m.step(dev, OK));
    assert!(m.lobby_kept() && m.screen == Screen::Main, "{fx:?}");
    fx
}

/// A guest kept in a lobby: not ready while away; the host closing it ends it, and Match then searches afresh.
#[test]
fn a_kept_lobby_that_closes_is_gone() {
    let mut m = in_lobby();
    (m.net.hosting, m.net.me, m.net.prepared) = (false, "g1".into(), true);
    let fx = keep(&mut m);
    assert!(net(&fx).contains(&Cmd::Prepared(false)), "not ready while away: {fx:?}");
    let sel = m.sel;
    m.heard(Event::Failed("The host left.".into()));
    assert!(!m.lobby_kept() && m.net.room.is_none() && m.net.short.is_empty());
    assert_eq!((m.screen, m.sel), (Screen::Main, sel), "the menu stays where it is");
    let fx = match_again(&mut m);
    assert_eq!(m.screen, Screen::Mode, "a new lobby: the Singles / Doubles pick: {fx:?}");
}

/// Online switched off (the network let go) ends a kept lobby.
#[test]
fn quitting_online_ends_a_kept_lobby() {
    let mut m = in_lobby();
    keep(&mut m);
    m.kept_drop();
    assert!(!m.lobby_kept() && m.net.room.is_none() && !m.net.hosting);
    match_again(&mut m);
    assert_eq!(m.screen, Screen::Mode);
}

/// The list menu's Online opens the kept lobby too, the lobby's select as it was.
#[test]
fn list_menu_online_reopens_the_lobby() {
    let mut m = in_lobby();
    (m.players[0].ready, m.players[0].cursor) = (true, 5);
    let picked = m.players[0];
    m.net.hosts = Some(0);
    m.club.came = None;
    keep(&mut m);
    assert_eq!(m.sel, m.main_at(Row::Online), "home on Online");
    assert!(!m.players[0].ready, "not ready while away");
    // the menus use the players meanwhile
    m.players[0] = super::super::Player::fresh();
    let mut fx = Vec::new();
    m.go_online(Dev::Keys, &mut fx);
    assert!(net(&fx) == [Cmd::SteppedAway(false)] && m.screen == Screen::Chars && m.net.go == Some(Go::Quick), "{fx:?}");
    assert_eq!(m.players[0].cursor, picked.cursor, "the lobby's pick back");
    keep(&mut m);
    m.kept_back();
    assert_eq!((m.net.go, m.net.short.as_str(), m.players[0].cursor), (Some(Go::Quick), "AB23", picked.cursor));
}

/// Back in the lobby after a match (its screen, the lobby screen seen): Back asks, Keep open keeps the same lobby.
#[test]
fn after_a_match_the_lobby_is_kept_too() {
    let mut m = in_lobby();
    (m.screen, m.sel, m.net.first) = (Screen::Lobby, 0, false);
    m.net.status = "Back in the lobby.".into();
    let mut fx = Vec::new();
    for _ in 0..3 {
        if m.net.leave.is_some() {
            break;
        }
        fx.extend(m.step(Dev::Keys, BACK));
    }
    assert!(m.net.leave.is_some() && !net(&fx).contains(&Cmd::Leave), "{fx:?}");
    m.step(Dev::Keys, OK);
    assert!(m.lobby_kept() && m.screen == Screen::Main);
    let fx = match_again(&mut m);
    // B919: the host only says it's back (its own lobby, not a new one)
    assert!(net(&fx) == [Cmd::SteppedAway(false)] && m.screen == Screen::Chars && m.net.short == "AB23", "{fx:?}");
}

/// B916: a guest keeping the lobby open tells the host it stepped away, and back on it that it's back.
#[test]
fn a_guest_says_it_stepped_away_and_back() {
    let mut m = in_lobby();
    (m.net.hosting, m.net.me) = (false, "g1".into());
    let fx = keep(&mut m);
    assert!(net(&fx).contains(&Cmd::SteppedAway(true)), "{fx:?}");
    let fx = match_again(&mut m);
    assert_eq!(m.screen, Screen::Chars);
    assert_eq!(net(&fx), [Cmd::SteppedAway(false)], "{fx:?}");
}

/// B919: the host keeping its own lobby open marks itself stepped away (its guests all readying can't start the match
/// without it), and back that it's back; its own mark neither holds its Start nor shows as a guest's note.
#[test]
fn the_host_says_it_stepped_away_and_back() {
    let mut m = in_lobby();
    assert!(m.net.hosting);
    let fx = keep(&mut m);
    assert!(net(&fx).contains(&Cmd::SteppedAway(true)), "{fx:?}");
    let fx = match_again(&mut m);
    assert_eq!(m.screen, Screen::Chars);
    assert_eq!(net(&fx), [Cmd::SteppedAway(false)], "{fx:?}");
    let mut r = m.net.room.clone().unwrap();
    r.stepped_away.insert("host".into());
    m.net.status = "Back in your lobby.".into();
    m.heard(Event::Room(r.clone()));
    r.stepped_away.clear();
    m.heard(Event::Room(r));
    assert_eq!(m.net.status, "Back in your lobby.", "no note for the host's own mark");
}

/// B916: the host hears a guest step away; its Start waits, saying for whom; back, Start goes ahead.
#[test]
fn the_hosts_start_waits_for_a_guest_stepped_away() {
    let mut m = in_lobby();
    let mut r = m.net.room.clone().unwrap();
    r.names.insert("g1".into(), "Sam".into());
    m.heard(Event::Room(r.clone()));
    r.stepped_away.insert("g1".into());
    m.heard(Event::Room(r.clone()));
    assert_eq!(m.net.status, "Sam stepped away from the lobby.");
    let mut fx = Vec::new();
    m.start(&mut fx);
    assert!(!net(&fx).contains(&Cmd::Start), "{fx:?}");
    assert_eq!(m.net.status, "Sam stepped away from the lobby: Start once they're back.");
    r.stepped_away.clear();
    m.heard(Event::Room(r));
    assert_eq!(m.net.status, "Sam is back in the lobby.");
    let mut fx = Vec::new();
    m.start(&mut fx);
    assert!(net(&fx).contains(&Cmd::Start), "{fx:?}");
}

/// The menu's network events through its real `poll`, on `net` (a wired one: what it sends comes out of its receiver).
fn polling(m: Menu, net: crate::net::Net) -> bevy::prelude::App {
    use bevy::prelude::*;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.insert_resource(m).insert_resource(net).insert_resource(super::kept::net_tests::args());
    app.add_systems(Update, poll);
    app.update();
    app
}

/// `e` heard from the network, and a frame of the menu's poll.
fn hear(app: &mut bevy::prelude::App, e: Event) {
    app.world().resource::<crate::net::Net>().hear(e);
    app.update();
}

/// A guest's lobby (peer g1), kept open: home, its room as it was.
fn guest_kept() -> (Menu, Room) {
    let mut m = in_lobby();
    (m.net.hosting, m.net.me) = (false, "g1".into());
    keep(&mut m);
    let r = m.net.room.clone().unwrap();
    (m, r)
}

/// B915b: the host's Start while this guest is away doesn't pull it into the match from another menu: the countdown
/// (and a wait for mod choices or downloads) is stopped from here; a start that comes anyway leaves the lobby, the menu
/// where it is.
#[test]
fn a_start_while_away_does_not_pull_the_guest_in() {
    let (m, mut r) = guest_kept();
    let sel = m.sel;
    let (net, mut rx) = crate::net::Net::wired();
    let mut app = polling(m, net);
    r.count = 3;
    hear(&mut app, Event::Room(r.clone()));
    let sent: Vec<Cmd> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert_eq!(sent, [Cmd::Cancel], "the countdown stopped from here, once");
    // the room with no countdown: nothing to stop
    r.count = 0;
    hear(&mut app, Event::Room(r.clone()));
    assert!(rx.try_recv().is_err());
    // the host's machine waiting for downloads before its countdown: stopped too
    r.held = true;
    hear(&mut app, Event::Room(r.clone()));
    assert_eq!(rx.try_recv().ok(), Some(Cmd::Cancel));
    assert!(app.world().resource::<Menu>().lobby_kept(), "still kept");
    // the start came anyway (the stop too late): no match; the lobby left, the menu where it is
    hear(&mut app, Event::Start(r, "g1".into()));
    assert!(app.world().contains_resource::<crate::net::Net>(), "a match was launched from another menu");
    let m = app.world().resource::<Menu>();
    assert_eq!((m.screen, m.sel, m.lobby_kept(), m.net.room.is_none(), m.net.started), (Screen::Main, sel, false, true, false));
    let sent: Vec<Cmd> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert_eq!(sent, [Cmd::Leave]);
}

/// B915b: the host away on other menus is not pulled in either: a countdown its guests started by all being ready is
/// stopped from here.
#[test]
fn a_host_away_stops_its_guests_countdown() {
    let mut m = in_lobby();
    keep(&mut m);
    let mut r = m.net.room.clone().unwrap();
    let (net, mut rx) = crate::net::Net::wired();
    let mut app = polling(m, net);
    r.count = 3;
    hear(&mut app, Event::Room(r));
    assert_eq!(rx.try_recv().ok(), Some(Cmd::Cancel));
    assert!(app.world().resource::<Menu>().lobby_kept());
}

/// The menu's Online effects `fx` through the real `apply`, as its step system runs them (on the world's network,
/// if any).
fn applied(app: &mut bevy::prelude::App, fx: Vec<Effect>) {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::*;
    app.init_resource::<bevy::clipboard::Clipboard>();
    let mut fx = Some(fx.into_iter().filter_map(|e| if let Effect::Online(f) = e { Some(f) } else { None }).collect::<Vec<_>>());
    app.world_mut()
        .run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, net: Option<Res<crate::net::Net>>, mut clip: ResMut<bevy::clipboard::Clipboard>, args: Res<crate::Args>| {
            for f in fx.take().unwrap_or_default() {
                apply(f, &mut menu, &mut commands, net.as_deref(), &mut clip, &args.iso);
            }
        })
        .unwrap();
}

/// B915c: online quit (`Fx::Off` through `apply`) ends a kept lobby with its network; the menu's poll then has none,
/// and Match searches afresh.
#[test]
fn fx_off_ends_a_kept_lobby_and_its_network() {
    let mut m = in_lobby();
    keep(&mut m);
    let (net, _rx) = crate::net::Net::wired();
    let mut app = polling(m, net);
    assert!(app.world().resource::<Menu>().lobby_kept());
    applied(&mut app, vec![Effect::Online(Fx::Off)]);
    assert!(!app.world().resource::<Menu>().lobby_kept(), "ended by the quit itself, not only by the next poll");
    assert!(!app.world().contains_resource::<crate::net::Net>(), "the network let go");
    app.update();
    let mut m = app.world_mut().resource_mut::<Menu>();
    assert!(!m.lobby_kept() && m.net.room.is_none() && m.net.short.is_empty() && !m.net.hosting);
    match_again(&mut m);
    assert_eq!(m.screen, Screen::Mode, "a new lobby: the Singles / Doubles pick");
}

/// B915c: another lobby opened with one kept (a page's Open to online): the kept one is left on the network first,
/// then the new one opened.
#[test]
fn opening_another_lobby_leaves_the_kept_one() {
    let mut m = in_lobby();
    keep(&mut m);
    let (net, mut rx) = crate::net::Net::wired();
    let mut app = polling(m, net);
    let fx = {
        let mut m = app.world_mut().resource_mut::<Menu>();
        m.net.go = Some(Go::Host);
        let mut fx = Vec::new();
        m.online_open(&mut fx);
        fx
    };
    assert!(!app.world().resource::<Menu>().lobby_kept(), "the kept lobby forgotten");
    applied(&mut app, fx);
    let sent: Vec<Cmd> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    let (leave, host) = (sent.iter().position(|c| *c == Cmd::Leave), sent.iter().position(|c| matches!(c, Cmd::Host(_))));
    assert!(leave.is_some() && host.is_some() && leave < host, "Leave, then the new lobby: {sent:?}");
}

/// B915c: while the lobby is kept, the network doesn't count this machine as in it (its chat off over other menus,
/// `set_away` from the poll); open again, it is in it again.
#[test]
fn in_room_is_off_while_kept() {
    let m = in_lobby();
    let (net, _rx) = crate::net::Net::wired();
    net.enter_room();
    let mut app = polling(m, net);
    let in_room = |app: &bevy::prelude::App| app.world().resource::<crate::net::Net>().in_room();
    assert!(in_room(&app), "in the lobby");
    keep(&mut app.world_mut().resource_mut::<Menu>());
    app.update();
    assert!(!in_room(&app), "kept, on other menus");
    match_again(&mut app.world_mut().resource_mut::<Menu>());
    app.update();
    assert!(in_room(&app), "back in the lobby");
}

/// B915a: opened from the Clubhouse's Match and reopened from the list menu's Online, a second Keep open goes home on
/// Online (where it was reopened); reopened from another pad, that pad is 1P in the lobby.
#[test]
fn reopened_from_the_list_menu_with_another_pad() {
    let mut m = in_lobby();
    assert_eq!(m.kept_home(), Row::Local, "Match opened it");
    keep(&mut m);
    let pad = Dev::Pad(bevy::prelude::Entity::from_raw_u32(7).unwrap());
    let mut fx = Vec::new();
    m.go_online(pad, &mut fx);
    assert_eq!((m.screen, m.net.short.as_str()), (Screen::Chars, "AB23"), "the same lobby: {fx:?}");
    assert_eq!((m.p1, m.seats[0]), (Some(pad), Some(pad)), "the pad that reopened it is 1P");
    assert!(!m.seats.contains(&Some(Dev::Keys)), "the keyboard no longer holds a seat: {:?}", m.seats);
    assert_eq!(m.kept_home(), Row::Online, "Keep open goes home on Online, where it was reopened");
    keep_as(&mut m, pad);
    // Match again from the Clubhouse: home on Match after the next Keep open
    match_again(&mut m);
    assert_eq!(m.kept_home(), Row::Local);
}

/// B915a: the pad that opens the lobby again takes 1P's seat; one that already held a seat swaps with 1P's device;
/// with no 1P set, it takes the first seat.
#[test]
fn the_reopening_pad_takes_1p() {
    let pad = |n| Dev::Pad(bevy::prelude::Entity::from_raw_u32(n).unwrap());
    let mut m = Menu { seats: [Some(Dev::Keys), Some(pad(7)), None, None], p1: Some(Dev::Keys), ..Default::default() };
    m.take_p1(pad(7));
    assert_eq!((m.p1, m.seats), (Some(pad(7)), [Some(pad(7)), Some(Dev::Keys), None, None]), "swapped");
    m.take_p1(pad(7));
    assert_eq!(m.seats, [Some(pad(7)), Some(Dev::Keys), None, None], "already 1P: nothing moves");
    m.take_p1(pad(8));
    assert_eq!((m.p1, m.seats), (Some(pad(8)), [Some(pad(8)), Some(Dev::Keys), None, None]), "a pad with no seat: 1P's");
    let mut m = Menu { seats: [None; 4], p1: None, ..Default::default() };
    m.take_p1(pad(7));
    assert_eq!((m.p1, m.seats[0]), (Some(pad(7)), Some(pad(7))), "no 1P before");
}

/// B922: a guest is told when the host steps away from its own lobby kept open (a Ready then starts nothing until it's
/// back), and when it's back.
#[test]
fn a_guest_hears_the_host_step_away_and_back() {
    let mut m = in_lobby();
    (m.net.hosting, m.net.me) = (false, "g1".into());
    let mut r = m.net.room.clone().unwrap();
    r.names.insert("host".into(), "Kim".into());
    m.heard(Event::Room(r.clone()));
    m.net.status.clear();
    r.stepped_away.insert("host".into());
    m.heard(Event::Room(r.clone()));
    assert_eq!(m.net.status, "Kim stepped away from the lobby: the match starts once they're back.");
    r.stepped_away.clear();
    m.heard(Event::Room(r.clone()));
    assert_eq!(m.net.status, "Kim is back in the lobby.");
    // another guest stepping away is the host's business, not this guest's note
    m.net.status.clear();
    r.stepped_away.insert("g2".into());
    m.heard(Event::Room(r));
    assert_eq!(m.net.status, "");
}
