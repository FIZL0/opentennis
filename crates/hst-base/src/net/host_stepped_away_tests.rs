//! B919: a host away from its own lobby it kept open (on other menus, or playing a local match): the guests all
//! readying don't start the countdown without it; back, they do.

use super::*;

/// Over a local connection: the host keeps its lobby open (stepped away) and the guest readies: no countdown, no match
/// (~1.5 s); the host back in its lobby, everyone ready counts down and starts as before (~3 s).
#[test]
fn guests_ready_wait_for_the_host_stepped_away() {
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
        // the host keeps its lobby open and goes to play a local match; the guest readies
        hcmd.send(Cmd::SteppedAway(true)).unwrap();
        gcmd.send(Cmd::Prepared(true)).unwrap();
        next(&hev, |e| matches!(e, Event::Room(r) if r.all_ready())).await;
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let counted = |ev: &mpsc::Receiver<Event>| ev.try_iter().any(|e| matches!(e, Event::Start(..)) || matches!(e, Event::Room(r) if r.count > 0));
        assert!(!counted(&gev) && !counted(&hev), "the guests' ready started the countdown with the host away");
        // the host back in its lobby: everyone ready, the countdown starts by itself and the match on both
        hcmd.send(Cmd::SteppedAway(false)).unwrap();
        let Event::Start(r, _) = next(&gev, |e| matches!(e, Event::Start(..))).await else { unreachable!() };
        assert!(r.stepped_away.is_empty());
    });
}
