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
    b.heard(Event::NoPack(8));
    assert!(b.net.wanted.contains(&7) && b.net.status.is_empty(), "{}", b.net.status);
    b.download_progress(7, 10, 200);
    b.heard(Event::NoPack(7));
    assert!(b.net.wanted.is_empty() && b.net.progress.is_empty() && b.net.looks.get(&7) == Some(&None));
    assert!(b.net.status.contains("relay") && b.net.status.contains("base character"), "{}", b.net.status);
    assert_eq!(b.fetching(), None, "nothing left to wait for");
    b.settle(iso, &net);
    let sent: Vec<Cmd> = std::iter::from_fn(|| rx.try_recv().ok()).collect();
    assert!(sent.iter().any(|c| matches!(c, Cmd::Ready(_))), "{sent:?}");
}
