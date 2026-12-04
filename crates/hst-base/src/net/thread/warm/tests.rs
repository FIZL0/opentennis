//! B909/B907: a hosted lobby is joinable by its short code at once, without waiting for a relay.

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
