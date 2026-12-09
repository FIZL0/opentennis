//! B1020: a pack nobody wants any more stops: the owner's stream (or its wait for a direct path), the host's stream to
//! the guest that dropped it, and the host's relay once nobody waits for it.

use super::*;

/// A LAN connection pair (host side accepted, guest side dialled), and the endpoints.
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

/// The packs `c` receives whole (hash, length), on a channel.
fn receive(c: &Conn) -> tokio::sync::mpsc::UnboundedReceiver<(u64, usize)> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(read_packs(c.clone(), move |h, b| {
        let _ = tx.send((h, b.len()));
    }, |_, _, _| {}));
    rx
}

fn sent(rx: &mut amp::UnboundedReceiver<(n0_future::time::Instant, Msg)>) -> Vec<Msg> {
    std::iter::from_fn(|| rx.try_recv().ok()).map(|(_, m)| m).collect()
}

/// A pack streaming when its receiver calls it off: the stream is reset partway (no pack arrives) and nothing is said;
/// done, the offer can't be called off again.
#[test]
fn a_called_off_pack_stops_streaming() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (to, from, _h, _g) = lan_pair().await;
        let mut got = receive(&to);
        let (tx, mut said) = amp::unbounded_channel();
        let offer = Offer::new(&from, 11);
        let asked = std::sync::atomic::AtomicUsize::new(0);
        let called = std::sync::atomic::AtomicUsize::new(0);
        // direct throughout; the receiver calls it off after the second chunk
        let direct = || {
            if asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed) == 2 {
                called.store(call_off(&from, 11), std::sync::atomic::Ordering::Relaxed);
            }
            true
        };
        let end = when_direct_unless(&from, &Link(tx), 11, &vec![3u8; 10 * CHUNK], direct, || offer.stopped()).await;
        assert_eq!(end, Sent::Unwanted);
        assert_eq!(called.load(std::sync::atomic::Ordering::Relaxed), 1, "the one offer of it was called off");
        assert!(sent(&mut said).is_empty(), "no NoPack");
        assert!(tokio::time::timeout(Duration::from_millis(500), got.recv()).await.is_err(), "no pack arrived");
        assert_eq!(call_off(&from, 12), 0, "another mod's isn't");
        drop(offer);
        assert_eq!(call_off(&from, 11), 0, "a finished offer isn't there any more");
    });
}

/// A pack waiting for a direct path (none comes) when it's called off: the wait ends then, not at the refusal, and
/// no NoPack is said.
#[test]
fn a_called_off_wait_ends_at_once() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (_to, from, _h, _g) = lan_pair().await;
        let (tx, mut said) = amp::unbounded_channel();
        let offer = Offer::new(&from, 13);
        let f = from.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(500)).await;
            call_off(&f, 13);
        });
        let t = tokio::time::Instant::now();
        let end = when_direct_unless(&from, &Link(tx), 13, &vec![3u8; CHUNK], || false, || offer.stopped()).await;
        assert_eq!(end, Sent::Unwanted);
        assert!(t.elapsed() < DIRECT_WAIT, "{:?}", t.elapsed());
        assert!(sent(&mut said).is_empty());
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

/// Guest "c" and the host's own game wait for owner "a"'s mod: "c" dropping it stops the host's stream to "c" and takes
/// it out of the wait, the owner still sending for the host; the host dropping it too, the owner hears it isn't
/// wanted and a pack that still comes goes to nobody. After a refusal, the last one told dropping it does the same, and
/// a later ask asks the owner again.
#[test]
fn the_host_stops_relaying_a_dropped_mod() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        let (conn, _, _h, _g) = lan_pair().await;
        let (ev, _events) = mpsc::channel();
        let cx = Ctx { ep: None, dht: Dht::builder().no_bootstrap().build().unwrap(), lan: Lan::default(), ev, name: String::new(), courts: Vec::new(), device: Default::default(), seat: None, relays: false };
        let room = shared(15, &["a"]);
        let mut rxs = Vec::new();
        let joined: Vec<(String, Link, Conn)> = ["a", "c"]
            .iter()
            .map(|p| {
                let (tx, rx) = amp::unbounded_channel();
                rxs.push(rx);
                ((*p).to_string(), Link(tx), conn.clone())
            })
            .collect();
        let (mut packs, mut wants, mut refusals) = (Packs::new(), Default::default(), Refusals::default());
        assert!(ask(&cx, "c", 15, &room, &joined, &mut packs, &mut wants, &mut refusals).is_none());
        assert!(ask(&cx, "host", 15, &room, &joined, &mut packs, &mut wants, &mut refusals).is_none());
        assert!(matches!(sent(&mut rxs[0])[..], [Msg::Want(15)]), "the owner is asked");
        let to_c = Offer::new(&conn, 15);
        unwant("c", 15, &room, &joined, &mut wants, &mut refusals);
        assert!(to_c.stopped(), "the host's stream to c stops");
        assert!(sent(&mut rxs[0]).is_empty(), "the host still waits: the owner sends on");
        assert_eq!(wants.get(&15).map(Vec::as_slice), Some(&["host".to_string()][..]));
        unwant("host", 15, &room, &joined, &mut wants, &mut refusals);
        assert!(matches!(sent(&mut rxs[0])[..], [Msg::Unwant(15)]), "the owner stops");
        assert!(!wants.contains_key(&15) && refusals.late(15).is_empty(), "a late pack goes to nobody");
        // refused, then dropped by the one told
        assert!(ask(&cx, "c", 15, &room, &joined, &mut packs, &mut wants, &mut refusals).is_none());
        assert!(matches!(sent(&mut rxs[0])[..], [Msg::Want(15)]));
        none(&cx, "a", 15, &room, &joined, &mut packs, &mut wants, &mut refusals);
        assert!(matches!(sent(&mut rxs[1])[..], [Msg::NoPack { looks: 15, theirs: true }]));
        unwant("c", 15, &room, &joined, &mut wants, &mut refusals);
        assert!(matches!(sent(&mut rxs[0])[..], [Msg::Unwant(15)]), "the owner's late watch stops");
        assert!(refusals.late(15).is_empty());
        assert!(ask(&cx, "c", 15, &room, &joined, &mut packs, &mut wants, &mut refusals).is_none());
        assert!(matches!(sent(&mut rxs[0])[..], [Msg::Want(15)]), "asked again, not refused from memory");
    });
}
