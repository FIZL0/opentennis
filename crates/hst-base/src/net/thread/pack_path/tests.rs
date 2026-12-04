use super::*;

/// A host endpoint on a local relay that accepts connections and keeps them open (`n` of them).
async fn host_on(map: &iroh::RelayMap, n: usize) -> (Endpoint, tokio::task::JoinHandle<()>) {
    let host = Endpoint::builder(presets::Minimal).alpns(vec![ALPN.to_vec()]).relay_mode(RelayMode::Custom(map.clone())).ca_tls_config(iroh::tls::CaTlsConfig::insecure_skip_verify()).bind().await.unwrap();
    let h = host.clone();
    let accept = tokio::spawn(async move {
        for _ in 0..n {
            let c = h.accept().await.unwrap().await.unwrap();
            tokio::spawn(async move { c.closed().await });
        }
    });
    (host, accept)
}

/// B912: a connection straight between the machines streams packs at once; one through a relay never gets a direct
/// path, so its packs are refused after the wait.
#[test]
fn packs_wait_for_a_direct_path() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (map, url, _relay) = iroh::test_utils::run_relay_server().await.unwrap();
        let (host, accept) = host_on(&map, 2).await;
        let t = tokio::time::Instant::now();
        while host.addr().ip_addrs().next().is_none() && t.elapsed() < Duration::from_secs(5) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let lan = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
        let addrs = EndpointAddr::from_parts(host.id(), host.addr().ip_addrs().map(|a| iroh::TransportAddr::Ip(*a)));
        let direct = Conn::Quic(lan.connect(addrs, ALPN).await.unwrap());
        let t = tokio::time::Instant::now();
        assert!(within(Duration::from_secs(5), || is_direct(&direct)).await, "a LAN connection is direct");
        assert!(t.elapsed() < Duration::from_secs(2), "and streams without waiting ({:?})", t.elapsed());
        let relayed = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Custom(map.clone())).ca_tls_config(iroh::tls::CaTlsConfig::insecure_skip_verify()).clear_ip_transports().bind().await.unwrap();
        let via = EndpointAddr::from_parts(host.id(), [iroh::TransportAddr::Relay(url.clone())]);
        let c = Conn::Quic(tokio::time::timeout(Duration::from_secs(20), relayed.connect(via, ALPN)).await.expect("relay connect timed out").unwrap());
        let t = tokio::time::Instant::now();
        assert!(!within(DIRECT_WAIT, || is_direct(&c)).await, "a relayed connection never streams a pack");
        assert!(t.elapsed() >= DIRECT_WAIT, "it waited for hole punching first ({:?})", t.elapsed());
        accept.abort();
    });
}

/// B912's measurement (needs the internet, so ignored): a 2 MB pack streamed through n0's public relay, the
/// receiver with no direct path (as `HST_RELAY_ONLY`), and whether `within` lets it go. Run with
/// `cargo test -p hst-base n0_relay_pack_rate -- --ignored --nocapture`.
#[test]
#[ignore]
fn n0_relay_pack_rate() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let host = Endpoint::builder(presets::Minimal).alpns(vec![ALPN.to_vec()]).relay_mode(RelayMode::Default).bind().await.unwrap();
        host.online().await;
        let h = host.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();
        tokio::spawn(async move {
            let c = Conn::Quic(h.accept().await.unwrap().await.unwrap());
            let done = std::sync::Mutex::new(Some(tx));
            read_packs(
                c,
                move |_, b| {
                    if let Some(t) = done.lock().unwrap().take() {
                        let _ = t.send(b.len());
                    }
                },
                |_, _, _| {},
            )
            .await;
        });
        let guest = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Default).clear_ip_transports().bind().await.unwrap();
        guest.online().await;
        let c = Conn::Quic(guest.connect(host.addr(), ALPN).await.unwrap());
        println!("path {:?}; direct within the wait: {}", c.path_kind(), within(DIRECT_WAIT, || is_direct(&c)).await);
        let n = 2 << 20;
        let t = std::time::Instant::now();
        send_pack(&c, 1, std::sync::Arc::new(vec![7u8; n]));
        match tokio::time::timeout(Duration::from_secs(120), rx).await {
            Ok(Ok(got)) => println!("{got} bytes in {:.1} s: {:.2} MB/s", t.elapsed().as_secs_f32(), got as f32 / 1048576.0 / t.elapsed().as_secs_f32()),
            _ => println!("not whole after 120 s"),
        }
    });
}

/// A LAN connection pair (host side accepted, guest side dialled) for streaming packs, and the endpoints.
async fn lan_pair() -> (Conn, Conn, Endpoint, Endpoint) {
    let host = Endpoint::builder(presets::Minimal).alpns(vec![ALPN.to_vec()]).relay_mode(RelayMode::Disabled).bind().await.unwrap();
    let t = tokio::time::Instant::now();
    while host.addr().ip_addrs().next().is_none() && t.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let guest = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).bind().await.unwrap();
    let addrs = EndpointAddr::from_parts(host.id(), host.addr().ip_addrs().map(|a| iroh::TransportAddr::Ip(*a)));
    let h = host.clone();
    let accept = tokio::spawn(async move { h.accept().await.unwrap().await.unwrap() });
    let g = guest.connect(addrs, ALPN).await.unwrap();
    (Conn::Quic(accept.await.unwrap()), Conn::Quic(g), host, guest)
}

/// The packs `c` receives, whole (hash, length), on a channel.
fn receive(c: &Conn) -> tokio::sync::mpsc::UnboundedReceiver<(u64, usize)> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(read_packs(c.clone(), move |h, b| {
        let _ = tx.send((h, b.len()));
    }, |_, _, _| {}));
    rx
}

/// The messages a fake link took.
fn sent(rx: &mut amp::UnboundedReceiver<(n0_future::time::Instant, Msg)>) -> Vec<Msg> {
    std::iter::from_fn(|| rx.try_recv().ok()).map(|(_, m)| m).collect()
}

/// B920: a path that turns direct only after the wait: `NoPack` first (the stand-in plays), then the pack streams
/// after all and arrives whole.
#[test]
fn a_late_direct_path_still_brings_the_pack() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (to, from, _h, _g) = lan_pair().await;
        let mut got = receive(&to);
        let (tx, mut said) = amp::unbounded_channel();
        let t = std::time::Instant::now();
        let late = DIRECT_WAIT + Duration::from_secs(1);
        let end = when_direct(&from, &Link(tx), 3, &vec![9u8; 300 << 10], || t.elapsed() >= late).await;
        assert_eq!(end, Sent::Whole);
        assert!(matches!(sent(&mut said)[..], [Msg::NoPack { looks: 3, theirs: false }]), "refused once, at the wait's end");
        let (h, n) = tokio::time::timeout(Duration::from_secs(5), got.recv()).await.unwrap().unwrap();
        assert_eq!((h, n), (3, 300 << 10));
    });
}

/// B920: a stream whose path falls back to the relay partway stops (the receiver gets no broken pack) and says
/// `NoPack`; no direct path coming back by the late wait's end, nothing more is sent.
#[test]
fn a_stream_that_falls_back_stops_and_says_so() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (to, from, _h, _g) = lan_pair().await;
        let mut got = receive(&to);
        let (tx, mut said) = amp::unbounded_channel();
        let asked = std::sync::atomic::AtomicUsize::new(0);
        // direct for the wait's check and the first two chunks, then relayed for good
        let end = when_direct(&from, &Link(tx), 4, &vec![1u8; 10 * CHUNK], || asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 3).await;
        assert_eq!(end, Sent::FellBack);
        assert!(matches!(sent(&mut said)[..], [Msg::NoPack { looks: 4, theirs: false }]));
        assert!(tokio::time::timeout(Duration::from_millis(500), got.recv()).await.is_err(), "no pack arrived");
    });
}

/// A room with mod `h` in seats owned by `owners`.
fn shared(h: u64, owners: &[&str]) -> Room {
    let w = crate::mods_online::Wire {
        id: "x".into(), name: "X".into(), donor: 5, hand: 1.0, base: 5, overrides: vec![], ai_row: 5,
        names: vec!["a".into()], parent: vec![None], rest: vec![[0; 16]], looks: h, emotes: vec![], voices: vec![], shots: [None; 4], stats: None, power: [1.0; 4], arc: [1.0; 4], swing: 1.0, run: 1.0, disc: false, scale: 1.0, dir: None,
    };
    Room { seats: owners.iter().map(|p| Some(Seat { peer: (*p).into(), pick: Pick { r#mod: Some(Box::new(w.clone())), ..Pick::disc(5, 0) } })).collect(), ..Default::default() }
}

/// B920: two seats share a mod: the first owner refusing, the other is asked before anyone hears it can't come; both
/// refusing, the waiting guest hears the owners' link is to blame and the host's own game its own; a later ask is
/// answered at once, and those told take the pack if it comes late.
#[test]
fn a_shared_mod_asks_the_other_owner_first() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (conn, _, _h, _g) = lan_pair().await;
        let (ev, events) = mpsc::channel();
        let cx = Ctx { ep: None, dht: Dht::builder().no_bootstrap().build().unwrap(), lan: Lan::default(), ev, name: String::new(), courts: Vec::new(), device: Default::default(), seat: None, relays: false };
        let room = shared(5, &["a", "b"]);
        let mut rxs = Vec::new();
        let joined: Vec<(String, Link, Conn)> = ["a", "b", "c"]
            .iter()
            .map(|p| {
                let (tx, rx) = amp::unbounded_channel();
                rxs.push(rx);
                ((*p).to_string(), Link(tx), conn.clone())
            })
            .collect();
        let (mut packs, mut wants, mut refusals) = (Packs::new(), Default::default(), Refusals::default());
        assert!(ask(&cx, "c", 5, &room, &joined, &mut packs, &mut wants, &mut refusals).is_none());
        assert!(matches!(sent(&mut rxs[0])[..], [Msg::Want(5)]), "the first owner is asked");
        none(&cx, "c", 5, &room, &joined, &mut packs, &mut wants, &mut refusals);
        assert!(sent(&mut rxs[1]).is_empty() && sent(&mut rxs[2]).is_empty(), "a non-owner can't refuse");
        none(&cx, "a", 5, &room, &joined, &mut packs, &mut wants, &mut refusals);
        assert!(matches!(sent(&mut rxs[1])[..], [Msg::Want(5)]), "the other owner is asked");
        assert!(sent(&mut rxs[2]).is_empty(), "the waiter isn't told yet");
        none(&cx, "b", 5, &room, &joined, &mut packs, &mut wants, &mut refusals);
        assert!(matches!(sent(&mut rxs[2])[..], [Msg::NoPack { looks: 5, theirs: true }]), "the owners' link is to blame");
        assert!(ask(&cx, "host", 5, &room, &joined, &mut packs, &mut wants, &mut refusals).is_none());
        assert!(sent(&mut rxs[0]).is_empty() && sent(&mut rxs[1]).is_empty(), "not asked again");
        assert!(matches!(events.try_recv(), Ok(Event::NoPack { looks: 5, theirs: false })), "the host's own link");
        assert_eq!(refusals.late(5), ["c", "host"]);
    });
}

/// B920, over iroh's local test relay: a connection dialled through the relay to a peer it can also reach directly
/// (hole punching on one machine) streams its pack once the path turns direct, whether before the wait's end or after
/// a `NoPack`, and it arrives whole.
#[test]
fn a_relayed_link_that_turns_direct_brings_the_pack() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (map, url, _relay) = iroh::test_utils::run_relay_server().await.unwrap();
        let (host, accept) = host_on(&map, 0).await;
        drop(accept);
        let h = host.clone();
        let incoming = tokio::spawn(async move { Conn::Quic(h.accept().await.unwrap().await.unwrap()) });
        let guest = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Custom(map.clone())).ca_tls_config(iroh::tls::CaTlsConfig::insecure_skip_verify()).bind().await.unwrap();
        let via = EndpointAddr::from_parts(host.id(), [iroh::TransportAddr::Relay(url.clone())]);
        let from = Conn::Quic(tokio::time::timeout(Duration::from_secs(20), guest.connect(via, ALPN)).await.expect("relay connect timed out").unwrap());
        let to = incoming.await.unwrap();
        let mut got = receive(&to);
        let (tx, _said) = amp::unbounded_channel();
        let end = tokio::time::timeout(Duration::from_secs(9), when_direct(&from, &Link(tx), 6, &vec![2u8; 300 << 10], || is_direct(&from))).await.expect("never turned direct");
        assert_eq!(end, Sent::Whole);
        let (h, n) = tokio::time::timeout(Duration::from_secs(5), got.recv()).await.unwrap().unwrap();
        assert_eq!((h, n), (6, 300 << 10));
    });
}
