//! B909: the network kept warm for the moment the player hosts. As soon as the network is up, this session's short
//! code is looked up once in the background (`precheck`), so hosting a lobby later only has to put the code out (no
//! lookup on the way).
//!
//! B907: and once it's found free, put out at once with this endpoint's ticket (`precheck` with an endpoint), so a
//! lobby hosted later is joinable by its code the moment it opens: the host only republishes its current ticket. Kept
//! warm while the menu searches (`refresh`). Nobody is sent the code before a lobby shows it: only a guest holding
//! it from this machine's earlier lobby can dial the record while nothing is hosted, and is refused as before.

use super::*;

/// How long a look at the session code counts as current: a code someone else wrote since is as unlikely as a
/// fresh code clashing (one of ~1M).
const PRECHECK_FRESH: Duration = Duration::from_secs(120);

/// The session code looked at, when, and whether this session may put it out (nobody else's live lobby has it).
static PRECHECK: std::sync::Mutex<Option<(String, n0_future::time::Instant, bool)>> = std::sync::Mutex::new(None);

/// B907: how long a code put out ahead counts as out (its record lives `STALE`, 150 s).
const PUT_FRESH: Duration = Duration::from_secs(100);

/// B907: the session code put out ahead, the endpoint its ticket dials and when (a network started again after an
/// online quit is a new endpoint), one per endpoint: one endpoint's put never stands in for another's.
static PUT: std::sync::Mutex<Vec<(String, EndpointId, n0_future::time::Instant)>> = std::sync::Mutex::new(Vec::new());

/// B907: the looks ahead (and their puts) under way, by the endpoint they put out (None: a look only).
static WARMING: std::sync::Mutex<Vec<Option<EndpointId>>> = std::sync::Mutex::new(Vec::new());

/// Looks this session's short code up in the background (native only: the browser never checks, `roll`); B907: with
/// an endpoint `ep`, a free code is then put out with its ticket (after its home relay, if `relays`, for up to 10 s,
/// so a browser can dial it).
pub(in crate::net) fn precheck(dht: &Dht, ep: Option<&Endpoint>, relays: bool) {
    let ep = ep.filter(|e| !relay_first(e)).cloned();
    let key = ep.as_ref().map(|e| e.id());
    if cfg!(target_arch = "wasm32") || WARMING.lock().unwrap().contains(&key) {
        return;
    }
    WARMING.lock().unwrap().push(key);
    let (dht, code) = (dht.clone(), session_code());
    n0_future::task::spawn(async move {
        look_ahead(&dht, code, ep, relays).await;
        WARMING.lock().unwrap().retain(|k| *k != key);
    });
}

async fn look_ahead(dht: &Dht, code: String, ep: Option<Endpoint>, relays: bool) {
    let t = n0_future::time::Instant::now();
    let free = match n0_future::time::timeout(Duration::from_secs(15), lookup(dht, &code)).await {
        Ok(Ok(Some((rec, seq)))) => !fresh(seq) || session_wrote(&rec),
        Ok(Ok(None)) => true,
        // unread: the roll checks it as before
        _ => return,
    };
    bevy::log::info!("short code {code} looked at ahead in {:?}: {}", t.elapsed(), if free { "free" } else { "taken" });
    *PRECHECK.lock().unwrap() = Some((code.clone(), n0_future::time::Instant::now(), free));
    let Some(ep) = ep.filter(|_| free) else { return };
    if relays {
        let _ = n0_future::time::timeout(Duration::from_secs(10), ep.online()).await;
    }
    let ticket = code_ticket(&ep, None);
    match n0_future::time::timeout(ROLL_CAP, publish_code(dht, code.clone(), &ticket)).await {
        Ok(Ok(_)) => {
            bevy::log::info!("short code {code} put out ahead in {:?}", t.elapsed());
            let mut put = PUT.lock().unwrap();
            put.retain(|(_, id, at)| *id != ep.id() && at.elapsed() < PUT_FRESH);
            put.push((code, ep.id(), n0_future::time::Instant::now()));
        }
        r => bevy::log::info!("short code {code} not put out ahead: {:?}", r.map(|r| r.err())),
    }
}

/// B907: while the menu searches (each Find), the code put out ahead again once it's a `REPUBLISH` old, so it's
/// still out when the player hosts.
pub(in crate::net) fn refresh(dht: &Dht, ep: Option<&Endpoint>, relays: bool) {
    let due = !PUT.lock().unwrap().iter().any(|(_, id, at)| Some(*id) == ep.map(|e| e.id()) && at.elapsed() < REPUBLISH);
    if due {
        precheck(dht, ep, relays);
    }
}

/// B907: whether `code` was put out ahead lately with endpoint `ep`'s ticket (one still under way isn't waited for:
/// the host puts the code out itself, the same record).
pub(in crate::net) async fn put_out(code: &str, ep: &Endpoint) -> bool {
    PUT.lock().unwrap().iter().any(|(c, id, at)| c == code && *id == ep.id() && at.elapsed() < PUT_FRESH)
}

/// Tests: whether a look ahead (and its put) for endpoint `ep` is still under way.
#[cfg(test)]
pub(in crate::net) fn warming(ep: &Endpoint) -> bool {
    WARMING.lock().unwrap().contains(&Some(ep.id()))
}

/// Tests: held by a test that changes this session's short code, and by one that needs it to stay the same.
#[cfg(test)]
pub(in crate::net) static SESSION_CODE_HELD: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Whether `code` was looked at ahead, lately, and found free: the host puts it out at once.
pub(in crate::net) fn prechecked_free(code: &str) -> bool {
    PRECHECK.lock().unwrap().as_ref().is_some_and(|(c, at, free)| c == code && *free && at.elapsed() < PRECHECK_FRESH)
}

/// Whether a host's code waits for its home relay before it goes out: in the browser (no direct address anyone can
/// dial) and with direct UDP off (`HST_RELAY_ONLY`, testing). Elsewhere it goes out at once with the direct addresses.
pub(in crate::net) fn relay_first(ep: &Endpoint) -> bool {
    #[cfg(test)]
    if RELAY_FIRST.lock().unwrap().contains(&ep.id()) {
        return true;
    }
    let _ = ep;
    cfg!(target_arch = "wasm32") || std::env::var_os("HST_RELAY_ONLY").is_some()
}

/// Tests: the endpoints whose code waits for a relay as a browser host's does.
#[cfg(test)]
pub(in crate::net) static RELAY_FIRST: std::sync::Mutex<Vec<EndpointId>> = std::sync::Mutex::new(Vec::new());

/// Whether `ticket` (a code's record) carries a relay.
pub(in crate::net) fn ticket_has_relay(ticket: &str) -> bool {
    ticket.parse::<EndpointTicket>().is_ok_and(|t| EndpointAddr::from(t).relay_urls().next().is_some())
}

/// B907: how lately a listed host must have answered a ping for Quickplay to try it from the menu's last search (a
/// Find pings each listed host again after `PING_AGAIN`).
const UP_FRESH: Duration = Duration::from_secs(120);

/// B907: the listed hosts (their listing IDs) that answered a ping, and when.
static UP: std::sync::Mutex<Vec<(String, n0_future::time::Instant)>> = std::sync::Mutex::new(Vec::new());

/// B907: listed host `id` answered a ping.
pub(in crate::net) fn answered(id: &str) {
    let mut up = UP.lock().unwrap();
    up.retain(|(i, at)| i != id && at.elapsed() < UP_FRESH);
    up.push((id.to_string(), n0_future::time::Instant::now()));
}

/// B907: the lobbies in `list` whose host answered a ping lately.
pub(in crate::net) fn up_only(list: &[Listing]) -> Vec<Listing> {
    let up = UP.lock().unwrap();
    list.iter().filter(|l| up.iter().any(|(i, at)| *i == l.id && at.elapsed() < UP_FRESH)).cloned().collect()
}

/// The network thread's DHT client: tests point a network named in `TESTNETS` at a local testnet.
pub(in crate::net) fn dht_for(name: &str) -> Result<Dht, String> {
    #[cfg(test)]
    if let Some((_, b)) = TESTNETS.lock().unwrap().iter().find(|(n, _)| n == name) {
        return Dht::builder().bootstrap(b).build().map_err(|e| e.to_string());
    }
    let _ = name;
    Dht::client().map_err(|e| e.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
type Mdns = Option<MdnsAddressLookup>;
#[cfg(target_arch = "wasm32")]
type Mdns = ();

/// The network thread's endpoint (`bind`). T153: tests' networks named in `TESTNETS` look up bare endpoint IDs on
/// that testnet, and those in `NO_LAN` have no mDNS, so dialling a lobby by its ID needs nothing outside the test
/// (the public DHT, other processes' mDNS).
pub(in crate::net) async fn bind_for(name: &str, relay: &Relay) -> Result<(Option<Endpoint>, Mdns), String> {
    #[cfg(all(test, not(target_arch = "wasm32")))]
    let testnet = TESTNETS.lock().unwrap().iter().find(|(n, _)| n == name).map(|(_, b)| b.clone());
    #[cfg(all(test, not(target_arch = "wasm32")))]
    if let Some(b) = testnet {
        let mut dht = Dht::builder();
        dht.bootstrap(&b);
        return super::endpoint_on(relay, Some(dht), !no_lan(name)).await.map(|(ep, m)| (Some(ep), m));
    }
    let _ = name;
    super::bind(relay).await
}

/// Tests: networks (by their player name) whose DHT is a local testnet's (its bootstrap nodes).
#[cfg(test)]
pub(in crate::net) static TESTNETS: std::sync::Mutex<Vec<(String, Vec<String>)>> = std::sync::Mutex::new(Vec::new());

/// Tests: whether the network named `name` hears no LAN lobbies (in `NO_LAN`: other tests' lobbies share mDNS, and a
/// search would try them).
pub(in crate::net) fn no_lan(name: &str) -> bool {
    #[cfg(test)]
    return NO_LAN.lock().unwrap().iter().any(|n| n == name);
    #[cfg(not(test))]
    {
        let _ = name;
        false
    }
}

/// Tests: networks (by their player name) that hear no LAN lobbies.
#[cfg(test)]
pub(in crate::net) static NO_LAN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
mod tests;
