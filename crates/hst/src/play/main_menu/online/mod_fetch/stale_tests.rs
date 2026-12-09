//! B1017: downloads of mods' looks only while a seat's pick or the host's court still uses them: a repick drops the
//! old one from the wait and the progress bar, and Online Mod Downloads set to Never turns every wait into its
//! stand-in.

use super::super::*;

fn wire(looks: u64) -> Wire {
    Wire { emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, id: "emi".into(), name: "Emi".into(), donor: 4, hand: 1.0, base: 4, overrides: vec![], ai_row: 4, names: vec![], parent: vec![], rest: vec![], looks, dir: None }
}

/// A guest with Online Mod Downloads on Always, the sample lobby's seat 1 (the host) on mod `looks`.
fn guest(looks: u64) -> Menu {
    let mut b = Menu { screen: Screen::Lobby, ..Default::default() };
    sample(&mut b);
    (b.net.me, b.settings.online_mods) = ("host".into(), Ask::Always);
    let r = b.net.room.as_mut().unwrap();
    r.live.clear();
    r.seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(wire(looks))), ..Pick::disc(4, 0) };
    b
}

fn repick(b: &mut Menu, looks: u64) {
    b.net.room.as_mut().unwrap().seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(wire(looks))), ..Pick::disc(4, 0) };
}

/// The host locks in mod 7, then repicks mod 8: 7 leaves the wait and its progress, the bar shows 8's alone (not
/// the two averaged); back to a disc character, nothing is waited for.
#[test]
fn a_repicked_mod_leaves_the_downloads() {
    let iso = "/nonexistent-b1017/hst.iso";
    let (net, _rx) = Net::wired();
    let mut b = guest(7);
    b.settle(iso, &net);
    b.download_progress(7, 18, 200);
    assert_eq!((b.net.wanted.contains(&7), b.fetching()), (true, Some(5)));
    repick(&mut b, 8);
    b.settle(iso, &net);
    b.download_progress(8, 100, 200);
    assert!(!b.net.wanted.contains(&7) && !b.net.progress.contains_key(&7), "{:?} {:?}", b.net.wanted, b.net.progress);
    assert_eq!((b.net.wanted.contains(&8), b.fetching()), (true, Some(50)), "the bar is 8's alone");
    // a late byte count or pack for 7 changes nothing
    b.download_progress(7, 200, 200);
    assert!(!b.net.progress.contains_key(&7));
    b.net.room.as_mut().unwrap().seats[1].as_mut().unwrap().pick = Pick::disc(4, 0);
    b.settle(iso, &net);
    assert!(b.net.wanted.is_empty() && b.net.progress.is_empty());
    assert_eq!(b.fetching(), None);
}

/// Downloads under way, then Online Mod Downloads set to Never: every one waited for plays as its stand-in, and the
/// bar goes.
#[test]
fn never_turns_the_downloads_into_stand_ins() {
    let iso = "/nonexistent-b1017n/hst.iso";
    let (net, _rx) = Net::wired();
    let mut b = guest(7);
    b.settle(iso, &net);
    b.download_progress(7, 50, 200);
    assert!(b.net.wanted.contains(&7));
    b.settings.online_mods = Ask::Never;
    b.settle(iso, &net);
    assert!(b.net.wanted.is_empty() && b.net.progress.is_empty(), "{:?}", b.net.wanted);
    assert_eq!(b.net.looks.get(&7), Some(&None), "its stand-in");
    assert_eq!(b.fetching(), None);
    assert_eq!(b.remote_mod_note(1).as_deref(), Some(STAND_IN));
}
