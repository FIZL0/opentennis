# B951: iPhone relay trouble while hosting Online

An iPhone on build 2.0.1 (Relay n0) kept saying it couldn't connect to the relay while hosting an Online lobby. Other
players connected Direct fine. The iOS bug reports had no log, only about.txt (mods and settings) and recordings.

## What was found

- On native, the host's lobby messages that name a relay are the short-code ones: "No short code yet (retrying:
  couldn't reach the code server (relay.pkarr.org: …))", sent on every retry (2, 4, 8 … 30 s), and "Others may not find
  this lobby: … Trying again in 60 s.", sent on every republish miss after the first. The browser-only "Waiting for a
  relay to put the code online" came every 30 s. So an unreachable code server or relay repeats its message forever.
- Reproduced with a new host test, `crates/hst-base/src/net/relay_trouble_tests.rs`
  (`a_code_that_cant_go_out_is_said_once`): DHT bootstrapped to a dead port, code servers made unreachable by a
  test-only per-endpoint switch in relay_put. On main the line was said 2 times in 7.5 s (3 in 20 s). Before and after
  outputs are in `context/b951/before.txt` and `context/b951/after.txt` (main checkout's context/).
- The bug report test `bug_record/tests.rs` `report_carries_the_log` failed on main: "no log in the report".
- Two real iOS reports stamped 2026-12-06 UTC (build 2.0.1, 67baf85) were checked: about.txt plus 5 .hstrec, no log.
- iOS root cause: not reproduced, no iPhone here. Most likely: iOS takes a suspended app's sockets away, and nothing
  told iroh to look again on return (`Endpoint::network_change` was never called anywhere).
- Ruled out as likely: DNS (iroh's resolver reads Apple's SystemConfiguration), and HTTPS/TLS (reqwest uses
  rustls-platform-verifier; mod downloads work on the same phone).

## Changes

- Short-code retry, republish miss and browser relay wait: each is said once per outage. Retries continue quietly
  (each still logged). The wording now ends "The game keeps trying".
- New `net/thread/wake.rs`: on iOS UIApplicationDidBecomeActive, `net::network_maybe_changed()` pokes the endpoint to
  call `network_change()` (rebinds sockets, fresh net report, relay reconnect). It also logs each change of the home
  relay's state: "home relay: <url> connected / not connected (<error>) / none picked".
- iOS log filter adds `iroh::net_report=debug` and `iroh::socket::transports::relay=debug`. iOS keeps the previous
  launch's log as hst-log-previous.txt.
- Bug reports include the last 512 KB of hst-log.txt and hst-log-previous.txt from the log folder. The folder is
  registered at launch in main.rs for iOS, Android and desktop, and is the data folder otherwise.
- Checked builds: desktop, aarch64-apple-ios (hst-base, hst), wasm32 (hst-base).

## Not verified / not 1:1

- The iOS relay failure itself was not reproduced or tested on a device. The foreground `network_change` fix is the
  likely cause, but unproven. The next iOS bug report's log (now included) will show the relay state if it persists.
- Android does not call `network_maybe_changed` on resume. Out of scope: Android wasn't reported.
- Gameplay 1:1: not applicable (network and menu messages and bug reports only).

reproduced: no (for the iPhone relay failure; the repeated message and the missing log were reproduced by the tests
above).

## What to try on the iPhone

1. Host an Online lobby, switch to another app for a minute, then come back. Does the relay message go away?
2. If it doesn't, Settings > Save Bug Report and send it. It now includes the log.
