//! B912: a mod whose looks can't come (not on the mod store, no direct path to its owner) plays as its stand-in at
//! once, the lobby isn't held up for it, and the player is told why.

use super::super::*;

fn wire(looks: u64) -> Wire {
    Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks, dir: None }
}

/// The guest's download of another's mod refused: the wait ends, its stand-in plays, Ready goes out, the status says
/// why; a refusal for a mod not waited for (another lobby's) changes nothing.
#[test]
fn a_mod_that_cant_come_plays_as_its_stand_in() {
    let iso = "/nonexistent-b912/hst.iso";
    let (net, mut rx) = Net::wired();
    let mut b = Menu { screen: Screen::Lobby, ..Default::default() };
    sample(&mut b);
    (b.net.me, b.settings.online_mods) = ("host".into(), Ask::Always);
    let r = b.net.room.as_mut().unwrap();
    r.live.clear();
    r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(wire(7))), ..Pick::disc(4, 0) };
    b.settle(iso, &net);
    assert!(b.net.wanted.contains(&7) && b.net.ready.is_none(), "downloading, not ready");
    assert_eq!(b.remote_mod_note(1).as_deref(), Some("Downloading this mod..."));
    b.heard(Event::NoPack { looks: 8, theirs: false });
    assert!(b.net.wanted.contains(&7) && b.net.status.is_empty(), "{}", b.net.status);
    b.download_progress(7, 10, 200);
    b.heard(Event::NoPack { looks: 7, theirs: false });
    assert!(b.net.wanted.is_empty() && b.net.progress.is_empty() && b.net.looks.get(&7) == Some(&None));
    assert!(b.net.status.contains("relay") && b.net.status.contains("base character"), "{}", b.net.status);
    assert_eq!(b.fetching(), None, "nothing left to wait for");
    b.settle(iso, &net);
    let sent: Vec<Cmd> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert!(sent.iter().any(|c| matches!(c, Cmd::Ready(_))), "{sent:?}");
}

/// A guest's menu waiting on mod 7 in the sample lobby (seat 1's), settled so it is downloading.
fn waiting(iso: &str, net: &Net) -> Menu {
    let mut b = Menu { screen: Screen::Lobby, ..Default::default() };
    sample(&mut b);
    (b.net.me, b.settings.online_mods) = ("host".into(), Ask::Always);
    let r = b.net.room.as_mut().unwrap();
    r.live.clear();
    r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(wire(7))), ..Pick::disc(4, 0) };
    b.settle(iso, net);
    assert!(b.net.wanted.contains(&7));
    b
}

/// B920: the status line blames the link that was relayed (the owner's to the host, or this machine's own), and says
/// the mod store couldn't be reached rather than that it lacks the mod after a store network error.
#[test]
fn a_refusal_says_which_link_and_why_the_store_missed() {
    let iso = "/nonexistent-b920/hst.iso";
    let (net, _rx) = Net::wired();
    let mut b = waiting(iso, &net);
    b.heard(Event::NoPack { looks: 7, theirs: true });
    assert!(b.net.status.contains("its owner's connection to the host") && !b.net.status.contains("your connection"), "{}", b.net.status);
    assert!(b.net.status.contains("isn't on the mod store"), "{}", b.net.status);
    let mut b = waiting(iso, &net);
    b.heard(Event::StoreDown(7));
    b.heard(Event::NoPack { looks: 7, theirs: false });
    assert!(b.net.status.contains("your connection to its owner"), "{}", b.net.status);
    assert!(b.net.status.contains("couldn't be reached") && !b.net.status.contains("isn't on the mod store"), "{}", b.net.status);
}

/// B920: a pack refused for want of a direct path that comes later (the path turned direct) replaces the stand-in;
/// one never asked for, or after the match started, changes nothing.
#[test]
fn a_late_pack_replaces_the_stand_in() {
    let iso = "/nonexistent-b920/hst.iso";
    let (net, _rx) = Net::wired();
    let mut b = waiting(iso, &net);
    b.heard(Event::NoPack { looks: 7, theirs: false });
    assert_eq!(b.net.looks.get(&7), Some(&None));
    b.got_pack(iso, 9, b"not asked for");
    assert!(!b.net.looks.contains_key(&9));
    b.got_pack(iso, 7, b"broken pack");
    assert!(!b.net.no_path.contains(&7), "taken, so not again");
    assert!(b.net.status.contains("broken"), "a late pack is checked like any: {}", b.net.status);
    let mut b = waiting(iso, &net);
    b.heard(Event::NoPack { looks: 7, theirs: false });
    b.net.started = true;
    let before = b.net.status.clone();
    b.got_pack(iso, 7, b"mid-match");
    assert!(b.net.status == before && b.net.no_path.contains(&7), "not mid-match");
}
