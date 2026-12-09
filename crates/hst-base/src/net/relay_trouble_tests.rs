//! B951: a host whose short code can't go out (the DHT and the code server unreachable) says so once and keeps trying
//! quietly, instead of the same "No short code yet" line on every retry.

use super::*;

/// The code's put fails every time (a DHT with no nodes): two failed tries in 7.5 s, one line about it.
#[test]
fn a_code_that_cant_go_out_is_said_once() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let (ep, _) = endpoint(&Relay::Off).await.unwrap();
        CODE_SERVER_DOWN.lock().unwrap().push(ep.id());
        let (tx, ev) = mpsc::channel();
        // no bootstrap nodes: every lookup and put comes back empty or failed at once
        let dht = Dht::builder().bootstrap(&["127.0.0.1:9"]).build().unwrap();
        let cx = Ctx { ep: Some(ep), dht, lan: Lan::default(), ev: tx, name: "h".into(), courts: Vec::new(), device: Default::default(), seat: None, relays: true };
        let (_cmd, mut rx) = amp::unbounded_channel();
        let mut r = Room { seats: vec![None; 2], ..Default::default() };
        r.take("host", &[Pick::disc(3, 0)]);
        tokio::spawn(async move { host(&cx, r, &mut rx).await });
        let (mut said, mut tickets) = (Vec::new(), 0);
        let t = tokio::time::Instant::now();
        // failed tries at ~2 and ~6 s (`pause` doubling from 2 s)
        while t.elapsed() < Duration::from_millis(7500) {
            match ev.try_recv() {
                Ok(Event::Status(s)) if s.starts_with("No short code yet") => said.push(s),
                // each failed try takes the short code down again
                Ok(Event::Short(c)) if c.is_empty() => tickets += 1,
                _ => tokio::time::sleep(Duration::from_millis(20)).await,
            }
        }
        assert!(tickets >= 2, "the retries didn't run ({tickets} tries)");
        assert_eq!(said.len(), 1, "said again on every retry: {said:?}");
    });
}

