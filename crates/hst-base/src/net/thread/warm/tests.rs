//! B909: a hosted lobby is joinable by its short code at once, without waiting for a relay.

use crate::net::*;
use std::sync::mpsc;
use std::time::Duration;

fn room() -> Room {
    let mut r = Room { name: "h".into(), doubles: false, games: 4, umpire: 4, seats: vec![None; 2], ..Default::default() };
    r.take("host", &[Pick::disc(3, 0)]);
    r
}

async fn next(ev: &mpsc::Receiver<Event>, within: Duration, want: impl Fn(&Event) -> bool) -> Option<Event> {
    let t = tokio::time::Instant::now();
    while t.elapsed() < within {
        while let Ok(e) = ev.try_recv() {
            if want(&e) {
                return Some(e);
            }
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    None
}

/// B909: a host with the relays on whose relay hasn't come (here: never comes) puts its code out at once with its
/// direct addresses: joinable, and a guest gets in by the short code, within 2 s.
#[test]
fn a_host_is_joinable_before_its_relay() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(10).await.unwrap();
        let cx = |relays| {
            let bootstrap = testnet.bootstrap.clone();
            async move {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays }, rx)
            }
        };
        let ((hcx, hev), (gcx, gev)) = (cx(true).await, cx(false).await);
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let (_gcmd, mut grx) = amp::unbounded_channel();
        let t = tokio::time::Instant::now();
        tokio::spawn(async move { host(&hcx, room(), &mut hrx).await });
        // the code the lobby shows when it says joinable
        let code = std::cell::RefCell::new(String::new());
        let joinable = next(&hev, Duration::from_secs(2), |e| match e {
            Event::Short(c) => {
                *code.borrow_mut() = c.clone();
                false
            }
            e => matches!(e, Event::Joinable),
        })
        .await;
        assert!(joinable.is_some(), "not joinable 2 s after Host with the relay still to come");
        let code = code.into_inner();
        assert!(is_short(&code), "joinable without a short code: {code:?}");
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        assert!(next(&gev, Duration::from_secs(2), |e| matches!(e, Event::Room(_))).await.is_some(), "the guest didn't get in by the short code");
        eprintln!("host to a guest seated by its code: {:?}", t.elapsed());
    });
}

/// B907: the session code put out while the network warmed: the host is joinable at once (no put on the way) and a
/// guest gets in by the code.
///
/// T60: "no put on the way" is proved, not timed: the host's own DHT reaches nobody and its code servers are down, so
/// it can only be joinable by the code put out ahead. The waits are only there so a broken build fails instead of hanging.
#[test]
fn a_warmed_host_is_joinable_at_once() {
    // one_short_code_per_session swaps the session's code for a while: not while this test hosts under it
    let _held = super::SESSION_CODE_HELD.lock().unwrap_or_else(|e| e.into_inner());
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let testnet = n0_mainline::Testnet::new(10).await.unwrap();
        let cx = || {
            let bootstrap = testnet.bootstrap.clone();
            async move {
                let (ep, _) = endpoint(&Relay::Off).await.unwrap();
                let (tx, rx) = mpsc::channel();
                (Ctx { ep: Some(ep), dht: Dht::builder().bootstrap(&bootstrap).build().unwrap(), lan: Lan::default(), ev: tx, name: "g".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: false }, rx)
            }
        };
        let ((mut hcx, hev), (gcx, gev)) = (cx().await, cx().await);
        let ep = hcx.ep.clone().unwrap();
        super::precheck(&hcx.dht, Some(&ep), false);
        // the look ahead ends by itself (its lookup and put each have their own cap, 15 s and 60 s): this bound is past both
        let t = tokio::time::Instant::now();
        while super::warming(&ep) {
            assert!(t.elapsed() < Duration::from_secs(90), "the look ahead never ended");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert!(super::put_out(&session_code(), &ep).await, "the code never went out ahead");
        // from here the host can't put anything out itself (its DHT reaches nobody, its code servers are down):
        // joinable only by the code already out
        hcx.dht = Dht::builder().bootstrap(&["127.0.0.1:9".to_string()]).build().unwrap();
        crate::net::CODE_SERVER_DOWN.lock().unwrap().push(ep.id());
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let (_gcmd, mut grx) = amp::unbounded_channel();
        let t = tokio::time::Instant::now();
        tokio::spawn(async move { host(&hcx, room(), &mut hrx).await });
        let code = std::cell::RefCell::new(String::new());
        let joinable = next(&hev, Duration::from_secs(20), |e| match e {
            Event::Short(c) => {
                *code.borrow_mut() = c.clone();
                false
            }
            e => matches!(e, Event::Joinable),
        })
        .await;
        eprintln!("warmed host joinable in {:?}", t.elapsed());
        assert!(joinable.is_some(), "a warmed host with no DHT of its own never got joinable");
        let code = code.into_inner();
        assert_eq!(code, session_code(), "the code put out ahead is the one shown");
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        assert!(next(&gev, Duration::from_secs(20), |e| matches!(e, Event::Room(_))).await.is_some(), "the guest didn't get in by the code");
        eprintln!("warmed host to a guest seated by its code: {:?}", t.elapsed());
    });
}

/// B907: Quickplay right after the menu's search (none open) opens a lobby at once instead of searching again (its
/// own search's LAN wait alone is 3 s).
#[test]
fn a_quickplay_after_a_search_opens_a_lobby_at_once() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let testnet = rt.block_on(n0_mainline::Testnet::new(10)).unwrap();
    let name = "b907-quickplay";
    super::TESTNETS.lock().unwrap().push((name.into(), testnet.bootstrap.clone()));
    let net = Net::start(Online { name: name.into(), relay: Relay::Off, ..Default::default() });
    net.send(Cmd::Find);
    let t = std::time::Instant::now();
    while !net.poll().into_iter().any(|e| matches!(e, Event::Found(_))) {
        assert!(t.elapsed() < Duration::from_secs(8), "the search never answered");
        std::thread::sleep(Duration::from_millis(20));
    }
    let t = std::time::Instant::now();
    net.send(Cmd::Quick(room()));
    while t.elapsed() < Duration::from_secs(5) {
        // a lobby opened, or (another test's on this network) joined
        if net.poll().into_iter().any(|e| matches!(e, Event::Hosting | Event::Room(_))) {
            let took = t.elapsed();
            eprintln!("quickplay to a lobby in {took:?}");
            assert!(took < Duration::from_secs(1), "Quickplay showed a lobby only after {took:?}");
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("Quickplay showed no lobby");
}

/// B907: Quickplay's pick from the menu's last search tries only lobbies whose host answered a ping.
#[test]
fn quickplay_tries_only_hosts_that_answered() {
    let l = |id: &str| Listing { id: id.into(), ..Default::default() };
    super::answered("b907-up");
    let picked = super::up_only(&[l("b907-gone"), l("b907-up")]);
    assert_eq!(picked.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["b907-up"]);
}
