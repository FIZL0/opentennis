#[test]
fn delay_from_best_rtt() {
    let low: std::collections::VecDeque<u32> = [40, 42, 38, 41].into();
    let spiky: std::collections::VecDeque<u32> = [40, 42, 900, 38, 41].into();
    assert_eq!(best_rtt(Some(&spiky)), Duration::from_millis(38));
    assert_eq!(delay_at(best_rtt(Some(&spiky)), 60), delay_at(best_rtt(Some(&low)), 60));
    assert!(delay_at(best_rtt(Some(&spiky)), 60) < delay_at(Duration::from_millis(900), 60));
    assert_eq!(best_rtt(None), Duration::from_millis(250));
    assert_eq!(best_rtt(Some(&Default::default())), Duration::from_millis(250));
}

use super::*;

fn room(doubles: bool) -> Room {
    // B215: a shorter start countdown for the tests (each starts one)
    COUNTDOWN_MS.store(1000, std::sync::atomic::Ordering::Relaxed);
    Room { name: "t".into(), doubles, court: 0, sets: 0, games: 4, umpire: 4, seats: vec![None; if doubles { 4 } else { 2 }], ..Default::default() }
}

/// M126: a rejoiner gets the away seat it says it had, before one away by its name (two players can share a name),
/// else the first away; a seat it names that isn't away is no claim.
#[test]
fn a_rejoiner_gets_its_own_seat_back() {
    let mut r = room(true);
    r.take("host", &[Pick::disc(0, 0)]);
    r.take("a", &[Pick::disc(1, 0)]);
    r.take("b", &[Pick::disc(2, 0)]);
    r.names.extend([("a".into(), "Sam".into()), ("b".into(), "Sam".into())]);
    let away = vec!["a".to_string(), "b".to_string()];
    let at = |p: &str| r.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.peer == p)).unwrap() as u8;
    assert_eq!(back_for(&r, &away, "Sam", Some(at("b"))).as_deref(), Some("b"));
    assert_eq!(back_for(&r, &away, "Sam", Some(at("a"))).as_deref(), Some("a"));
    assert_eq!(back_for(&r, &away, "Sam", None).as_deref(), Some("a"), "by name: the first");
    assert_eq!(back_for(&r, &["b".into()], "Sam", Some(at("host"))).as_deref(), Some("b"), "the host's seat isn't away");
    assert_eq!(back_for(&r, &["b".into()], "Alex", Some(9)).as_deref(), Some("b"));
    assert_eq!(back_for(&r, &[], "Sam", Some(at("a"))), None);
}

/// B602: the host passes on none of a guest's host-only match messages, a guest's pads only for its own seats,
/// and its keep-alive / loaded / switched-away words under its own name.
#[test]
fn the_host_drops_a_guests_forged_match_messages() {
    let mut r = room(true);
    r.take("host", &[Pick::disc(0, 0)]);
    r.take("a", &[Pick::disc(1, 0)]);
    r.take("b", &[Pick::disc(2, 0)]);
    let at = |p: &str| r.seats.iter().position(|s| s.as_ref().is_some_and(|s| s.peer == p)).unwrap() as u8;
    let (a, b, host) = (at("a"), at("b"), at("host"));
    let pass = |m: Msg| from_guest(&r, "a", m);
    for m in [
        Msg::Away { who: vec!["b".into()], left: 9, ask: true },
        Msg::State { tick: 3, data: vec![1; 8], last: true },
        Msg::Lobby(r.clone()),
        Msg::Restart { round: 1, tick: 3, room: r.clone(), last: [[0; 6]; 4], data: Vec::new(), end: true },
        Msg::Pads { tick: 5, seats: vec![(b, [1; 6]), (host, [1; 6])] },
        Msg::Intro { tick: 5, seats: vec![(9, [1; 6])] },
        Msg::Chat { from: "a".into(), name: String::new(), text: "hi".into() },
    ] {
        assert_eq!(pass(m.clone()), None, "{m:?}");
    }
    assert_eq!(pass(Msg::Pads { tick: 5, seats: vec![(b, [1; 6]), (a, [2; 6])] }), Some(Msg::Pads { tick: 5, seats: vec![(a, [2; 6])] }));
    assert_eq!(pass(Msg::Intro { tick: 5, seats: vec![(a, [2; 6])] }), Some(Msg::Intro { tick: 5, seats: vec![(a, [2; 6])] }));
    assert_eq!(pass(Msg::Alive("b".into())), Some(Msg::Alive("a".into())));
    assert_eq!(pass(Msg::Loaded("b".into())), Some(Msg::Loaded("a".into())));
    assert_eq!(pass(Msg::Hidden("b".into())), Some(Msg::Hidden("a".into())));
    for m in [Msg::Hash { tick: 4, hash: 7 }, Msg::Pause(true), Msg::Bye("x".into()), Msg::Resynced(4), Msg::Choose(true)] {
        assert_eq!(pass(m.clone()), Some(m));
    }
}

/// B292: every person in ready doesn't count down while a seat is open; a full lobby does.
#[test]
fn no_autostart_with_open_seats() {
    let mut r = room(true);
    r.take("host", &[Pick::disc(0, 0)]);
    r.take("g", &[Pick::disc(1, 0)]);
    r.picking.clear();
    r.ready.insert("g".into());
    assert!(r.all_ready() && !r.all_set(), "two seats open");
    r.take("h", &[Pick::disc(2, 0), Pick::disc(3, 0)]);
    r.picking.clear();
    r.ready.insert("h".into());
    assert!(r.all_set(), "full and ready");
}

/// M197: resuming a saved match: its court and line-up back, its dropped player's seat kept for that player (known
/// by its player id on a new peer), nobody else's to take, and Start waiting until it's back.
#[test]
fn a_resumed_lobby_keeps_the_dropped_seat() {
    let mut r = room(true);
    r.take("host", &[Pick::disc(0, 0)]);
    r.take("h", &[Pick::disc(4, 0)]);
    r.take("g", &[Pick::disc(1, 0)]);
    r.seats[3] = Some(Seat { peer: CPU.into(), pick: Pick::disc(9, 0) });
    r.court = 3;
    for (p, n) in [("host", "Host"), ("h", "Hal"), ("g", "Gil")] {
        r.names.insert(p.into(), n.into());
    }
    r.ids = [("g".to_string(), "id-g".to_string()), ("h".into(), "id-h".into())].into();
    let saved = r.clone();
    r.back_to_lobby(&["g".into()]);
    r.court = 0;
    assert!(!r.resume_on(true), "nothing to resume");
    r.resume = Some(Resume { chip: "3-5".into(), score: "3-5".into(), on: false, saved: Box::new(saved.clone()) });
    assert!(r.resume_ready(), "a new match starts as usual");
    assert!(r.resume_on(true));
    assert_eq!((r.court, r.seats[3].as_ref().map(|s| s.pick.char)), (3, Some(9)), "the save's court and computer seat");
    assert_eq!(r.waiting(), vec![(2, "g".to_string())]);
    assert_eq!((r.back_of(), r.resume_ready(), r.kept()), ((2, 3), false, vec![2]));
    assert_eq!(r.resume.as_ref().unwrap().name("g"), "Gil");
    assert!(r.returning("x", Some("other"), "Xan").is_empty(), "a stranger isn't the dropped player");
    assert!(r.returning("x", None, "Xan").is_empty());
    assert_eq!(r.returning("g2", Some("id-g"), "Gil"), vec![2], "the dropped player on a new peer");
    assert!(r.take_from("g2", &[Pick::disc(5, 0)], &[2]));
    r.saved_picks("g2");
    assert_eq!(r.seats[2].as_ref().map(|s| (s.peer.as_str(), s.pick.char)), Some(("g2", 1)), "its own seat and saved pick");
    assert!(r.resume_ready() && r.waiting().is_empty());
    assert_eq!(r.seats.iter().flatten().map(|s| s.pick.char).collect::<Vec<_>>(), vec![0, 4, 1, 9]);
    assert!(r.resume_on(false));
    assert!(r.seats[3].is_none() && !r.resuming(), "a new match: the computer's seat open");
    r.take("x", &[Pick::disc(7, 0)]);
    assert!(!r.resume_on(true), "someone not in the save is seated");
}

/// B932: a saved doubles match the host only watched (1P a guest who isn't here, the rest computer players) resumed:
/// the seats show the saved characters, the host's pad takes 1P back on its saved pick, and a seat may still change.
#[test]
fn a_resumed_lobby_lets_the_host_take_a_saved_seat_and_change_it() {
    let mut saved = room(true);
    saved.seats[0] = Some(Seat { peer: "k".into(), pick: Pick { swap: true, ..Pick::disc(3, 1) } });
    for (i, c) in [(1, 5), (2, 7), (3, 9)] {
        saved.seats[i] = Some(Seat { peer: CPU.into(), pick: Pick { random: true, ..Pick::disc(c, 0) } });
    }
    saved.names.insert("k".into(), "Kim".into());
    let mut r = room(true);
    r.names.insert("host".into(), "Host".into());
    r.take("host", &[Pick { random: true, ..Pick::disc(0, 0) }]);
    r.resume = Some(Resume { chip: "3-5".into(), score: "3-5".into(), on: false, saved: Box::new(saved) }.drawn());
    assert!(r.resume_on(true), "the host's own seat doesn't stop it");
    let seat = |r: &Room, i: usize| r.seats[i].as_ref().map(|s| (s.peer.clone(), s.pick.char, s.pick.costume, s.pick.random, s.pick.swap));
    assert_eq!(seat(&r, 0), None, "1P open for its player");
    assert_eq!(seat(&r, 1), Some((CPU.into(), 5, 0, false, false)), "a computer seat on its saved character, not ?");
    assert_eq!((r.waiting(), r.resume_ready()), (vec![(0, "k".to_string())], false));
    assert!(!r.repick("x", &[Pick::disc(2, 0)]) && r.seats[0].is_none(), "a seatless guest can't take the kept seat");
    assert_eq!(r.rejoin_seat(), Some(0));
    assert!(r.repick("host", &[Pick { random: true, ..Pick::disc(0, 0) }]), "the pad's ✕");
    assert_eq!(seat(&r, 0), Some(("host".into(), 3, 1, false, true)), "1P back on its saved pick");
    assert!(r.waiting().is_empty() && r.resume_ready());
    assert!(r.bot(1, Some(Pick::disc(11, 2))), "2P's character changed");
    assert!(r.repick("host", &[Pick::disc(2, 0)]), "1P's too");
    assert_eq!((seat(&r, 0).map(|s| s.1), seat(&r, 1).map(|s| s.1)), (Some(2), Some(11)));
    assert!(r.resuming() && r.resume_ready());
}

/// B523: the host's swaps trade two seats' players (or move one to an open seat), never one peer's two and never
/// out of a peer's order.
#[test]
fn seats_swap_keeping_each_peers_order() {
    let mut r = room(true);
    r.take("host", &[Pick::disc(0, 0)]);
    r.take("g", &[Pick::disc(1, 0), Pick::disc(2, 0)]);
    r.seats[3] = Some(Seat { peer: CPU.into(), pick: Pick::disc(3, 0) });
    let peers = |r: &Room| r.seats.iter().map(|s| s.as_ref().map_or("", |s| s.peer.as_str()).to_string()).collect::<Vec<_>>();
    let ver = r.ver;
    assert!(r.swap(1, 0) && peers(&r) == ["g", "host", "g", CPU] && r.ver == ver + 1, "{:?}", peers(&r));
    assert!(!r.can_swap(0, 2), "one peer's two");
    assert!(!r.can_swap(0, 3), "g's first player would go after its second");
    assert!(r.swap(2, 3) && peers(&r) == ["g", "host", CPU, "g"]);
    assert!(r.swap(2, 1) && peers(&r) == ["g", CPU, "host", "g"], "host and computer");
    assert!(!r.can_swap(1, 1) && !r.can_swap(1, 4));
    r.seats[1] = None;
    assert!(r.swap(2, 1) && peers(&r) == ["g", "host", "", "g"], "onto an open seat");
    assert!(r.can_swap(2, 1) && !r.can_swap(2, 2));
    r.seats[2] = None;
    r.seats[0] = None;
    assert!(!r.can_swap(0, 2), "two open seats");
}

#[test]
fn relay_off_fails_fast_on_relay_only_tickets() {
    let id = SecretKey::from_bytes(&[7; 32]).public();
    let relay = EndpointAddr::new(id).with_relay_url("https://use1-1.relay.n0.iroh.link./".parse().unwrap());
    let direct = EndpointAddr::new(id).with_ip_addr("192.168.1.2:4000".parse().unwrap());
    // a browser host's ticket: only its relay
    assert!(unreachable(&relay, false, true).is_some());
    assert!(unreachable(&relay, true, true).is_none());
    // a relay-off host on the LAN, and bare IDs (found by mDNS/DHT)
    assert!(unreachable(&direct, false, true).is_none());
    assert!(unreachable(&EndpointAddr::new(id), false, false).is_none());
}

/// B266: a code's record keeps the last home relay while the address has none (a net report without one), so a
/// browser isn't told the host has Relay off.
#[test]
fn code_ticket_keeps_the_last_relay() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let ep = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
        let home: RelayUrl = "https://use1-1.relay.n0.iroh.link./".parse().unwrap();
        let relay = |t: String| EndpointAddr::from(t.parse::<EndpointTicket>().unwrap()).relay_urls().next().cloned();
        assert_eq!(relay(code_ticket(&ep, None)), None);
        assert_eq!(relay(code_ticket(&ep, Some(&home))), Some(home));
    });
}

#[test]
fn seats_fill_and_free() {
    let mut r = room(true);
    assert!(r.take("a", &[Pick::disc(1, 0), Pick::disc(2, 0)]));
    assert!(!r.take("b", &vec![Pick::disc(3, 0); 3]));
    assert!(r.take("b", &[Pick::disc(3, 0)]));
    assert_eq!(r.open(), 1);
    r.leave("a");
    assert_eq!(r.open(), 3);
    assert_eq!(r.seats[2].as_ref().unwrap().peer, "b");
}

/// B195: a joiner's placeholder seats take its chosen picks (same count only), no longer picking or ready.
/// A vanilla lobby refuses mod picks, and going vanilla puts the seated mods' donors in.
#[test]
fn vanilla_lobby_has_no_mods() {
    let w = crate::mods_online::Wire {
        id: "x".into(), name: "X".into(), donor: 5, hand: 1.0, base: 5, overrides: vec![], ai_row: 5,
        names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: 1, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
    };
    let modded = Pick { r#mod: Some(Box::new(w)), swap: true, random: true, ..Pick::disc(5, 2) };
    let mut r = room(false);
    assert!(r.take("host", std::slice::from_ref(&modded)));
    assert!(r.allowed(std::slice::from_ref(&modded)).is_ok());
    let v = r.ver;
    assert!(r.set_vanilla(true) && !r.set_vanilla(true));
    assert_eq!((r.seats[0].as_ref().unwrap().pick.clone(), r.ver), (Pick { swap: true, random: true, ..Pick::disc(5, 0) }, v + 1), "B520: Random and the hand kept");
    assert!(r.allowed(&[modded]).is_err() && r.allowed(&[Pick::disc(1, 0)]).is_ok());
}

#[test]
fn repick_fills_held_seats() {
    let mut r = room(true);
    assert!(r.take("host", &[Pick::disc(0, 0)]));
    assert!(r.take("g", &[Pick::disc(0, 0), Pick::disc(0, 0)]));
    (r.picking, r.ready) = (["g".into()].into(), ["g".into()].into());
    let v = r.ver;
    assert!(!r.repick("g", &[Pick::disc(3, 1)]), "two seats held");
    assert!(r.repick("g", &[Pick::disc(3, 1), Pick::disc(5, 0)]));
    let chars: Vec<_> = r.seats.iter().flatten().map(|s| s.pick.char).collect();
    assert_eq!((chars, r.picking.is_empty(), r.ready.is_empty(), r.ver), (vec![0, 3, 5], true, true, v + 1));
    // a third local player joins: the first open seat
    assert!(r.repick("g", &[Pick::disc(3, 1), Pick::disc(5, 0), Pick::disc(7, 0)]));
    assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| (s.peer.as_str(), s.pick.char))).collect::<Vec<_>>(), [Some(("host", 0)), Some(("g", 3)), Some(("g", 5)), Some(("g", 7))]);
}

/// F69: a team-up room takes two people: a second local player past them doesn't join, and the list shows two seats.
#[test]
fn team_up_takes_two_people() {
    let mut r = room(true);
    r.team = TEAM_GAUNTLET;
    assert!(r.take("host", &[Pick::disc(0, 0)]));
    assert!(!r.team_full(1) && r.team_full(2));
    assert!(r.take("g", &[Pick::disc(3, 0)]));
    assert!(r.team_full(1), "a third person is turned away");
    assert!(!r.repick("g", &[Pick::disc(3, 0), Pick::disc(5, 0)]), "a second local player past two doesn't join");
    assert_eq!(r.seats.iter().flatten().count(), 2);
    let l = Listing::of(iroh::SecretKey::generate().public(), &r);
    assert_eq!((l.taken, l.seats, l.open()), (2, 2, 0));
    r.team = 0;
    assert!(!r.team_full(2), "versus: the seats are the limit");
}

/// B40g3: the host's handicaps stay on their seats through a peer's new picks, a computer's new pick, a trade of
/// seats and going vanilla; a guest's picks bring none, and the room carries them to every peer.
#[test]
fn handicaps_are_the_hosts_and_stay_on_their_seats() {
    let mut r = room(true);
    let two = Pick { handicap: 2, ..Pick::disc(0, 0) };
    assert!(r.take("host", &[Pick::disc(0, 0)]));
    assert!(r.take("g", &[two.clone(), Pick::disc(4, 0)]), "seated");
    let levels = |r: &Room| r.seats.iter().map(|s| s.as_ref().map_or(9, |s| s.pick.handicap)).collect::<Vec<_>>();
    assert_eq!(levels(&r), [0, 0, 0, 9], "a joining guest brings no handicap");
    let v = r.ver;
    assert!(r.set_handicap(1, 1) && r.set_handicap(0, 2) && r.ver == v + 2);
    assert!(!r.set_handicap(1, 1) && !r.set_handicap(3, 1) && !r.set_handicap(2, 3), "no change, an open seat, past two");
    assert!(r.repick("g", &[two, Pick::disc(5, 0)]));
    assert_eq!(levels(&r), [2, 1, 0, 9], "the guest's own picks don't change them");
    assert!(r.bot(3, Some(Pick::disc(6, 0))) && r.set_handicap(3, 2) && r.bot(3, Some(Pick::disc(7, 1))));
    assert_eq!(r.seats[3].as_ref().unwrap().pick.handicap, 2, "a computer picked again keeps it");
    assert!(r.swap(0, 3));
    assert_eq!(levels(&r), [2, 1, 0, 2]);
    assert!(r.set_vanilla(true) && levels(&r) == [2, 1, 0, 2]);
    let wire: Room = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
    assert_eq!(levels(&wire), [2, 1, 0, 2]);
    assert!(!serde_json::to_string(&Pick::disc(0, 0)).unwrap().contains("handicap"), "none: not on the wire");
}

/// F32b: the host's first server: Random over the four by its dice with a person on each team (the computer
/// partner too), 1P's with a team all computer players; it rides the room to every guest.
#[test]
fn the_hosts_first_server_is_random_with_a_person_each_side() {
    let mut r = room(true);
    assert!(r.take("host", &[Pick::disc(3, 0)]));
    r.bots();
    assert!((0..64u64).all(|d| r.draw_first_server(d << 24) == 0), "the other team all computer: 1P serves");
    r.seats[2].as_mut().unwrap().peer = "g".into();
    let drawn: std::collections::BTreeSet<u8> = (0..64u64).map(|d| r.draw_first_server(d << 24)).collect();
    assert_eq!(drawn, [0, 1, 2, 3].into());
    r.first_server = 3;
    let wire: Room = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
    assert_eq!(wire.first_server, 3);
    r.first_server = 0;
    assert!(!serde_json::to_string(&r).unwrap().contains("first_server"), "1P: not on the wire");
}

/// Start's open seats go to random disc characters nobody holds, not always the first (Ashley).
#[test]
fn start_bots_are_random() {
    let drawn = |seed| {
        let mut r = room(true);
        assert!(r.take("host", &[Pick::disc(3, 0)]));
        r.seed = seed;
        r.bots();
        r.seats.iter().map(|s| s.as_ref().unwrap().pick.char).collect::<Vec<_>>()
    };
    let all: Vec<_> = (1..40).map(drawn).collect();
    for d in &all {
        let mut u = d.clone();
        u.sort();
        u.dedup();
        assert_eq!((u.len(), d.iter().filter(|&&c| c == 3).count()), (4, 1), "{d:?}");
    }
    assert!(all.iter().any(|d| !d.contains(&0)) && all.iter().any(|d| d != &all[0]), "{all:?}");
}

/// B522: a guest's player to the other team: its first open seat, else a computer's (who trades places); never a
/// person's, never someone else's player.
#[test]
fn a_guest_swaps_team() {
    let mut r = room(true);
    assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]));
    assert!(r.bot(3, Some(Pick::disc(4, 0))));
    assert_eq!(r.team_target(1), Some(2), "the open seat first");
    assert!(!r.switch_team("h", 1) && !r.switch_team("g", 0), "only its own player");
    let v = r.ver;
    assert!(r.switch_team("g", 1) && r.ver == v + 1);
    assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| s.peer.as_str())).collect::<Vec<_>>(), [Some("host"), None, Some("g"), Some(CPU)]);
    assert!(r.bot(1, Some(Pick::disc(5, 0))) && r.switch_team("g", 2), "onto the computer's, which comes over");
    assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| s.pick.char)).collect::<Vec<_>>(), [Some(0), Some(1), Some(5), Some(4)]);
    let mut s = room(false);
    assert!(s.take("host", &[Pick::disc(0, 0)]) && s.take("g", &[Pick::disc(1, 0)]));
    assert_eq!(s.team_target(1), None, "singles against the host: nowhere to go");
    assert!(!s.switch_team("g", 1));
}

/// B201: the host's computer players (open and people's seats only), singles/doubles (the taken seats first, if
/// they fit), and each seat's live place by its peer's held-seat order.
#[test]
fn host_bots_mode_and_live_places() {
    let mut r = room(true);
    assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0), Pick::disc(2, 0)]));
    assert!(!r.bot(1, Some(Pick::disc(4, 0))), "a person's seat");
    assert!(!r.bot(9, None));
    let v = r.ver;
    assert!(r.bot(3, Some(Pick::disc(4, 2))) && r.bot(3, Some(Pick::disc(5, 1))));
    assert_eq!((r.seats[3].as_ref().map(|s| (s.peer.as_str(), s.pick.char)), r.ver), (Some((CPU, 5)), v + 2));
    assert!(!r.set_doubles(false), "four taken");
    assert!(r.bot(3, None) && r.seats[3].is_none());
    r.live.insert("g".into(), vec![Live { char: 7, ..Default::default() }, Live { char: 8, ready: true, ..Default::default() }]);
    assert_eq!((r.live_of(1).map(|l| l.char), r.live_of(2).map(|l| l.char), r.live_of(0)), (Some(7), Some(8), None));
    r.leave("g");
    assert!(r.live.is_empty() && r.set_doubles(false) && !r.set_doubles(false));
    assert_eq!((r.doubles, r.seats.len(), r.seats[0].as_ref().map(|s| s.peer.as_str())), (false, 2, Some("host")));
    assert!(r.set_doubles(true) && r.seats.len() == 4);
    // a guest in singles becomes the host's partner in doubles (seats 0-1 are one team)
    let mut r = room(false);
    assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]) && r.set_doubles(true));
    assert_eq!(r.seats.iter().map(|s| s.as_ref().map(|s| s.peer.as_str())).collect::<Vec<_>>(), [Some("host"), Some("g"), None, None]);
}

/// F9a: the draw ends the lobby's own picks (guests still on its select were left "picking", which held the
/// Standings' line and nobody's line-up); later cup texts leave a match's pickers alone.
#[test]
fn the_draw_ends_lobby_picks() {
    let mut r = room(false);
    r.picking.extend(["g".to_string(), "w".into()]);
    assert!(r.set_cup("drawn".into()) && !r.set_cup("drawn".into()));
    assert!(r.picking.is_empty());
    r.picking.insert("g".into());
    assert!(r.set_cup("a result".into()));
    assert_eq!(r.picking, ["g".to_string()].into(), "mid-cup: the line-up's pickers stay");
}

/// F34: a team-up lobby: doubles, out of a tournament; its run's text clears the lobby's own picks, and singles /
/// doubles or Tournament take it out of team-up mode (its run gone).
#[test]
fn team_up_lobby_and_run() {
    let mut r = room(false);
    assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]));
    assert!(!r.set_run("early".into()), "no run outside team-up mode");
    r.tour = true;
    r.cup = "drawn".into();
    let v = r.ver;
    assert!(r.set_team(TEAM_GAUNTLET) && !r.set_team(TEAM_GAUNTLET));
    assert_eq!((r.team, r.tour, r.cup.as_str(), r.doubles, r.seats.len(), r.ver > v), (TEAM_GAUNTLET, false, "", true, 4, true));
    r.picking.insert("g".into());
    assert!(r.set_run("run".into()) && !r.set_run("run".into()));
    assert!(r.picking.is_empty());
    assert!(r.set_team(TEAM_CHALLENGE));
    assert_eq!((r.team, r.run.as_str(), r.doubles), (TEAM_CHALLENGE, "", true), "the other mode starts with no run");
    assert!(r.set_run("run".into()) && r.leave_team());
    assert_eq!((r.team, r.run.as_str()), (0, ""));
    assert!(!r.leave_team());
    assert!(r.set_team(TEAM_GAUNTLET) && r.set_team(0));
    assert_eq!((r.team, r.doubles, r.seats.len()), (0, false, 2), "off: back to singles when the seats fit");
    let text = serde_json::to_string(&r).unwrap();
    assert!(!text.contains("\"team\"") && !text.contains("\"run\""), "off and empty: not on the wire");
}

/// F9: a Tournament lobby: four seats (doubles-shaped) for the entrants, back to singles when they fit; a match's
/// line-up replaces the seats (its size by singles or doubles) and the people left out watch it.
#[test]
fn tournament_lobby_and_lineup() {
    let mut r = room(false);
    assert!(r.take("host", &[Pick::disc(0, 0)]) && r.take("g", &[Pick::disc(1, 0)]));
    r.names.extend([("host".to_string(), "Ann".to_string()), ("g".into(), "Bo".into()), ("w".into(), "Cy".into())]);
    let v = r.ver;
    assert!(r.set_tour(true) && !r.set_tour(true));
    assert_eq!((r.tour, r.doubles, r.seats.len(), r.ver > v), (true, true, 4, true));
    let seat = |p: &str| Some(Seat { peer: p.into(), pick: Pick::disc(3, 1) });
    assert!(!r.lineup(false, vec![seat("host")]), "singles is two seats");
    r.ready.insert("g".into());
    assert!(r.lineup(false, vec![seat("host"), seat(CPU)]));
    assert_eq!((r.doubles, r.seats.len(), r.ready.len()), (false, 2, 1), "who's back stays back");
    assert_eq!(r.picking, ["host".to_string()].into(), "the host picks its player");
    assert!(r.lineup(false, vec![seat("host"), seat("host")]));
    assert!(r.picking.is_empty(), "two on one machine: neither picks (both drawn)");
    assert!(r.lineup(false, vec![seat("host"), seat(CPU)]));
    assert_eq!(r.watchers(), ["g", "w"]);
    r.cup = "drawn".into();
    assert!(r.set_tour(false) && r.cup.is_empty() && !r.tour);
}

/// B829: the host's Who's playing? text rides on a Tournament lobby only, and goes with it.
#[test]
fn cup_setup_rides_on_a_tournament_lobby() {
    let mut r = Room { seats: vec![None; 2], ..Default::default() };
    assert!(!r.set_setup("names"), "not a tournament");
    assert!(r.set_tour(true) && r.set_setup("names") && !r.set_setup("names"));
    assert!(r.cup.is_empty(), "the lobby stays open to joins");
    assert!(r.set_tour(false) && r.setup.is_empty());
    assert!(r.set_tour(true) && r.set_setup("names") && r.set_team(TEAM_GAUNTLET) && r.setup.is_empty());
}

/// B321: Host chosen while the Online screen's search still runs (its LAN wait alone is 3 s) opens the lobby at
/// once, the search dropped (~1 s).
#[test]
fn host_cuts_a_running_find() {
    let net = Net::start(Online { relay: Relay::Off, ..Default::default() });
    net.send(Cmd::Find);
    std::thread::sleep(Duration::from_millis(200));
    let t = std::time::Instant::now();
    net.send(Cmd::Name("h".into()));
    net.send(Cmd::Host(room(false)));
    let mut found = false;
    while t.elapsed() < LAN_WAIT - Duration::from_millis(500) {
        for e in net.poll() {
            found |= matches!(e, Event::Found(_));
            if let Event::Room(r) = e {
                assert!(!found, "the search ran on");
                assert_eq!(r.names.get("host").map(String::as_str), Some("h"), "the name sent during the search");
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("no lobby in {:?}: Host waited for the search", t.elapsed());
}

/// M204: a code's lookup keeps going through the name, courts and seat sent meanwhile, and one cut short by another
/// command still answers (Join by code spun on "Looking up" for good); a lookup that fails says why, not "none".
#[test]
fn a_cut_peek_still_answers() {
    let net = Net::start(Online { relay: Relay::Off, ..Default::default() });
    net.send(Cmd::Peek("AB23".into()));
    net.send(Cmd::Name("h".into()));
    net.send(Cmd::Courts(Vec::new()));
    net.send(Cmd::Leave);
    let t = std::time::Instant::now();
    while t.elapsed() < Duration::from_secs(PEEK_SECS / 3) {
        for e in net.poll() {
            match e {
                Event::Peeked(c, _) | Event::PeekFailed(c, _) if c == "AB23" => return,
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("the cut lookup never answered");
}

#[test]
fn a_failed_peek_says_why() {
    assert_eq!(peeked("AB23".into(), Err("the DHT didn't answer in 15 s".into())), Event::PeekFailed("AB23".into(), "the DHT didn't answer in 15 s".into()));
    assert_eq!(peeked("AB23".into(), Ok(None)), Event::Peeked("AB23".into(), None));
    assert_eq!(peeked("AB23".into(), Ok(Some(("x".into(), 0)))), Event::Peeked("AB23".into(), None), "a stale record is no lobby");
    // the network not starting: the lookups already asked answer why
    let (tx, mut rx) = amp::unbounded_channel();
    let (ev, heard) = mpsc::channel();
    for c in [Cmd::Name("h".into()), Cmd::Peek("AB23".into())] {
        tx.send(c).unwrap();
    }
    refuse_peeks(&mut rx, &ev, "DHT: down");
    assert_eq!(heard.try_iter().collect::<Vec<_>>(), [Event::PeekFailed("AB23".into(), "DHT: down".into())]);
}

/// B201 over a local connection: a guest's live place reaches the host, the host's computer player and court reach
/// the guest, and Start carries them (~2 s).
#[test]
fn live_places_and_a_hosts_bot_reach_everyone() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        let Event::Me(me) = next(&gev, |e| matches!(e, Event::Me(_))).await else { unreachable!() };
        next(&gev, |e| matches!(e, Event::Room(r) if r.seats[1].as_ref().is_some_and(|s| s.peer == me))).await;
        let l = Live { char: 6, costume: 3, ..Default::default() };
        gcmd.send(Cmd::Live(vec![l.clone()])).unwrap();
        hcmd.send(Cmd::Live(vec![Live { char: 2, ready: true, ..Default::default() }])).unwrap();
        let Event::Room(seen) = next(&hev, |e| matches!(e, Event::Room(r) if r.live.len() == 2)).await else { unreachable!() };
        assert_eq!(seen.live_of(1), Some(&l));
        hcmd.send(Cmd::Bot(2, Some(Pick::disc(9, 4)))).unwrap();
        hcmd.send(Cmd::Bot(1, None)).unwrap();
        hcmd.send(Cmd::Venue(5, 1, 4, 2)).unwrap();
        // M8f8: the host's court mod rides along with its layout court
        let court = crate::mods_online::CourtWire { id: "gag_c01_yamate".into(), name: "Yamate".into(), looks: 5, dir: None };
        hcmd.send(Cmd::CourtMod(Some(court.clone()))).unwrap();
        let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.court == 5 && r.court_mod.is_some())).await else { unreachable!() };
        assert_eq!(seen.seats[2].as_ref().map(|s| (s.human(), s.pick.char, s.pick.costume)), Some((false, 9, 4)));
        assert_eq!(seen.seats[1].as_ref().map(|s| s.peer.as_str()), Some(me.as_str()), "the guest's seat isn't the host's to clear");
        assert_eq!(seen.live_of(0).map(|l| l.char), Some(2));
        gcmd.send(Cmd::Picks(vec![Pick::disc(6, 3)])).unwrap();
        gcmd.send(Cmd::Prepared(true)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 1)).await;
        hcmd.send(Cmd::Start).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        let seats: Vec<_> = r.seats.iter().flatten().map(|s| (s.pick.char, s.pick.costume)).collect();
        assert_eq!(seats[..3], [(0, 0), (6, 3), (9, 4)], "the match has the lobby's picks and the host's computer player");
        assert_eq!((r.court, r.court_mod), (5, Some(court)));
    });
}

/// B215 over a local connection: the host's Start counts down with the guest not ready and the guest's Cancel
/// stops it for both; everyone ready counts down by itself to the start; un-ready during it cancels (~4 s).
#[test]
fn ready_up_countdown() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let started = |ev: &mpsc::Receiver<Event>| ev.try_iter().any(|e| matches!(e, Event::Start(..)));
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick::disc(0, 0)]);
        r.picking.clear();
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await;
        gcmd.send(Cmd::Picks(vec![Pick::disc(1, 0)])).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.picking.is_empty())).await;
        // the host's Start with the guest not ready: a countdown on both; the guest's Cancel stops it for both
        hcmd.send(Cmd::Start).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if r.count > 0)).await;
        gcmd.send(Cmd::Cancel).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if r.count == 0)).await;
        next(&hev, |e| matches!(e, Event::Room(r) if r.count == 0)).await;
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(!started(&gev) && !started(&hev), "started after the guest's cancel");
        // the guest ready: everyone is, the countdown starts by itself; un-ready during it cancels
        gcmd.send(Cmd::Prepared(true)).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if r.count > 0)).await;
        gcmd.send(Cmd::Prepared(false)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.count == 0 && r.ready.is_empty())).await;
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(!started(&gev) && !started(&hev), "started after the guest un-readied");
        // the host's Start with the guest still not ready runs out and starts on both, no countdown in the line-up
        hcmd.send(Cmd::Start).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert!(matches!(next(&hev, |e| matches!(e, Event::Start(..))).await, Event::Start(h, _) if h == r));
        assert_eq!((r.count, r.ready.len(), r.seats[1].as_ref().map(|s| s.pick.char)), (0, 0, Some(1)));
        // back in the lobby (B196): the guest ready makes everyone ready, and that counts down to the start by itself
        let mut back = r.clone();
        back.back_to_lobby(&[]);
        hcmd.send(Cmd::Send(Msg::Lobby(back))).unwrap();
        next(&gev, |e| matches!(e, Event::Match(_, Msg::Lobby(_)))).await;
        gcmd.send(Cmd::Prepared(true)).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if r.count > 0)).await;
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert!(matches!(next(&hev, |e| matches!(e, Event::Start(..))).await, Event::Start(h, _) if h == r));
        assert_eq!((r.count, r.ready.len()), (0, 1));
    });
}

/// M161 over a local connection: with the guest still downloading, the host's Start holds (no countdown) until the
/// download is done, and the hold can be cancelled; a download begun during the countdown holds it again (~3 s).
#[test]
fn downloads_hold_the_start() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let counted = |ev: &mpsc::Receiver<Event>| ev.try_iter().any(|e| matches!(e, Event::Start(..)) || matches!(e, Event::Room(r) if r.count > 0));
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick::disc(0, 0)]);
        r.picking.clear();
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await;
        gcmd.send(Cmd::Picks(vec![Pick::disc(1, 0)])).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.picking.is_empty())).await;
        // the guest downloading: Start holds on both, no countdown; the guest's Cancel drops the hold
        gcmd.send(Cmd::Fetching(Some(40))).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if !r.fetching.is_empty())).await;
        hcmd.send(Cmd::Start).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if r.held && r.count == 0)).await;
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(!counted(&gev) && !counted(&hev), "counted down while the guest was downloading");
        gcmd.send(Cmd::Cancel).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if !r.held)).await;
        gcmd.send(Cmd::Fetching(Some(80))).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.fetching.values().eq([&80]))).await;
        assert!(!counted(&hev), "the cancelled hold counted down");
        // Start again, then the download done: the countdown begins on its own
        hcmd.send(Cmd::Start).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.held)).await;
        gcmd.send(Cmd::Fetching(None)).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if !r.held && r.count > 0)).await;
        // a download begun during the countdown stops it and holds again
        gcmd.send(Cmd::Fetching(Some(0))).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if r.held && r.count == 0)).await;
        gcmd.send(Cmd::Fetching(None)).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert!(!r.held && r.fetching.is_empty());
    });
}

#[test]
fn quickplay_takes_the_busiest_that_fits() {
    let l = |id: &str, taken, seats, time| Listing { id: id.into(), name: String::new(), doubles: seats == 4, court: 0, taken, seats, time, code: String::new(), build: our_build().into(), rules: String::new(), ..Default::default() };
    let list = [l("a", 1, 4, 5), l("b", 2, 4, 1), l("c", 3, 4, 9), l("d", 1, 2, 9)];
    assert_eq!(quick_pick(&list, true, 2).iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
    assert_eq!(quick_pick(&list, true, 1)[0].id, "c");
    assert_eq!(quick_pick(&list, false, 1)[0].id, "d");
}

#[test]
fn find_never_lists_our_own_lobby() {
    let l = |id: &str| Listing { id: id.into(), name: String::new(), doubles: false, court: 0, taken: 1, seats: 2, time: 0, code: String::new(), build: our_build().into(), rules: String::new(), ..Default::default() };
    let ids = |v: Vec<Listing>| v.into_iter().map(|l| l.id).collect::<Vec<_>>();
    assert_eq!(ids(not_mine(vec![l("me"), l("a"), l("b")], Some("me".into()))), ["a", "b"]);
    // B332: Quickplay would otherwise dial itself
    assert!(quick_pick(&not_mine(vec![l("me")], Some("me".into())), false, 1).is_empty());
    assert_eq!(ids(not_mine(vec![l("a")], None)), ["a"]);
}

#[test]
fn listing_signature_binds_the_lobby_number() {
    let key = SecretKey::generate();
    let l = Listing::of(key.public(), &room(false));
    let v = seal(&key, 7, &l);
    assert_eq!(unseal(7, &v), Some(l));
    assert_eq!(unseal(8, &v), None);
    let mut bad = v.clone();
    *bad.last_mut().unwrap() ^= 1;
    assert_eq!(unseal(7, &bad), None);
}

#[test]
fn online_txt_round_trips() {
    let o = Online::parse("name = Court 1\nrelay = own\nrelay_url = https://relay.example.org\n");
    assert_eq!(o.relay, Relay::Own("https://relay.example.org".into()));
    assert_eq!(Online::parse(&o.text()), o);
    assert_eq!(Online::parse("").relay, Relay::N0);
    let o = Online::parse("code_server = https://codes.example.org\n");
    assert!(o.code_server == "https://codes.example.org" && Online::parse(&o.text()) == o);
    let o = Online::parse("private = yes\n");
    assert!(o.private && Online::parse(&o.text()) == o);
}

/// B323: the menu's relay cycle (n0, Off, own once set) and what a typed relay URL may be.
#[test]
fn relay_cycle_and_urls() {
    let mut o = Online::default();
    let mut seen = vec![];
    for _ in 0..3 {
        o.next_relay();
        seen.push(o.relay.clone());
    }
    assert_eq!(seen, [Relay::Off, Relay::N0, Relay::Off]);
    o.set_own("https://relay.example.org/".into());
    assert_eq!(Online::parse(&o.text()), o);
    o.relay = Relay::Off;
    o.next_relay();
    assert_eq!(o.relay, Relay::Own("https://relay.example.org/".into()));
    o.next_relay();
    assert_eq!(o.relay, Relay::N0);
    assert_eq!(relay_url(" HTTPS://Relay.Example.org "), Ok("https://relay.example.org/".into()));
    assert_eq!(relay_url("http://10.0.0.2:3340"), Ok("http://10.0.0.2:3340/".into()));
    for bad in ["", "https://", "relay.example.org", "ftp://relay.example.org", "https://exa mple.org"] {
        assert!(relay_url(bad).is_err(), "{bad}");
    }
}

/// B116: the board slots on a local DHT testnet: two hosts take different slots, keep theirs on republish,
/// and a third node finds both with their codes; a full board lists no more.
#[test]
fn slots_on_a_testnet() {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let net = n0_mainline::Testnet::new(10).await.unwrap();
        let dht = |b: &[String]| Dht::builder().bootstrap(b).build().unwrap();
        let (a, b, c) = (dht(&net.bootstrap), dht(&net.bootstrap), dht(&net.bootstrap));
        let mut r = room(false);
        r.take("host", &[Pick::disc(0, 0)]);
        let listing = |code: &str| Listing { code: code.into(), ..Listing::of(SecretKey::generate().public(), &r) };
        let (la, lb) = (listing("AAAA"), listing("BBBB"));
        let (sa, sb) = (AtomicUsize::new(SLOTS), AtomicUsize::new(SLOTS));
        list_in_slot(&a, &sa, &la).await.unwrap();
        list_in_slot(&b, &sb, &lb).await.unwrap();
        let first = sa.load(Relaxed);
        assert!(first < SLOTS && sb.load(Relaxed) < SLOTS && first != sb.load(Relaxed));
        list_in_slot(&a, &sa, &la).await.unwrap();
        assert_eq!(sa.load(Relaxed), first);
        let (found, why) = find_slots(&c).await;
        assert_eq!(why, None);
        let mut found: Vec<String> = found.into_iter().map(|l| l.code).collect();
        found.sort();
        assert_eq!(found, ["AAAA", "BBBB"]);
        // the rest of the board taken: one more host isn't listed
        let json = serde_json::to_string(&listing("CCCC")).unwrap();
        let free = (0..SLOTS).filter(|&i| i != first && i != sb.load(Relaxed)).map(slot_name).collect::<Vec<_>>();
        n0_future::join_all(free.iter().map(|n| publish(&c, n, &json))).await;
        let full = AtomicUsize::new(SLOTS);
        assert!(list_in_slot(&c, &full, &listing("DDDD")).await.unwrap_err().contains("taken"));
        assert_eq!(full.load(Relaxed), SLOTS);
    });
}

/// B467: a short code that leads nowhere says why: never written, written by a host that stopped (its age), or
/// the code server's refusal or absence; Find's "none" turns into the reason when the slots couldn't be read.
#[test]
fn why_a_code_or_find_came_up_empty() {
    assert!(missed("K7QX", Ok(None)).starts_with("No open lobby has the code K7QX"));
    let stale = missed("K7QX", Ok(Some(unix_micros() - 5 * 60_000_000)));
    assert!(stale.contains("stopped answering 5 minutes ago") && stale.contains("background"), "{stale}");
    assert!(missed("K7QX", Ok(Some(unix_micros() - 100_000_000))).contains("about a minute ago"));
    let busy = missed("K7QX", Err(relay_trouble(Some(429), "")));
    assert!(busy.starts_with("Couldn't look up K7QX: ") && busy.contains("too many"), "{busy}");
    assert!(relay_trouble(None, "Load failed").contains("couldn't reach the code server (relay.pkarr.org: Load failed)"));
    assert!(relay_trouble(Some(502), "").contains("HTTP 502"));
    // Find: a short answer with a reason only fails once every lookup is in and nothing was listed
    let mut f = Finding { left: Default::default(), dht: Default::default(), trouble: Some("x".into()), last: 0, answered: [false, true, true] };
    assert_eq!(f.failed().as_deref(), Some("x"));
    f.last = 1;
    assert_eq!(f.failed(), None);
    f.last = 0;
    // B910: the board still out doesn't hold it up; the slots still out do
    f.left.push(Box::pin(async { (0, vec![], None) }));
    assert_eq!(f.failed().as_deref(), Some("x"));
    f.answered[1] = false;
    assert_eq!(f.failed(), None);
}

/// B910: Find's answer is in once the slots and the LAN's wait have answered; the DHT board's list, slower, is
/// merged into theirs when it comes first and sent after them only when it lists a lobby.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn find_decides_without_the_board() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let (tx, _rx) = mpsc::channel();
        let cx = Ctx { ep: None, dht: Dht::builder().no_bootstrap().build().unwrap(), lan: Lan::default(), ev: tx, name: String::new(), courts: Vec::new(), device: Default::default(), seat: None, relays: false };
        let lobby = Listing { code: "BRD1".into(), ..Listing::of(SecretKey::generate().public(), &room(false)) };
        // `order`: (lookup, its lobbies) in the order they answer
        let run = |order: Vec<(usize, Vec<Listing>)>| {
            let cx = &cx;
            async move {
                let mut f = Finding { left: Default::default(), dht: Default::default(), trouble: None, last: 0, answered: [false; 3] };
                for (k, (i, l)) in order.into_iter().enumerate() {
                    f.left.push(Box::pin(async move {
                        n0_future::time::sleep(Duration::from_millis(20 * k as u64)).await;
                        (i, l, None)
                    }));
                }
                let mut sent = Vec::new();
                while let Some(l) = f.next_find(cx).await {
                    sent.push(l.iter().map(|l| l.code.clone()).collect::<Vec<_>>());
                }
                sent
            }
        };
        let none: Vec<String> = vec![];
        // the board last and empty: two answers, the second says none found; nothing after
        assert_eq!(run(vec![(1, vec![]), (2, vec![]), (0, vec![])]).await, [none.clone(), none.clone()]);
        // the board last with a lobby: one more answer after the two
        assert_eq!(run(vec![(2, vec![]), (1, vec![]), (0, vec![lobby.clone()])]).await, [none.clone(), none.clone(), vec!["BRD1".to_string()]]);
        // the board first: held back, its lobby in the quick lookups' answers
        assert_eq!(run(vec![(0, vec![lobby.clone()]), (1, vec![]), (2, vec![])]).await, [vec!["BRD1".to_string()], vec!["BRD1".to_string()]]);
        assert_eq!(FINDS, 2);
    });
}

/// B116: a listing through the pkarr relay, as the browser reads and writes the board (a test name, not a real
/// slot: no fake lobby on the live board). Needs the internet: `tools/check.sh -p hst slot_through_the_pkarr_relay -- --ignored`.
#[test]
#[ignore]
fn slot_through_the_pkarr_relay() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let mut r = room(true);
        r.name = "🎾".repeat(24);
        r.take("host", &[Pick::disc(0, 0)]);
        let l = Listing { code: "TEST".into(), ..Listing::of(SecretKey::generate().public(), &r) };
        let name = format!("t{}", crate::unix_secs() % 1_000_000_000);
        relay_put(&name, &serde_json::to_string(&l).unwrap()).await.unwrap();
        let (t, seq) = relay_get(&name).await.unwrap().expect("read back");
        assert!(fresh(seq));
        assert_eq!(serde_json::from_str::<Listing>(&t).unwrap(), l);
        // B467: a name nobody wrote is "none", not a failure, and 12 reads at once (over the relay's 10) still
        // all answer (each refusal waits and asks again; 15 at once left one refused after 8 tries now and then)
        let reads = (0..12).map(|i| relay_get(if i == 0 { "tnobody" } else { &name }));
        let all = n0_future::join_all(reads).await;
        assert_eq!(all[0], Ok(None));
        assert!(all[1..].iter().all(|r| matches!(r, Ok(Some(_)))), "{all:?}");
    });
}

/// The lobby list on a local DHT testnet: a host's announce + listing, found and verified.
#[test]
fn find_on_a_testnet() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let net = n0_mainline::Testnet::new(10).await.unwrap();
        let dht = |b: &[String]| Dht::builder().bootstrap(b).build().unwrap();
        let (a, b) = (dht(&net.bootstrap), dht(&net.bootstrap));
        let ep = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
        let cx = Ctx { ep: Some(ep), dht: a, lan: Lan::default(), ev: mpsc::channel().0, name: String::new(), courts: Vec::new(), device: Default::default(), seat: None, relays: false };
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        announce(&cx, 4242, &r).await;
        let list = find(&b).await;
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].id.clone(), list[0].taken, list[0].seats), (cx.ep.as_ref().unwrap().id().to_string(), 1, 4));
    });
}

/// B213 on a local DHT testnet, through the host task: a private lobby isn't in Find but joins by code; Public
/// lists it on the next refresh, Private again takes it off (shown full) (~3 s).
#[test]
fn private_lobby_joins_by_code_only() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let net = n0_mainline::Testnet::new(10).await.unwrap();
        let dht = |b: &[String]| Dht::builder().bootstrap(b).build().unwrap();
        let finder = dht(&net.bootstrap);
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: dht(&net.bootstrap), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let id = hcx.ep.as_ref().unwrap().id().to_string();
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (_gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        r.private = true;
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let code = loop {
            if let Ok(Event::Code(c)) = hev.recv_timeout(Duration::from_secs(5)) {
                break c;
            }
        };
        // listed or not, waiting up to 5 s for it to settle
        let listed = |want: bool| {
            let (finder, id) = (finder.clone(), id.clone());
            async move {
                for _ in 0..10 {
                    if find(&finder).await.iter().any(|l| l.id == id) == want {
                        return true;
                    }
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
                false
            }
        };
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(find(&finder).await.iter().all(|l| l.id != id), "a private lobby is in Find");
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        let mut joined = false;
        for _ in 0..250 {
            tokio::time::sleep(Duration::from_millis(20)).await;
            if gev.try_iter().any(|e| matches!(e, Event::Room(r) if r.private && r.open() == 2)) {
                joined = true;
                break;
            }
        }
        assert!(joined, "the code didn't join the private lobby");
        hcmd.send(Cmd::Private(false)).unwrap();
        assert!(listed(true).await, "Public didn't list it");
        hcmd.send(Cmd::Private(true)).unwrap();
        assert!(listed(false).await, "Private again didn't take it off");
    });
}

#[test]
fn lan_listing_fits_mdns() {
    let mut r = room(true);
    // the longest name: 24 four-byte characters
    r.name = "🎾".repeat(24);
    r.take("host", &[Pick::disc(0, 0)]);
    let id = SecretKey::generate().public();
    // M22: with a long build id (a pre-release's version, a dirty build's commit)
    let data = lan_data(&Listing { build: "10.10.10-rc.10 2e28939+".into(), ..Listing::of(id, &r) }).expect("fits in 245 bytes");
    let l = lan_listing(id, Some(&data)).unwrap();
    assert_eq!((l.id, l.name, l.taken, l.seats), (id.to_string(), r.name, 1, 4));
    assert_eq!(lan_listing(id, Some(&"other app".parse().unwrap())), None);
}

/// M203: a listing carries its taken seats' faces (none for a seat still picking, a Random draw or a mod
/// character) and how many different mods the lobby plays with; on mDNS it drops the faces when they don't fit.
#[test]
fn a_listing_has_faces_and_mods() {
    let wire = |id: &str| {
        Some(Box::new(crate::mods_online::Wire {
            id: id.into(), name: "X".into(), donor: 5, hand: 1.0, base: 5, overrides: vec![], ai_row: 5,
            names: vec![], parent: vec![], rest: vec![], looks: 1, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
        }))
    };
    let seat = |peer: &str, pick: Pick| Some(Seat { peer: peer.into(), pick });
    let mut r = room(true);
    r.seats = vec![seat("host", Pick::disc(3, 0)), seat("g1", Pick::disc(5, 0)), seat("g1", Pick { random: true, ..Pick::disc(1, 0) }), seat("g2", Pick { r#mod: wire("m1"), ..Pick::disc(2, 0) })];
    r.picking.insert("g1".into());
    let id = SecretKey::generate().public();
    let l = Listing::of(id, &r);
    assert_eq!((l.taken, l.faces.clone()), (4, vec![3, NO_FACE, NO_FACE, NO_FACE]));
    r.picking.clear();
    assert_eq!(Listing::of(id, &r).faces, vec![3, 5, NO_FACE, NO_FACE]);
    assert_eq!(l.mods, 1);
    r.umpire_mod = Some(("u1".into(), "U".into()));
    r.seats[0].as_mut().unwrap().pick.r#mod = wire("m1");
    assert_eq!(Listing::of(id, &r).mods, 2, "the same mod twice counts once");
    // a vanilla lobby's listing is as it was on the wire
    let plain = Listing::of(id, &room(false));
    let json = serde_json::to_string(&plain).unwrap();
    assert!(!json.contains("\"f\"") && !json.contains("\"m\""), "{json}");
    // the longest name with every face: mDNS keeps the lobby, without its faces
    r.name = "🎾".repeat(24);
    let data = lan_data(&Listing { build: "10.10.10-rc.10 2e28939+".into(), ..Listing::of(id, &r) }).expect("fits without its faces");
    let back = lan_listing(id, Some(&data)).unwrap();
    assert_eq!((back.taken, back.mods), (4, 2));
    let short = lan_listing(id, Some(&lan_data(&Listing { name: "Kai".into(), ..Listing::of(id, &r) }).unwrap())).unwrap();
    assert_eq!(short.faces.len(), 4, "a short one keeps them");
}

/// M206: a listing carries the lobby's set length (its sets choice and games), on mDNS too: the longest name and
/// build keep it once the faces are dropped; one that can't keep it still lists the lobby.
#[test]
fn a_listing_has_its_set_length() {
    let id = SecretKey::generate().public();
    let mut r = room(true);
    (r.sets, r.games) = (1, 6);
    r.name = "🎾".repeat(24);
    for k in 0..4 {
        r.take(&format!("p{k}"), &[Pick::disc(k, 0)]);
    }
    let l = Listing { build: "10.10.10-rc.10 2e28939+".into(), ..Listing::of(id, &r) };
    assert_eq!((l.sets, l.games), (1, 6));
    let back = lan_listing(id, Some(&lan_data(&Listing { mods: 9, ..l.clone() }).expect("fits"))).unwrap();
    assert_eq!((back.sets, back.games), (1, 6), "the longest name and build keep it");
    for n in 0..=60 {
        let back = lan_listing(id, Some(&lan_data(&Listing { build: "x".repeat(n), ..l.clone() }).expect("listed"))).unwrap();
        assert!(back.faces.is_empty() || back.games == 6, "the faces go first ({n})");
    }
    let short = lan_listing(id, Some(&lan_data(&Listing { name: "Kai".into(), ..l.clone() }).unwrap())).unwrap();
    assert_eq!((short.sets, short.games, short.faces.len()), (1, 6, 4));
    let long = Listing { build: "x".repeat(60), ..l };
    let back = lan_listing(id, Some(&lan_data(&long).expect("still listed"))).unwrap();
    assert_eq!((back.sets, back.games), (0, 0), "no room: no length");
    // a listing from a build before it says no length
    let old: Listing = serde_json::from_str(r#"{"id":"","name":"a","doubles":false,"court":0,"taken":1,"seats":2,"time":0}"#).unwrap();
    assert_eq!((old.sets, old.games), (0, 0));
}

/// B536: mDNS that can't bind (an iPhone app without the multicast entitlement) leaves the endpoint up, with
/// no LAN list, instead of failing it; one that builds is kept.
#[test]
fn no_mdns_still_goes_online() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let (ep, m) = endpoint(&Relay::Off).await.unwrap();
        assert!(m.is_some(), "mDNS binds here");
        assert!(with_mdns(&ep, Err("Cannot bind to IPv4 or IPv6".into())).is_none());
        assert!(lan_list(&watch_lan(None)).is_empty());
        let built = MdnsAddressLookup::builder().service_name(MDNS).build(ep.id()).map_err(|e| e.to_string());
        assert!(with_mdns(&ep, built).is_some());
        ep.close().await;
    });
}

/// LAN play with relays off and no DHT: a host's lobby heard by mDNS, then joined by bare ID (mDNS lookup) and
/// by its code (whose direct addresses need no lookup at all).
/// B733: a guest on the LAN reaches the host directly; one with no direct UDP (`HST_RELAY_ONLY`'s setting) goes
/// through the relay, and the lobby says which.
#[test]
fn path_kind_reported() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (map, url, _relay) = iroh::test_utils::run_relay_server().await.unwrap();
        let insecure = || iroh::tls::CaTlsConfig::insecure_skip_verify();
        let builder = || Endpoint::builder(presets::Minimal).alpns(vec![ALPN.to_vec()]).relay_mode(RelayMode::Custom(map.clone())).ca_tls_config(insecure());
        let host = builder().bind().await.unwrap();
        let accept = tokio::spawn({
            let host = host.clone();
            async move {
                for _ in 0..2 {
                    let c = host.accept().await.unwrap().await.unwrap();
                    tokio::spawn(async move { c.closed().await });
                }
            }
        });
        // waits for the selected path to show up (iroh picks it right after the handshake)
        async fn path(c: &Connection) -> Option<PathKind> {
            let t = tokio::time::Instant::now();
            while Conn::Quic(c.clone()).path_kind().is_none() && t.elapsed() < Duration::from_secs(5) {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Conn::Quic(c.clone()).path_kind()
        }
        let lan = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
        let t = tokio::time::Instant::now();
        while host.addr().ip_addrs().next().is_none() && t.elapsed() < Duration::from_secs(5) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let addrs = EndpointAddr::from_parts(host.id(), host.addr().ip_addrs().map(|a| iroh::TransportAddr::Ip(*a)));
        let c = lan.connect(addrs, ALPN).await.unwrap();
        assert_eq!(path(&c).await, Some(PathKind::Direct));
        c.close(0u32.into(), b"");
        let relayed = builder().clear_ip_transports().bind().await.unwrap();
        let via = EndpointAddr::from_parts(host.id(), [iroh::TransportAddr::Relay(url.clone())]);
        let c = tokio::time::timeout(Duration::from_secs(20), relayed.connect(via, ALPN)).await.expect("relay connect timed out").unwrap();
        assert_eq!(path(&c).await, Some(PathKind::Relayed));
        // the lobby's room carries it beside the ping, and a room from an older build (no paths) still reads
        let mut r = room(false);
        r.path.insert("guest".into(), PathKind::Relayed);
        let back: Room = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back.path.get("guest"), Some(&PathKind::Relayed));
        assert!(!serde_json::to_string(&room(false)).unwrap().contains("path"));
        c.close(0u32.into(), b"");
        accept.abort();
    });
}

#[test]
fn lan_lobby_by_mdns() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let (host, _) = endpoint(&Relay::Off).await.unwrap();
        let (host2, _) = endpoint(&Relay::Off).await.unwrap();
        let (guest, _) = endpoint(&Relay::Off).await.unwrap();
        // its own mDNS service: mDNS answers only ~2 peers a cycle across a whole service, so among the dozens of
        // endpoints that parallel test runs put under `MDNS` these two took over 15 s to be heard
        let service = format!("{MDNS}{}", data_encoding::HEXLOWER.encode(&SecretKey::generate().public().as_bytes()[..4]));
        let own = |ep: &Endpoint| with_mdns(ep, MdnsAddressLookup::builder().service_name(&service).build(ep.id()).map_err(|e| e.to_string()));
        let (_hm, _hm2) = (own(&host), own(&host2));
        let lan = watch_lan(own(&guest));
        let mut r = room(false);
        r.take("host", &[Pick::disc(0, 0)]);
        host.set_user_data_for_address_lookup(lan_data(&Listing::of(host.id(), &r)));
        // B195: a doubles lobby beside it; Find lists both
        let mut r2 = room(true);
        r2.take("host", &[Pick::disc(0, 0)]);
        host2.set_user_data_for_address_lookup(lan_data(&Listing::of(host2.id(), &r2)));
        let t = tokio::time::Instant::now();
        // (only these hosts': other tests' hosts are on the LAN too)
        let ids = [host.id().to_string(), host2.id().to_string()];
        let mine = || lan_list(&lan).into_iter().filter(|l| ids.contains(&l.id)).collect::<Vec<_>>();
        while mine().len() < 2 && t.elapsed() < Duration::from_secs(15) {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let mut list = mine();
        list.sort_by_key(|l| l.doubles);
        assert_eq!(list.len(), 2, "no LAN listings in 15 s (is multicast blocked?)");
        assert_eq!((list[0].id.clone(), list[0].doubles, list[0].open()), (host.id().to_string(), false, 1));
        assert_eq!((list[1].id.clone(), list[1].doubles, list[1].open()), (host2.id().to_string(), true, 3));
        let accept = tokio::spawn({
            let host = host.clone();
            async move {
                for _ in 0..2 {
                    let c = host.accept().await.unwrap().await.unwrap();
                    tokio::spawn(async move { c.closed().await });
                }
            }
        });
        // by ID: the address from mDNS
        let c = guest.connect(list[0].id.parse::<EndpointId>().unwrap(), ALPN).await.unwrap();
        c.close(0u32.into(), b"");
        // by code: the ticket carries the LAN addresses
        let ticket = EndpointTicket::new(host.addr());
        assert!(host.addr().ip_addrs().next().is_some(), "no direct address in the code");
        // (an endpoint with no address lookup at all)
        let fresh = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
        let c = fresh.connect(EndpointAddr::from(ticket), ALPN).await.unwrap();
        c.close(0u32.into(), b"");
        accept.await.unwrap();
        // stopped hosting: off the list once its record updates
        host.set_user_data_for_address_lookup(None);
    });
}

/// B275 on loopback: a mod pick this game can't play is a message, not a dropped guest. A host's (an older
/// build's) bad COM pick: the guest stays seated with a status; a guest's bad pick: the host says so to both.
#[test]
fn a_refused_mod_pick_keeps_the_guest() {
    let bad = crate::mods_online::Wire {
        id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![("nope".into(), "1".into())], ai_row: 3,
        names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: 1, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
    };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(3, 0), Pick { r#mod: Some(Box::new(bad.clone())), ..Pick::disc(3, 0) }]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    assert!(!matches!(e, Event::Failed(_)), "{e:?}");
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        let Event::Status(s) = next(&gev, |e| matches!(e, Event::Status(s) if s.contains("can't play"))).await else { unreachable!() };
        assert!(s.contains("nope"), "{s}");
        next(&gev, |e| matches!(e, Event::Room(_))).await;
        gcmd.send(Cmd::Picks(vec![Pick { r#mod: Some(Box::new(bad)), ..Pick::disc(1, 0) }])).unwrap();
        next(&hev, |e| matches!(e, Event::Status(s) if s.contains("pick was refused"))).await;
        next(&gev, |e| matches!(e, Event::Chat { text, .. } if text.starts_with("Your pick was refused"))).await;
    });
}

/// B551 on loopback, singles: a guest leaves and joins again (seated, not "not enough open seats"); a guest back on
/// a new connection while the host still has its old one (its leave never arrived) is seated too, on its old
/// seat, and that old connection's end later doesn't free it.
#[test]
fn a_guest_who_left_joins_again() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let dht = || Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap();
        let cx = |ep: &Endpoint| {
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep.clone()), dht: dht(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        let ((hep, _), (gep, _)) = (endpoint(&Relay::Off).await.unwrap(), endpoint(&Relay::Off).await.unwrap());
        let (hcx, hev) = cx(&hep);
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick::disc(3, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    assert!(!matches!(e, Event::Failed(_)), "{e:?}");
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        let me = gep.id().to_string();
        let seated = |e: &Event| matches!(e, Event::Room(r) if r.seats[1].as_ref().is_some_and(|s| s.peer == me));
        // each join from the same machine (endpoint), on its own connection
        let joins = |pick: usize| {
            let (gcx, gev) = cx(&gep);
            let (gcmd, mut grx) = amp::unbounded_channel();
            let code = code.clone();
            tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(pick, 0)], &mut grx).await });
            (gcmd, gev)
        };
        // join, leave, join again
        let (g1, e1) = joins(1);
        next(&e1, seated).await;
        next(&hev, seated).await;
        g1.send(Cmd::Leave).unwrap();
        next(&hev, |e| matches!(e, Event::Status(s) if s.ends_with("left."))).await;
        let (g2, e2) = joins(2);
        next(&e2, seated).await;
        // back on a third connection, the second's leave unseen: seated on the same seat with its new pick
        let (_g3, e3) = joins(4);
        let back = |e: &Event| matches!(e, Event::Room(r) if r.seats[1].as_ref().is_some_and(|s| s.peer == me && s.pick.char == 4));
        next(&e3, back).await;
        next(&hev, back).await;
        // the second connection closed by the host (its join over: the Leave goes nowhere) frees nothing
        let _ = g2.send(Cmd::Leave);
        tokio::time::sleep(Duration::from_millis(500)).await;
        while let Ok(e) = hev.try_recv() {
            assert!(!matches!(&e, Event::Status(s) if s.ends_with("left.")), "{e:?}");
            assert!(!matches!(&e, Event::Room(r) if r.seats[1].is_none()), "{e:?}");
        }
    });
}

/// B795: Quickplay for singles reaches a lobby whose listing still said singles, but its host has since made it
/// doubles: the joiner leaves before taking a seat (Quickplay goes on to the next lobby or hosts). Asking for
/// doubles, the same lobby takes it.
#[test]
fn online_singles_quickplay_leaves_a_lobby_gone_doubles() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        let (hcx, hev) = cx().await;
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(3, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let code = loop {
            if let Ok(Event::Code(c)) = hev.try_recv() {
                break c;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        let try_in = |quick: bool| {
            let code = code.clone();
            let cx = cx();
            async move {
                let (gcx, gev) = cx.await;
                let join = tokio::spawn(async move {
                    let (_gcmd, mut grx) = amp::unbounded_channel();
                    let xp = std::sync::Arc::new(Crossplay::default());
                    join_in(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &Handshake::here(), &xp, Some(quick)).await
                });
                // the lobby shown, or the join over (false: left without a seat)
                let t = tokio::time::Instant::now();
                loop {
                    if std::iter::from_fn(|| gev.try_recv().ok()).any(|e| matches!(e, Event::Room(_))) {
                        join.abort();
                        break Some(true);
                    }
                    if join.is_finished() {
                        break Some(join.await.unwrap());
                    }
                    assert!(t.elapsed() < Duration::from_secs(8), "the join neither showed the lobby nor ended");
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
            }
        };
        assert_eq!(try_in(false).await, Some(false), "singles Quickplay showed or stayed in a doubles lobby");
        assert_eq!(try_in(true).await, Some(true), "doubles Quickplay didn't take the doubles lobby's seat");
    });
}

/// M22: a guest of another build is refused at its Hello, saying both builds, before any seat; Find greys out
/// such a host's lobby and Quickplay passes it by. M142: so is one on another disc.
#[test]
fn another_build_is_refused_at_the_door() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let (_gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick::disc(3, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let code = loop {
            if let Ok(Event::Code(c)) = hev.try_recv() {
                break c;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        };
        let code2 = code.clone();
        let seated = tokio::spawn(async move { join_as(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &Handshake { build: "0.0.0 1a2b3c4".into(), pack: None, tables: None, sim: None, manifest: None }).await });
        let why = loop {
            match gev.try_recv() {
                Ok(Event::Failed(w)) => break w,
                Ok(Event::Room(_)) => panic!("seated in another build's lobby"),
                _ => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        };
        assert!(why.starts_with("Refused: a different version"), "{why}");
        assert!(why.contains(&format!("host {}, you 0.0.0 1a2b3c4", our_build())) && why.contains("Update"), "{why}");
        assert!(!seated.await.unwrap(), "never seated");
        // M142: the same build on another imported disc is refused too (this process's disc is the host's; a
        // guest from an ISO, as every other test's, still passes it)
        crate::handshake::set_pack(Some(1));
        let (gcx, gev) = cx().await;
        let (_gcmd, mut grx) = amp::unbounded_channel();
        let code = code2;
        let other = Handshake { build: our_build().into(), pack: Some(2), tables: None, sim: None, manifest: None };
        let seated = tokio::spawn(async move { join_as(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &other).await });
        let why = loop {
            match gev.try_recv() {
                Ok(Event::Failed(w)) => break w,
                Ok(Event::Room(_)) => panic!("seated with another disc"),
                _ => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        };
        assert!(why.starts_with("Refused: your imported disc (0000000000000002) isn't the same as the host's (0000000000000001)"), "{why}");
        assert!(!seated.await.unwrap(), "never seated");
    });
    let l = |build: &str| Listing { id: build.into(), name: String::new(), doubles: false, court: 0, taken: 1, seats: 2, time: 0, code: String::new(), build: build.into(), rules: String::new(), ..Default::default() };
    let (ours, other, old) = (l(our_build()), l("0.0.0 1a2b3c4"), l(""));
    assert!(ours.same_build() && !other.same_build() && !old.same_build());
    assert_eq!(quick_pick(&[other, old, ours], false, 1).iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), [our_build()]);
    // a listing from before M22 has no build: read as another build's
    let before: Listing = serde_json::from_str(r#"{"id":"x","name":"","doubles":false,"court":0,"taken":1,"seats":2,"time":0}"#).unwrap();
    assert!(!before.same_build());
}

/// M178: a guest on the Japanese disc playing a US host's match (crossplay) drops out and a new process for it
/// (its disc as itself again) rejoins: the host sends its data with the Start, and the rejoiner holds the Start
/// until that data is laid over its disc and checked; what the host sent behind the Start (its state) follows it.
#[test]
fn a_crossplay_guest_rejoins_on_the_hosts_data() {
    use hst_data::{crossplay, digest, iso::Iso};
    let jp = hst_data::fixture::path("fixtures/discs/SCPS-15113.iso");
    if !hst_data::fixture::has_iso() || !jp.exists() {
        // the Japanese disc isn't the user's: skipped even under HST_REQUIRE_DISC
        return eprintln!("skipped: no ISO or fixtures/discs/SCPS-15113.iso");
    }
    // this process's disc (the host's, and the guests', with the host's data over it) under a path of its own,
    // so the overlay goes over it and no other test's
    let dir = std::env::temp_dir().join(format!("hst-m178-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let link = dir.join("disc.iso");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(std::fs::canonicalize(hst_data::fixture::path(hst_data::fixture::ISO)).unwrap(), &link).unwrap();
    crate::handshake::set_disc_path(&link.to_string_lossy());
    let mut iso = Iso::open_own(&jp).unwrap();
    let (sim, manifest) = digest::survey(|f| iso.read_unlogged(f).ok()).unwrap();
    let here = Handshake::here();
    assert_ne!(here.sim, Some(sim), "the two discs play alike");
    let japan = Handshake { build: our_build().into(), pack: None, tables: Some(crate::handshake::tables()), sim: Some(sim), manifest: Some(manifest) };
    assert!(japan.check(&here).is_ok() && japan.needs_data(&here));
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = |seat: Option<u8>| {
            let bootstrap = testnet.bootstrap.clone();
            async move {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let id = ep.id().to_string();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat, relays: false }, rx, id)
            }
        };
        /// The events up to the first `want` gives true for (that one last); a Failed fails the test.
        async fn until(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Vec<Event> {
            let mut seen = Vec::new();
            for _ in 0..3000 {
                while let Ok(e) = ev.try_recv() {
                    assert!(!matches!(e, Event::Failed(_)), "{e:?}");
                    let done = want(&e);
                    seen.push(e);
                    if done {
                        return seen;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out, after {seen:?}")
        }
        let data_here = |e: &Event| matches!(e, Event::Status(s) if s.starts_with("The host's game data is here"));
        let (hcx, hev, _) = cx(None).await;
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick::disc(3, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = until(&hev, |e| matches!(e, Event::Code(_))).await.pop().unwrap() else { unreachable!() };
        // the first guest: the host's data in the lobby, then the match
        let (gcx, gev, g1) = cx(None).await;
        let (gcmd, mut grx) = amp::unbounded_channel();
        let (c, hand) = (code.clone(), japan.clone());
        tokio::spawn(async move { join_as(&gcx, &c, vec![Pick::disc(1, 0)], &mut grx, &hand).await });
        until(&gev, data_here).await;
        gcmd.send(Cmd::Prepared(true)).unwrap();
        until(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 1 && r.fetching.is_empty())).await;
        hcmd.send(Cmd::Start).unwrap();
        until(&hev, |e| matches!(e, Event::Start(..))).await;
        until(&gev, |e| matches!(e, Event::Start(..))).await;
        // it drops out; the new process's disc plays as itself
        hcmd.send(Cmd::Send(Msg::Away { who: vec![g1.clone()], left: 60, ask: false })).unwrap();
        assert!(crossplay::remove(&link));
        // the rejoiner: the host's data first, then the Start, then the state the host sends right behind it
        let (rcx, rev, g2) = cx(Some(1)).await;
        let (_rcmd, mut rrx) = amp::unbounded_channel();
        let hand = japan.clone();
        tokio::spawn(async move { join_as(&rcx, &code, vec![Pick::disc(1, 0)], &mut rrx, &hand).await });
        let back = until(&hev, |e| matches!(e, Event::Match(_, Msg::Rejoined { .. }))).await.pop().unwrap();
        assert!(matches!(&back, Event::Match(_, Msg::Rejoined { old, new, .. }) if *old == g1 && *new == g2), "{back:?}");
        hcmd.send(Cmd::Send(Msg::State { tick: 7, data: vec![1, 2, 3], last: true })).unwrap();
        let seen = until(&rev, |e| matches!(e, Event::Start(..))).await;
        assert!(crossplay::installed(&link), "started before the host's data was laid over the disc");
        let Some(Event::Start(r, me)) = seen.last() else { unreachable!() };
        assert!(r.rejoin && *me == g2 && r.seats[1].as_ref().is_some_and(|s| s.peer == g2), "{r:?}");
        assert!(seen.iter().any(|e| matches!(e, Event::Status(s) if s.starts_with("Getting the host's game data"))), "never held: {seen:?}");
        assert!(seen.iter().any(data_here), "{seen:?}");
        until(&rev, |e| matches!(e, Event::Match(_, Msg::State { tick: 7, .. }))).await;
        hcmd.send(Cmd::Leave).unwrap();
    });
    crossplay::remove(&link); // T24: as above
    let _ = std::fs::remove_file(&link);
    let _ = std::fs::remove_dir(&dir);
}

/// B549 on loopback: a host with the relays on whose code never goes out (here: no home relay, ever) isn't
/// joinable by the code, but a guest who reaches it anyway (its ticket, the board, the LAN) makes it so.
#[test]
fn a_joined_guest_makes_a_stuck_host_joinable() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = |relays| {
            let bootstrap = testnet.bootstrap.clone();
            async move {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays }, rx)
            }
        };
        let ((hcx, hev), (gcx, gev)) = (cx(true).await, cx(false).await);
        // B909: only a host whose code waits for a relay (a browser's) is stuck so
        thread::warm::RELAY_FIRST.lock().unwrap().push(hcx.ep.as_ref().unwrap().id());
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let (_gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick::disc(3, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let mut joinable = false;
        let code = loop {
            match hev.try_recv() {
                Ok(Event::Code(c)) => break c,
                Ok(Event::Joinable) => joinable = true,
                _ => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        };
        // (stuck: no relay, so neither a code nor a failed one says Joinable)
        tokio::time::sleep(Duration::from_millis(500)).await;
        joinable |= std::iter::from_fn(|| hev.try_recv().ok()).any(|e| matches!(e, Event::Joinable));
        assert!(!joinable, "joinable with no code out and nobody in");
        tokio::spawn(async move { join_as(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx, &Handshake::here()).await });
        let t = tokio::time::Instant::now();
        while !matches!(gev.try_recv(), Ok(Event::Room(_))) {
            assert!(t.elapsed() < Duration::from_secs(10), "the guest never got in");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        joinable = std::iter::from_fn(|| hev.try_recv().ok()).any(|e| matches!(e, Event::Joinable));
        assert!(joinable, "still connecting with a guest in the lobby");
    });
}

/// M2i on loopback: the host brings a mod (and a court mod); the guest sees its wire, asks for its looks and gets
/// the folder's pack; the match waits until both have said they're settled for this line-up.
#[test]
fn mod_looks_peer_to_peer_and_the_ready_gate() {
    let dir = std::env::temp_dir().join(format!("hst-m2i-net-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("mod.json"), "{}").unwrap();
    let pack = crate::mods_online::pack(&dir).unwrap();
    let h = crate::mods_online::hash(&pack);
    let court_dir = dir.with_extension("court");
    std::fs::create_dir_all(&court_dir).unwrap();
    std::fs::write(court_dir.join("mod.json"), r#"{"kind": "court"}"#).unwrap();
    let court_pack = crate::mods_online::pack(&court_dir).unwrap();
    let hc = crate::mods_online::hash(&court_pack);
    let wire = crate::mods_online::Wire {
        id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![], ai_row: 3,
        names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: h, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: Some(dir.clone()),
    };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick { r#mod: Some(Box::new(wire.clone())), ..Pick::disc(3, 0) }]);
        r.court_mod = Some(crate::mods_online::CourtWire { id: "c".into(), name: "C".into(), looks: hc, dir: Some(court_dir.clone()) });
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        // the next event `want` matches (30 s at most: the DHT testnet is slow under parallel load)
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await else { unreachable!() };
        let (_, w) = seen.mods().next().expect("the mod's wire");
        assert_eq!((w.looks, w.dir.is_none(), &w.names), (h, true, &wire.names));
        gcmd.send(Cmd::Want(h)).unwrap();
        // B537: how far it is, the whole of it last, then the pack
        let n = pack.len() as u64;
        assert_eq!(next(&gev, |e| matches!(e, Event::Progress(_, got, _) if got > &0)).await, Event::Progress(h, n, n));
        assert_eq!(next(&gev, |e| matches!(e, Event::Pack(..))).await, Event::Pack(h, pack));
        // the host's court mod, the same way
        assert_eq!(seen.court_mod.as_ref().map(|c| (c.looks, c.dir.is_none())), Some((hc, true)));
        gcmd.send(Cmd::Want(hc)).unwrap();
        assert_eq!(next(&gev, |e| matches!(e, Event::Pack(..))).await, Event::Pack(hc, court_pack));
        // M122: how far the guest's download is reaches everyone (the host's own too), and its end clears it
        gcmd.send(Cmd::Fetching(Some(40))).unwrap();
        let fetching = |pcts: &'static [u8]| move |e: &Event| matches!(e, Event::Room(r) if r.fetching.values().copied().eq(pcts.iter().copied()));
        next(&hev, fetching(&[40])).await;
        next(&gev, fetching(&[40])).await;
        hcmd.send(Cmd::Fetching(Some(5))).unwrap();
        let Event::Room(both) = next(&gev, |e| matches!(e, Event::Room(r) if r.fetching.len() == 2)).await else { unreachable!() };
        assert_eq!(both.fetching.get("host"), Some(&5));
        gcmd.send(Cmd::Fetching(None)).unwrap();
        hcmd.send(Cmd::Fetching(None)).unwrap();
        next(&gev, fetching(&[])).await;
        // ready and started, but the mods aren't settled yet
        gcmd.send(Cmd::Prepared(true)).unwrap();
        hcmd.send(Cmd::Start).unwrap();
        // the guest settled, the host not yet: no start
        gcmd.send(Cmd::Ready(seen.ver)).unwrap();
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(gev.try_iter().all(|e| !matches!(e, Event::Start(..))), "started before everyone was ready");
        hcmd.send(Cmd::Ready(seen.ver)).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert_eq!(r.seats[0].as_ref().unwrap().pick.r#mod.as_ref().unwrap().looks, h);
    });
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&court_dir);
}

/// B281 on loopback: the guest hasn't chosen about the host's mod; Start shows them deciding with the wait
/// counting down, and at its end the stand-ins: the guest settles and the match starts.
#[test]
fn start_waits_for_a_mod_choice_then_gives_stand_ins() {
    DECIDE_MS.store(2000, std::sync::atomic::Ordering::Relaxed);
    let wire = crate::mods_online::Wire {
        id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![], ai_row: 3,
        names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: 9, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
    };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick { r#mod: Some(Box::new(wire)), ..Pick::disc(3, 0) }]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await else { unreachable!() };
        let guest = seen.seats[1].as_ref().unwrap().peer.clone();
        gcmd.send(Cmd::Deciding(true)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.deciding.contains(&guest))).await;
        hcmd.send(Cmd::Ready(seen.ver)).unwrap();
        hcmd.send(Cmd::Start).unwrap();
        // the countdown, then the wait shown to the guest; no start meanwhile
        next(&gev, |e| matches!(e, Event::Room(r) if r.wait > 0 && !r.stand_in)).await;
        let Event::Room(over) = next(&gev, |e| matches!(e, Event::Room(r) if r.stand_in) || matches!(e, Event::Start(..))).await else {
            panic!("started before the wait was over")
        };
        assert_eq!(over.wait, 0);
        // the guest takes the stand-in (the menu's `settle`) and says so
        gcmd.send(Cmd::Deciding(false)).unwrap();
        gcmd.send(Cmd::Ready(over.ver)).unwrap();
        next(&gev, |e| matches!(e, Event::Start(..))).await;
    });
}

/// B216 on loopback: the host's computer player on a mod (in costume 2): the guest sees its wire, gets its looks
/// from the host (the host's own mod, though the seat is the computer's) and the match starts with it.
#[test]
fn a_hosts_computer_player_on_a_mod_reaches_the_guest() {
    let dir = std::env::temp_dir().join(format!("hst-b216-net-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("mod.json"), "{}").unwrap();
    let pack = crate::mods_online::pack(&dir).unwrap();
    let h = crate::mods_online::hash(&pack);
    let wire = crate::mods_online::Wire {
        id: "x".into(), name: "X".into(), donor: 3, hand: 1.0, base: 3, overrides: vec![], ai_row: 3,
        names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: h, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: Some(dir.clone()),
    };
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 2)).await;
        hcmd.send(Cmd::Bot(3, Some(Pick { r#mod: Some(Box::new(wire.clone())), ..Pick::disc(3, 2) }))).unwrap();
        let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.seats[3].is_some())).await else { unreachable!() };
        let s = seen.seats[3].as_ref().unwrap();
        assert_eq!((s.human(), s.pick.costume, s.pick.r#mod.as_ref().map(|w| w.looks)), (false, 2, Some(h)));
        gcmd.send(Cmd::Want(h)).unwrap();
        assert_eq!(next(&gev, |e| matches!(e, Event::Pack(..))).await, Event::Pack(h, pack));
        gcmd.send(Cmd::Prepared(true)).unwrap();
        gcmd.send(Cmd::Ready(seen.ver)).unwrap();
        hcmd.send(Cmd::Ready(seen.ver)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 1)).await;
        hcmd.send(Cmd::Start).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        let s = r.seats[3].as_ref().unwrap();
        assert_eq!((s.peer.as_str(), s.pick.char, s.pick.costume, s.pick.r#mod.as_ref().map(|w| w.id.as_str())), (CPU, 3, 2, Some("x")));
    });
    let _ = std::fs::remove_dir_all(&dir);
}

/// F9: an online cup over the network: the host's Tournament lobby takes two machines, its cup goes to both, a
/// machine joining after the draw is refused, and a match between the host and one guest starts on every machine
/// as the host's line-up, over the lockstep for the guest watching it.
#[test]
fn tournament_cup_lineup_and_watcher() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let ((hcx, hev), (acx, aev), (bcx, bev), (ccx, cev)) = (cx().await, cx().await, cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (_acmd, mut arx) = amp::unbounded_channel();
        let (_bcmd, mut brx) = amp::unbounded_channel();
        let (_ccmd, mut crx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        hcmd.send(Cmd::Tour(true)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.tour)).await;
        let (c2, c3) = (code.clone(), code.clone());
        tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
        next(&aev, |e| matches!(e, Event::Room(_))).await;
        tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
        let Event::Room(r) = next(&hev, |e| matches!(e, Event::Room(r) if r.names.len() == 3)).await else { unreachable!() };
        let a = r.seats[1].as_ref().unwrap().peer.clone();
        hcmd.send(Cmd::Cup("the cup".into())).unwrap();
        next(&aev, |e| matches!(e, Event::Room(r) if r.cup == "the cup")).await;
        next(&bev, |e| matches!(e, Event::Room(r) if r.cup == "the cup")).await;
        // drawn: nobody else comes in
        tokio::spawn(async move { join(&ccx, &c3, vec![Pick::disc(3, 0)], &mut crx).await });
        let Event::Failed(why) = next(&cev, |e| matches!(e, Event::Failed(_))).await else { unreachable!() };
        assert!(why.contains("tournament"), "{why}");
        let seat = |p: &str, c: usize| Some(Seat { peer: p.into(), pick: Pick::disc(c, 1) });
        hcmd.send(Cmd::Lineup(false, vec![seat("host", 5), seat(&a, 6)])).unwrap();
        next(&bev, |e| matches!(e, Event::Room(r) if !r.doubles)).await;
        hcmd.send(Cmd::Start).unwrap();
        for ev in [&hev, &aev, &bev] {
            let Event::Start(r, _) = next(ev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            let peers: Vec<&str> = r.seats.iter().map(|s| s.as_ref().unwrap().peer.as_str()).collect();
            assert_eq!((peers, r.seats[1].as_ref().unwrap().pick.char, r.cup.as_str()), (vec!["host", a.as_str()], 6, "the cup"));
            assert!(r.lockstep && r.watchers().len() == 1, "the guest left out watches over the lockstep");
        }
    });
}

#[test]
fn three_peers_see_the_hosts_court_and_start_on_it() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let ((hcx, hev), (acx, aev), (bcx, bev)) = (cx().await, cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (acmd, mut arx) = amp::unbounded_channel();
        let (bcmd, mut brx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        let c2 = code.clone();
        tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
        next(&aev, |e| matches!(e, Event::Room(_))).await;
        tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
        next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 1)).await;
        // the host alone picks the court: every peer sees it
        hcmd.send(Cmd::Venue(7, 0, 4, 4)).unwrap();
        next(&aev, |e| matches!(e, Event::Room(r) if r.court == 7)).await;
        next(&bev, |e| matches!(e, Event::Room(r) if r.court == 7)).await;
        acmd.send(Cmd::Prepared(true)).unwrap();
        bcmd.send(Cmd::Prepared(true)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 2)).await;
        hcmd.send(Cmd::Start).unwrap();
        let mut first = Vec::new();
        for ev in [&hev, &aev, &bev] {
            let Event::Start(r, _) = next(ev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
            assert_eq!(r.court, 7);
            first.push(r.first_server);
        }
        // F32b: the guests open with the host's first server
        assert!(first.iter().all(|&f| f == first[0]), "{first:?}");
    });
}

/// M20: chat through the host in the lobby and in the match: everyone else hears a line with the sender's lobby
/// name (a guest can't say it's someone else), cleaned, and a burst past the limit is dropped.
#[test]
fn chat_in_the_lobby_and_the_match() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = |name: &str| {
            let name = name.to_string();
            let bootstrap = testnet.bootstrap.clone();
            async move {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name, courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            }
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        /// The chat lines heard within `ms` (name, text).
        async fn heard(ev: &mpsc::Receiver<Event>, ms: u64) -> Vec<(String, String)> {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            // two senders' lines can cross on the way: order doesn't matter here
            let mut v: Vec<_> = ev.try_iter().filter_map(|e| if let Event::Chat { name, text, .. } = e { Some((name, text)) } else { None }).collect();
            v.sort();
            v
        }
        let ((hcx, hev), (acx, aev), (bcx, bev)) = (cx("Host").await, cx("Ann").await, cx("Bob").await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (acmd, mut arx) = amp::unbounded_channel();
        let (bcmd, mut brx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        let c2 = code.clone();
        tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
        next(&aev, |e| matches!(e, Event::Room(_))).await;
        tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
        next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 1)).await;
        next(&bev, |e| matches!(e, Event::Room(_))).await;
        // the lobby: a guest's line (claiming to be the host, with a bell and a newline) and the host's
        acmd.send(Cmd::Send(Msg::Chat { from: "host".into(), name: "Host".into(), text: "hi\u{7} all\n".into() })).unwrap();
        hcmd.send(Cmd::Chat("welcome".into())).unwrap();
        let ann = ("Ann".to_string(), "hi all".to_string());
        let host = ("Host".to_string(), "welcome".to_string());
        assert_eq!(heard(&bev, 1500).await, [ann.clone(), host.clone()]);
        assert_eq!(heard(&hev, 0).await, std::slice::from_ref(&ann));
        assert_eq!(heard(&aev, 0).await, std::slice::from_ref(&host));
        // a burst: only the first few get through
        for i in 0..8 {
            bcmd.send(Cmd::Chat(format!("spam {i}"))).unwrap();
        }
        assert_eq!(heard(&aev, 1500).await.len(), crate::chat::BURST);
        // the match
        acmd.send(Cmd::Prepared(true)).unwrap();
        bcmd.send(Cmd::Prepared(true)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.ready.len() == 2)).await;
        hcmd.send(Cmd::Start).unwrap();
        for ev in [&hev, &aev, &bev] {
            next(ev, |e| matches!(e, Event::Start(..))).await;
        }
        acmd.send(Cmd::Chat("good luck".into())).unwrap();
        hcmd.send(Cmd::Chat("you too".into())).unwrap();
        let (ann, host) = (("Ann".to_string(), "good luck".to_string()), ("Host".to_string(), "you too".to_string()));
        assert_eq!(heard(&bev, 1500).await, [ann.clone(), host.clone()]);
        assert_eq!(heard(&hev, 0).await, [ann]);
        assert_eq!(heard(&aev, 0).await, [host]);
    });
}

/// B460: lobby emotes through the host: everyone else sees a seat's emote; a guest can't emote for a seat it
/// doesn't hold, a flick past 3 is dropped, and a second within `EMOTE_GAP` of the seat's last is too.
#[test]
fn emotes_in_the_lobby() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = |name: &str| {
            let name = name.to_string();
            let bootstrap = testnet.bootstrap.clone();
            async move {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name, courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            }
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        /// The emotes heard within `ms` (seat, flick).
        async fn seen(ev: &mpsc::Receiver<Event>, ms: u64) -> Vec<(u8, u8)> {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            ev.try_iter().filter_map(|e| if let Event::Emote { seat, dir } = e { Some((seat, dir)) } else { None }).collect()
        }
        let ((hcx, hev), (acx, aev), (bcx, bev)) = (cx("Host").await, cx("Ann").await, cx("Bob").await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (acmd, mut arx) = amp::unbounded_channel();
        let (_bcmd, mut brx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(0, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        let c2 = code.clone();
        tokio::spawn(async move { join(&acx, &code, vec![Pick::disc(1, 0)], &mut arx).await });
        next(&aev, |e| matches!(e, Event::Room(_))).await;
        tokio::spawn(async move { join(&bcx, &c2, vec![Pick::disc(2, 0)], &mut brx).await });
        let Event::Room(r) = next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 1)).await else { unreachable!() };
        next(&bev, |e| matches!(e, Event::Room(_))).await;
        let seat = |name: &str| r.seats.iter().position(|s| s.as_ref().is_some_and(|s| r.names.get(&s.peer).map(String::as_str) == Some(name))).unwrap() as u8;
        let (ann, host) = (seat("Ann"), seat("Host"));
        // Ann's own seat; her forged one for the host's seat, a flick out of range, the same seat again at once
        acmd.send(Cmd::Emote(ann, 2)).unwrap();
        acmd.send(Cmd::Send(Msg::Emote { seat: host, dir: 0 })).unwrap();
        acmd.send(Cmd::Emote(ann, 7)).unwrap();
        acmd.send(Cmd::Emote(ann, 1)).unwrap();
        hcmd.send(Cmd::Emote(host, 3)).unwrap();
        let mut b = seen(&bev, 1500).await;
        b.sort();
        let mut want = vec![(ann, 2), (host, 3)];
        want.sort();
        assert_eq!(b, want);
        assert_eq!(seen(&hev, 0).await, [(ann, 2)]);
        assert_eq!(seen(&aev, 0).await, [(host, 3)]);
        // past the gap the seat's next one goes through
        acmd.send(Cmd::Emote(ann, 1)).unwrap();
        assert_eq!(seen(&bev, 1500).await, [(ann, 1)]);
    });
}

/// M95: each peer's platform and input reach everyone from its Hello, and a switch mid-lobby follows.
#[test]
fn devices_in_the_lobby() {
    use crate::device::{Device, Input, Platform};
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(3).await.unwrap();
        let cx = |name: &str, d: Device| {
            let name = name.to_string();
            let bootstrap = testnet.bootstrap.clone();
            async move {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                let device = std::sync::Arc::new(std::sync::Mutex::new(d));
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name, courts: Vec::new(), device, seat: None, relays: false }, rx)
            }
        };
        async fn room_where(ev: &mpsc::Receiver<Event>, want: impl Fn(&Room) -> bool) -> Room {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if let Event::Room(r) = e
                        && want(&r)
                    {
                        return r;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let desk = Device { platform: Platform::Desktop, input: Input::Controller };
        let phone = Device { platform: Platform::Android, input: Input::Touch };
        let ((hcx, hev), (gcx, gev)) = (cx("Host", desk).await, cx("Phone", phone).await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(false);
        r.take("host", &[Pick::disc(0, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let code = loop {
            match hev.try_recv() {
                Ok(Event::Code(c)) => break c,
                Ok(_) => {}
                Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        let r = room_where(&gev, |r| r.devices.len() == 2).await;
        let guest = r.names.iter().find(|(_, n)| *n == "Phone").map(|(p, _)| p.clone()).unwrap();
        assert_eq!((r.devices.get("host"), r.devices.get(&guest)), (Some(&desk), Some(&phone)));
        // the phone's player picks up a pad, the host's puts theirs down for the keyboard
        let pad = Device { input: Input::Controller, ..phone };
        gcmd.send(Cmd::Device(pad)).unwrap();
        room_where(&hev, |r| r.devices.get(&guest) == Some(&pad)).await;
        let keys = Device { input: Input::Keyboard, ..desk };
        hcmd.send(Cmd::Device(keys)).unwrap();
        let r = room_where(&gev, |r| r.devices.get("host") == Some(&keys)).await;
        assert_eq!(r.devices.get(&guest), Some(&pad));
    });
}

#[test]
fn short_code_parts() {
    let t = "endpointabc".repeat(60);
    assert_eq!(txt_of(&dns_txt(&t)).as_deref(), Some(t.as_str()));
    assert_eq!(code_in(" k7qx "), Some("K7QX".into()));
    assert_eq!(code_in(&link("K7QX")), Some("K7QX".into()));
    assert_eq!(code_in("https://fizl0.github.io/opentennis/?code=k7qx&x=1"), Some("K7QX".into()));
    assert_eq!(code_in("https://opentennis.dev/?code=k7qx&x=1"), Some("K7QX".into()));
    assert_eq!(code_in("K0QX"), None, "0 isn't a symbol");
    assert_eq!(code_in("K7QXY"), None);
    let c = new_short();
    assert!(is_short(&c), "{c}");
    assert_ne!(code_key("AAAA").public(), code_key("AAAB").public());
    assert!(fresh(unix_micros() - 140_000_000) && !fresh(unix_micros() - 160_000_000));
}

/// F74: once a lobby's code went out, every lobby this game session hosts shows it first and writes over its own
/// record rather than rolling past it as taken.
#[test]
fn one_short_code_per_session() {
    let kept = SESSION_CODE.lock().unwrap().take();
    let c = session_code();
    assert!(is_short(&c) && session_code_is(&c) && !session_wrote("ticket1"), "made once, nothing written yet");
    assert_eq!(session_code(), c, "the same code each time it's asked for");
    keep_session_code("K7QX", "ticket1");
    keep_session_code("K7QX", "ticket2");
    assert_eq!((session_code(), session_code_is("K7QX"), session_code_is("K7QY")), ("K7QX".into(), true, false));
    assert!(session_wrote("ticket1") && session_wrote("ticket2") && !session_wrote("someone else's"));
    *SESSION_CODE.lock().unwrap() = kept;
}

/// A local DHT testnet, two lobbies through a short code (~20 s): `tools/check.sh -p hst short_code_on_a_testnet
/// -- --ignored` after touching the DHT or short codes.
#[test]
#[ignore]
fn short_code_on_a_testnet() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(10).await.unwrap();
        let cx = || async {
            let (ep, _) = endpoint(&Relay::Off).await.unwrap();
            let (tx, rx) = mpsc::channel();
            (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&testnet.bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
        };
        async fn next(ev: &mpsc::Receiver<Event>, want: impl Fn(&Event) -> bool) -> Event {
            for _ in 0..1500 {
                while let Ok(e) = ev.try_recv() {
                    if want(&e) {
                        return e;
                    }
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            panic!("timed out")
        }
        let ((hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let (hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = room(true);
        r.take("host", &[Pick::disc(3, 0)]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        // the host's short code, read off its lobby, typed into the second instance
        let Event::Short(code) = next(&hev, |e| matches!(e, Event::Short(_))).await else { unreachable!() };
        assert!(is_short(&code), "no short code: {code:?}");
        // a code no lobby has
        let (_, mut nrx) = amp::unbounded_channel();
        let other = if code == "2222" { "3333" } else { "2222" };
        assert!(connect(&gcx, other, &mut nrx).await.is_none());
        assert!(matches!(next(&gev, |e| matches!(e, Event::Failed(_))).await, Event::Failed(f) if f.contains(other)));
        let joining = format!("Joining {code}...");
        let shown = code.clone();
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        // B268: the status names the dialled code, not the host's endpoint ID
        next(&gev, |e| matches!(e, Event::Status(s) if *s == joining)).await;
        // doubles with two seats open: the guest's ready starts it, the computer takes the open seats
        let Event::Room(seen) = next(&hev, |e| matches!(e, Event::Room(r) if r.open() == 2)).await else { unreachable!() };
        let guest = seen.seats[1].as_ref().unwrap().peer.clone();
        // B114: seated, the guest's status moves on from "Joining..."
        next(&gev, |e| matches!(e, Event::Status(s) if s.starts_with("Joined"))).await;
        assert_eq!(seen.names.get(&guest).map(String::as_str), Some("g"), "the guest's name from its Hello");
        // B195: the guest's seat held while it picks; its picks and the host's court change reach everyone
        assert!(seen.picking.contains(&guest));
        gcmd.send(Cmd::Picks(vec![Pick::disc(5, 1)])).unwrap();
        hcmd.send(Cmd::Venue(2, 1, 4, 3)).unwrap();
        let Event::Room(seen) = next(&gev, |e| matches!(e, Event::Room(r) if r.court == 2 && r.picking.is_empty())).await else { unreachable!() };
        assert_eq!((seen.seats[1].as_ref().unwrap().pick.char, seen.seats[1].as_ref().unwrap().pick.costume, seen.umpire), (5, 1, 3));
        // B322: the guest's lobby has the host's short code to pass on
        assert_eq!(seen.short, shown);
        // B215: everyone ready; B292: two seats still open, so no countdown until the host's Start
        gcmd.send(Cmd::Prepared(true)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.ready.contains(&guest))).await;
        tokio::time::sleep(Duration::from_millis(1200)).await;
        assert!(gev.try_iter().all(|e| !matches!(e, Event::Start(..)) && !matches!(e, Event::Room(r) if r.count > 0)), "counted down with open seats");
        hcmd.send(Cmd::Start).unwrap();
        let Event::Start(r, me) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert_eq!(me, guest);
        assert_eq!(r.open(), 0);
        let cpus: Vec<usize> = r.seats.iter().flatten().filter(|s| !s.human()).map(|s| s.pick.char).collect();
        // the open seats to the computer: disc characters nobody picked, drawn at random (`start_bots_are_random`)
        let picked: Vec<usize> = r.seats.iter().flatten().filter(|s| s.human()).map(|s| s.pick.char).collect();
        assert!(cpus.len() == 2 && cpus[0] != cpus[1] && cpus.iter().all(|c| *c < 14 && !picked.contains(c)), "{cpus:?} beside {picked:?}");
        assert_eq!((r.court, r.seats[1].as_ref().unwrap().pick.char), (2, 5), "the match has the lobby's last picks");
        assert!(matches!(next(&hev, |e| matches!(e, Event::Start(..))).await, Event::Start(_, h) if h == "host"));
        // B196: back to the lobby together (the computer's seats open again), ready again, and a new start
        let mut back = r.clone();
        back.back_to_lobby(&[]);
        hcmd.send(Cmd::Send(Msg::Lobby(back))).unwrap();
        let Event::Match(_, Msg::Lobby(l)) = next(&gev, |e| matches!(e, Event::Match(_, Msg::Lobby(_)))).await else { unreachable!() };
        assert_eq!(l.open(), 2);
        gcmd.send(Cmd::Prepared(true)).unwrap();
        hcmd.send(Cmd::Start).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert_eq!(r.open(), 0);
    });
}
