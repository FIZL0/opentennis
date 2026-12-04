//! B916: a guest away from a lobby it kept open (on other menus, or playing a local match): the host's Start waits
//! for it, a countdown already running stops, and the room says who's away.

use super::*;

/// Over a local connection: the guest away refuses the host's Start (no countdown, no match on either machine);
/// back, the host's Start counts down and starts as before (~3 s).
#[test]
fn a_guest_stepped_away_holds_the_hosts_start() {
    COUNTDOWN_MS.store(1000, std::sync::atomic::Ordering::Relaxed);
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
        let mut r = Room { name: "t".into(), games: 4, umpire: 4, seats: vec![None; 2], ..Default::default() };
        r.take("host", &[Pick::disc(0, 0)]);
        r.picking.clear();
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
        let Event::Code(code) = next(&hev, |e| matches!(e, Event::Code(_))).await else { unreachable!() };
        tokio::spawn(async move { join(&gcx, &code, vec![Pick::disc(1, 0)], &mut grx).await });
        next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await;
        gcmd.send(Cmd::Picks(vec![Pick::disc(1, 0)])).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.picking.is_empty())).await;
        // the host's Start counts down; the guest keeps the lobby open and goes to other menus: it stops
        hcmd.send(Cmd::Start).unwrap();
        next(&gev, |e| matches!(e, Event::Room(r) if r.count > 0)).await;
        gcmd.send(Cmd::Prepared(false)).unwrap();
        gcmd.send(Cmd::SteppedAway(true)).unwrap();
        let Event::Room(seen) = next(&hev, |e| matches!(e, Event::Room(r) if !r.stepped_away.is_empty())).await else { unreachable!() };
        assert_eq!(seen.count, 0, "the countdown went on with the guest away");
        // away (a local match): the host's Start is refused
        hcmd.send(Cmd::Start).unwrap();
        tokio::time::sleep(Duration::from_millis(1600)).await;
        assert!(!started(&gev) && !started(&hev), "the host's Start began the match with the guest away");
        // back on the lobby: the host's Start counts down and starts on both, nobody away
        gcmd.send(Cmd::SteppedAway(false)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.stepped_away.is_empty())).await;
        hcmd.send(Cmd::Start).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert!(r.stepped_away.is_empty());
    });
}
