//! B932: a saved online match hosted again from Continue: the lobby's seats are the save's players, this machine's
//! pad takes its seat back with ✕, and any seat may change before Resume.
use super::*;

/// The saved room of a doubles match: 1P played by `me` (this machine's "host", or a guest that isn't here), on
/// character 3's second costume with the other hand; 2P-4P computer players drawn from the Random card.
fn saved_room(me: &str) -> Room {
    let mut r = Room { name: "t".into(), doubles: true, court: 2, sets: 1, games: 4, umpire: 4, seats: vec![None; 4], ..Default::default() };
    r.seats[0] = Some(Seat { peer: me.into(), pick: Pick { swap: true, ..Pick::disc(3, 1) } });
    for (i, c) in [(1, 5), (2, 7), (3, 9)] {
        r.seats[i] = Some(Seat { peer: crate::net::CPU.into(), pick: Pick { random: true, ..Pick::disc(c, 0) } });
    }
    r.names.insert("host".into(), "Them".into());
    r.names.insert(me.into(), "Me".into());
    r
}

/// The net's events into the menu until `until` (5 s at most).
fn pump(m: &mut Menu, n: &Net, until: impl Fn(&Menu) -> bool) {
    let t = std::time::Instant::now();
    while t.elapsed() < std::time::Duration::from_secs(5) {
        for e in n.poll() {
            m.heard(e);
        }
        if until(m) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// The menu's own commands out to the net.
fn send(n: &Net, fx: Vec<Effect>) {
    for e in fx {
        if let Effect::Online(Fx::Net(c)) = e {
            n.send(c);
        }
    }
}

/// Continue's lobby hosted with the keyboard as 1P, the save (1P `me`) offered and resumed.
fn resumed(me: &str) -> (Menu, Net) {
    let dev = super::super::Dev::Keys;
    let mut m = Menu { p1: Some(dev), net: View { cfg: Some(Online { relay: Relay::Off, ..default() }), ..default() }, ..default() };
    let mut fx = Vec::new();
    m.online_prep(dev, &mut fx);
    (m.net.host_save, m.net.go, m.net.fit, m.doubles) = (true, Some(Go::Host), 0, true);
    m.online_enter(&mut fx);
    let n = Net::start(Online { relay: Relay::Off, ..default() });
    send(&n, fx);
    pump(&mut m, &n, |m| m.net.room.is_some());
    let resume = crate::net::Resume { chip: "3-2".into(), score: "3-2".into(), on: true, saved: Box::new(saved_room(me)) };
    n.send(Cmd::Resume(Some(resume)));
    pump(&mut m, &n, |m| m.net.room.as_ref().is_some_and(|r| r.resuming()));
    (m, n)
}

/// A seat as (peer, character, costume, Random, other hand).
fn seat(m: &Menu, i: usize) -> Option<(String, usize, usize, bool, bool)> {
    m.net.room.as_ref()?.seats[i].as_ref().map(|s| (s.peer.clone(), s.pick.char, s.pick.costume, s.pick.random, s.pick.swap))
}

/// What player `p`'s card shows: (character, costume, Random, other hand).
fn card(m: &Menu, p: usize) -> (usize, usize, bool, bool) {
    let pl = m.players[p];
    (pl.char(), pl.costume, pl.random, pl.swap)
}

/// The doubles save this machine's 1P played: the seats open on the saved characters (the computers' drawn ones, not
/// the ? card), 1P's card on its own saved pick; 2P's character changed before Resume is taken, still resuming.
#[test]
fn a_saved_doubles_match_opens_on_its_players_and_takes_a_changed_one() {
    let (mut m, n) = resumed("host");
    assert_eq!(seat(&m, 0), Some(("host".into(), 3, 1, false, true)));
    assert_eq!((1..4).map(|i| seat(&m, i).map(|s| (s.1, s.3))).collect::<Vec<_>>(), [Some((5, false)), Some((7, false)), Some((9, false))]);
    assert_eq!((0..4).map(|p| card(&m, p)).collect::<Vec<_>>(), [(3, 1, false, true), (5, 0, false, false), (7, 0, false, false), (9, 0, false, false)]);
    let v = m.net.room.as_ref().unwrap().ver;
    n.send(Cmd::Bot(1, Some(Pick::disc(11, 2))));
    pump(&mut m, &n, |m| m.net.room.as_ref().is_some_and(|r| r.ver > v));
    let r = m.net.room.as_ref().unwrap();
    assert_eq!((seat(&m, 1).map(|s| (s.1, s.2)), card(&m, 1).0), (Some((11, 2)), 11), "2P's new character");
    assert!(r.resuming() && r.resume_ready(), "Resume still on, ready to start");
    n.send(Cmd::Leave);
}

/// The save's 1P was a guest that isn't here (the host watched): 1P opens empty, "Press to join"; ✕ from this
/// machine's pad takes it, on 1P's saved pick, and Start can go.
#[test]
fn the_pad_takes_back_1p_with_x() {
    let (mut m, n) = resumed("k51old");
    assert_eq!(seat(&m, 0), None, "1P waits for its player");
    assert_eq!(seat(&m, 2).map(|s| (s.1, s.3)), Some((7, false)));
    assert_eq!(m.lobby_join_seat(), Some(0), "Press to join");
    assert!(!m.can_rejoin(1) && m.can_rejoin(0), "✕ joins on the seat it takes");
    m.sel = m.items().iter().position(|it| *it == Item::Seat(0)).unwrap();
    assert_eq!(m.lobby_ok(), Some("Join"));
    let fx = m.step(super::super::Dev::Keys, Press { ok: true, ..default() });
    send(&n, fx);
    pump(&mut m, &n, |m| m.net.room.as_ref().is_some_and(|r| r.seats[0].is_some()));
    assert_eq!(seat(&m, 0), Some(("host".into(), 3, 1, false, true)), "1P back on its saved pick");
    assert_eq!(card(&m, 0), (3, 1, false, true));
    assert!(m.seats[0].is_some() && m.net.room.as_ref().unwrap().resume_ready());
    n.send(Cmd::Leave);
}
