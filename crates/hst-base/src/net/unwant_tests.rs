//! B1020: a mod's looks the lobby no longer wants stop coming: a mod store fetch's stop flag is set, and on loopback the
//! host's stream of its own mod to a guest that called it off stops partway (the guest never gets the pack).

use super::*;

/// `Net::unwant`: the fetch of those looks stops (its flag set and forgotten), another's goes on, and the network
/// thread hears `Cmd::Unwant` either way.
#[test]
fn unwant_stops_the_store_fetch() {
    let (net, mut rx) = Net::wired();
    let (seven, eight) = (std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)), std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)));
    net.fetches.lock().unwrap().extend([(7, seven.clone()), (8, eight.clone())]);
    net.unwant(7);
    assert!(seven.load(std::sync::atomic::Ordering::Relaxed) && !eight.load(std::sync::atomic::Ordering::Relaxed));
    assert!(!net.fetches.lock().unwrap().contains_key(&7));
    assert_eq!(rx.try_recv().ok(), Some(Cmd::Unwant(7)));
    net.unwant(9);
    assert_eq!(rx.try_recv().ok(), Some(Cmd::Unwant(9)), "no store fetch: still the network's");
}

/// On loopback: the guest asks for the host's 40 MB mod and calls it off at once: the stream stops partway and no
/// pack arrives; asked for again, it comes whole.
#[test]
fn a_called_off_mod_stops_streaming_to_the_guest() {
    let dir = std::env::temp_dir().join(format!("hst-b1020-net-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("mod.json"), "{}").unwrap();
    std::fs::write(dir.join("big.png"), vec![7u8; 40 << 20]).unwrap();
    let pack = crate::mods_online::pack(&dir).unwrap();
    let (h, n) = (crate::mods_online::hash(&pack), pack.len() as u64);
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
        let (_hcmd, mut hrx) = amp::unbounded_channel();
        let (gcmd, mut grx) = amp::unbounded_channel();
        let mut r = Room { seats: vec![None; 2], ..Default::default() };
        r.take("host", &[Pick { r#mod: Some(Box::new(wire)), ..Pick::disc(3, 0) }]);
        tokio::spawn(async move { host(&hcx, r, &mut hrx).await });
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
        next(&gev, |e| matches!(e, Event::Room(r) if r.open() == 0)).await;
        gcmd.send(Cmd::Want(h)).unwrap();
        gcmd.send(Cmd::Unwant(h)).unwrap();
        // what arrives in the next 3 s: some of it at most, never all of it
        let mut most = 0;
        let t = tokio::time::Instant::now();
        while t.elapsed() < Duration::from_secs(3) {
            match gev.try_recv() {
                Ok(Event::Pack(..)) => panic!("the called-off pack arrived"),
                Ok(Event::Progress(_, got, _)) => most = most.max(got),
                _ => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        }
        assert!(most < n, "streamed whole ({most} of {n})");
        gcmd.send(Cmd::Want(h)).unwrap();
        assert_eq!(next(&gev, |e| matches!(e, Event::Pack(..))).await, Event::Pack(h, pack));
    });
    let _ = std::fs::remove_dir_all(&dir);
}
