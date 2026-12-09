//! B1020: a download the lobby drops (a repick, Online Mod Downloads set to Never) is called off on the network too,
//! not only left out of the wait.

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

fn sent(rx: &mut tokio::sync::mpsc::UnboundedReceiver<Cmd>) -> Vec<Cmd> {
    std::iter::from_fn(|| rx.try_recv().ok()).filter(|c| !matches!(c, Cmd::Ready(_) | Cmd::Deciding(_) | Cmd::Fetching(_))).collect()
}

/// The host repicks from mod 7 to mod 8: 7's download is called off, 8's asked for.
#[test]
fn a_repicked_mod_calls_its_download_off() {
    let iso = "/nonexistent-b1020/hst.iso";
    let (net, mut rx) = Net::wired();
    let mut b = guest(7);
    b.settle(iso, &net);
    assert_eq!(sent(&mut rx), [Cmd::Want(7)]);
    b.net.room.as_mut().unwrap().seats[1].as_mut().unwrap().pick = Pick { r#mod: Some(Box::new(wire(8))), ..Pick::disc(4, 0) };
    b.settle(iso, &net);
    assert_eq!(sent(&mut rx), [Cmd::Unwant(7), Cmd::Want(8)], "7 called off, 8 asked for");
    b.settle(iso, &net);
    assert_eq!(sent(&mut rx), [], "once");
}

/// Online Mod Downloads set to Never while one runs: it plays as its stand-in and its download is called off.
#[test]
fn never_calls_the_downloads_off() {
    let iso = "/nonexistent-b1020n/hst.iso";
    let (net, mut rx) = Net::wired();
    let mut b = guest(7);
    b.settle(iso, &net);
    assert_eq!(sent(&mut rx), [Cmd::Want(7)]);
    b.settings.online_mods = Ask::Never;
    b.settle(iso, &net);
    assert_eq!(sent(&mut rx), [Cmd::Unwant(7)]);
    b.settle(iso, &net);
    assert_eq!(sent(&mut rx), [], "once");
}
