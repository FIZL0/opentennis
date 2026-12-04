//! B909/B907: the network kept warm for the moment the player presses Online. As soon as the network is up, this
//! session's short code is looked up once in the background (`precheck`), so hosting a lobby later only has to put
//! the code out (no lookup on the way, and the DHT already knows the nodes nearest the code); and the lobbies the
//! last search found are kept (`seen`), so a quick match can join one of them, or host at once, without searching
//! again first.

use super::*;

/// How long a look at the session code counts as current: a code someone else wrote since is as unlikely as a
/// fresh code clashing (one of ~1M).
const PRECHECK_FRESH: Duration = Duration::from_secs(120);

/// The session code looked at, when, and whether this session may put it out (nobody else's live lobby has it).
static PRECHECK: std::sync::Mutex<Option<(String, n0_future::time::Instant, bool)>> = std::sync::Mutex::new(None);

/// Looks this session's short code up in the background (native only: the browser never checks, `roll`).
pub(in crate::net) fn precheck(dht: &Dht) {
    if cfg!(target_arch = "wasm32") {
        return;
    }
    let (dht, code) = (dht.clone(), session_code());
    n0_future::task::spawn(async move {
        let t = n0_future::time::Instant::now();
        let free = match n0_future::time::timeout(Duration::from_secs(15), lookup(&dht, &code)).await {
            Ok(Ok(Some((rec, seq)))) => !fresh(seq) || session_wrote(&rec),
            Ok(Ok(None)) => true,
            // unread: the roll checks it as before
            _ => return,
        };
        bevy::log::info!("short code {code} looked at ahead in {:?}: {}", t.elapsed(), if free { "free" } else { "taken" });
        *PRECHECK.lock().unwrap() = Some((code, n0_future::time::Instant::now(), free));
    });
}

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

#[cfg(test)]
mod tests;
