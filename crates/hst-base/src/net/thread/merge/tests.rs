//! B918: two lone Quickplay lobbies of a mode merge into one.

use crate::net::*;
use std::time::Duration;

fn quick_room(doubles: bool, players: usize) -> Room {
    let mut r = Room { name: "q".into(), doubles, games: 4, umpire: 4, seats: vec![None; if doubles { 4 } else { 2 }], quick: true, ..Default::default() };
    r.take("host", &(0..players).map(|i| Pick::disc(i, 0)).collect::<Vec<_>>());
    r
}

fn lone(id: &str, doubles: bool, taken: usize) -> Listing {
    Listing { id: id.into(), doubles, taken, seats: if doubles { 4 } else { 2 }, build: crate::handshake::build().into(), lone: true, ..Default::default() }
}

/// Of two lone Quickplay lobbies whose players fit together, the lower endpoint ID leaves for the higher; never for a
/// lobby of the other mode, one with guests in (not lone), or one passed over.
#[test]
fn the_rule_picks_one_side() {
    let (room, me) = (quick_room(true, 1), "b");
    let pick = |list: &[Listing], passed: &[String]| Listing::merge_target(list, me, &room, passed).map(|l| l.id);
    assert_eq!(pick(&[lone("c", true, 1)], &[]), Some("c".into()), "the lower ID leaves");
    assert_eq!(pick(&[lone("a", true, 1)], &[]), None, "the higher ID stays");
    assert_eq!(pick(&[lone("c", false, 1)], &[]), None, "the other mode");
    assert_eq!(pick(&[Listing { lone: false, ..lone("c", true, 1) }], &[]), None, "not lone");
    assert_eq!(pick(&[lone("c", true, 1)], &["c".into()]), None, "passed over");
    // 2 here, 3 there: 5 players don't fit 4 seats, from either side
    assert_eq!(Listing::merge_target(&[lone("c", true, 3)], me, &quick_room(true, 2), &[]), None, "doesn't fit there");
    assert_eq!(Listing::merge_target(&[lone("b", true, 2)], "c", &quick_room(true, 3), &[]), None, "nor here");
    // 3 here, 1 there: fits, the lower ID leaves with its 3
    assert_eq!(Listing::merge_target(&[lone("c", true, 1)], me, &quick_room(true, 3), &[]).map(|l| l.id), Some("c".into()));
    assert!(quick_room(true, 1).lone() && !Room { quick: false, ..quick_room(true, 1) }.lone());
}

/// Two players choose Online's Match (doubles) at the same moment with no lobby open: each opens its own, then one
/// leaves its lobby and joins the other's, so both end up in one lobby.
#[test]
fn two_lone_quickplay_lobbies_merge() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let testnet = rt.block_on(n0_mainline::Testnet::new(10)).unwrap();
    let names = ["b918-a", "b918-b"];
    for n in names {
        super::super::warm::TESTNETS.lock().unwrap().push((n.into(), testnet.bootstrap.clone()));
        super::super::warm::NO_LAN.lock().unwrap().push(n.into());
    }
    let nets: Vec<Net> = names.iter().map(|n| Net::start(Online { name: (*n).into(), relay: Relay::Off, ..Default::default() })).collect();
    // both network threads up first (their start takes long under a full parallel test run)
    let t = std::time::Instant::now();
    let mut online = [false; 2];
    while t.elapsed() < Duration::from_secs(30) && !online.iter().all(|&b| b) {
        for (i, net) in nets.iter().enumerate() {
            online[i] |= net.poll().iter().any(|e| matches!(e, Event::Status(s) if s == "Online."));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(online, [true; 2], "the network threads didn't start in {:?}", t.elapsed());
    for net in &nets {
        net.send(Cmd::Quick(quick_room(true, 1)));
    }
    let t = std::time::Instant::now();
    let (mut hosted, mut merged, mut two) = ([false; 2], [false; 2], [false; 2]);
    while t.elapsed() < Duration::from_secs(30) && !two.iter().all(|&b| b) {
        for (i, net) in nets.iter().enumerate() {
            for e in net.poll() {
                match e {
                    Event::Hosting => hosted[i] = true,
                    Event::Merging => merged[i] = true,
                    Event::Room(r) => two[i] = r.seats.iter().flatten().count() == 2,
                    e => eprintln!("{i} {:.2}s {e:?}", t.elapsed().as_secs_f32()),
                }
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    eprintln!("hosted {hosted:?}, merged {merged:?}, one lobby of two {two:?} after {:?}", t.elapsed());
    assert_eq!(hosted, [true; 2], "each opened its own lobby first");
    assert!(two.iter().all(|&b| b), "still two lobbies of one after {:?}", t.elapsed());
    assert_eq!(merged.iter().filter(|&&m| m).count(), 1, "exactly one side left its lobby");
}

/// B1048: a lone lobby whose host misses one ping (a slow network) is tried again on a later look, not passed over
/// for good: two players who pressed Match together still end up in one lobby.
#[test]
fn a_missed_ping_is_tried_again_next_look() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let rt = tokio::runtime::Runtime::new().unwrap();
    let pings = std::sync::Arc::new(AtomicUsize::new(0));
    let p = pings.clone();
    let look = super::looks(
        "b".into(),
        quick_room(true, 1),
        Vec::new(),
        || -> Vec<super::Board<'static>> { vec![Box::pin(async { vec![lone("c", true, 1)] })] },
        Vec::new,
        // the host of "c" doesn't answer the first ping, then does
        move |id: String| {
            let n = p.fetch_add(1, Ordering::SeqCst);
            async move { id == "c" && n > 0 }
        },
    );
    let found = rt.block_on(async { tokio::time::timeout(Duration::from_secs(5), look).await });
    assert_eq!(found.ok().map(|l| l.id), Some("c".into()), "\"c\" passed over for good after {} ping(s)", pings.load(Ordering::SeqCst));
}
