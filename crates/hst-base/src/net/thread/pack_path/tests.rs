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
        assert!(direct_within(&direct, Duration::from_secs(5)).await, "a LAN connection is direct");
        assert!(t.elapsed() < Duration::from_secs(2), "and streams without waiting ({:?})", t.elapsed());
        let relayed = Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Custom(map.clone())).ca_tls_config(iroh::tls::CaTlsConfig::insecure_skip_verify()).clear_ip_transports().bind().await.unwrap();
        let via = EndpointAddr::from_parts(host.id(), [iroh::TransportAddr::Relay(url.clone())]);
        let c = Conn::Quic(tokio::time::timeout(Duration::from_secs(20), relayed.connect(via, ALPN)).await.expect("relay connect timed out").unwrap());
        let t = tokio::time::Instant::now();
        assert!(!direct_within(&c, DIRECT_WAIT).await, "a relayed connection never streams a pack");
        assert!(t.elapsed() >= DIRECT_WAIT, "it waited for hole punching first ({:?})", t.elapsed());
        accept.abort();
    });
}

/// B912's measurement (needs the internet, so ignored): a 2 MB pack streamed through n0's public relay, the
/// receiver with no direct path (as `HST_RELAY_ONLY`), and whether `direct_within` lets it go. Run with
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
        println!("path {:?}; direct within the wait: {}", c.path_kind(), direct_within(&c, DIRECT_WAIT).await);
        let n = 2 << 20;
        let t = std::time::Instant::now();
        send_pack(&c, 1, std::sync::Arc::new(vec![7u8; n]));
        match tokio::time::timeout(Duration::from_secs(120), rx).await {
            Ok(Ok(got)) => println!("{got} bytes in {:.1} s: {:.2} MB/s", t.elapsed().as_secs_f32(), got as f32 / 1048576.0 / t.elapsed().as_secs_f32()),
            _ => println!("not whole after 120 s"),
        }
    });
}
