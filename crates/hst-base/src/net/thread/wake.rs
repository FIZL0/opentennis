//! B951: the endpoint told when the network may have changed under it (the app back in the foreground: iOS takes a
//! suspended app's sockets away, so its relay connection kept failing until a relaunch), and its home relay's state
//! logged as it changes, so a bug report's log shows why the relay is or isn't up.

use super::*;

/// Poked by [`super::super::network_maybe_changed`]; one stored poke wakes the next wait.
pub(in crate::net) static POKE: tokio::sync::Notify = tokio::sync::Notify::const_new();

/// Until `ep` closes: each poke has it look at the network again (rebinding its sockets, a fresh net report and relay
/// connection), and each change of its home relay's state goes to the log.
pub(in crate::net) fn watch(ep: &Endpoint) {
    let ep = ep.clone();
    n0_future::task::spawn(async move {
        let mut status = iroh::Watcher::stream(ep.home_relay_status());
        let closed = ep.closed();
        tokio::pin!(closed);
        let mut last = String::new();
        loop {
            tokio::select! {
                _ = &mut closed => return,
                _ = POKE.notified() => {
                    bevy::log::info!("network may have changed: the endpoint looks again");
                    ep.network_change().await;
                }
                s = status.next() => {
                    let Some(s) = s else { return };
                    let line = said(&s);
                    if line != last {
                        bevy::log::info!("home relay: {line}");
                        last = line;
                    }
                }
            }
        }
    });
}

/// A home relay state in a log line: each relay, connected or its last error.
fn said(s: &[iroh::endpoint::RelayStatus]) -> String {
    if s.is_empty() {
        return "none picked".into();
    }
    s.iter()
        .map(|r| match (r.is_connected(), r.last_error()) {
            (true, _) => format!("{} connected", r.url()),
            (false, Some(e)) => format!("{} not connected ({e})", r.url()),
            (false, None) => format!("{} connecting", r.url()),
        })
        .collect::<Vec<_>>()
        .join(", ")
}
