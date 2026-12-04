# B909: a hosted lobby is joinable at once (2026-12-04)

Problem: an online host was joinable only 5-7 s after Host (R21). Its short code waited ~3 s for the home relay, then
2-4 s for the code roll (a DHT lookup that the code is free, then the put).

## Change
- `crates/hst-base/src/net/thread.rs`, new `crates/hst-base/src/net/thread/warm.rs`:
  - A native host no longer waits for the relay. Its code goes out at once with a ticket of its direct addresses, and
    again with the relay once it is up (the existing home-relay republish, plus a republish if the relay came while the
    first put was under way).
  - The browser host (no direct address anyone can dial) and `HST_RELAY_ONLY` test runs still wait for the relay.
  - As soon as the network thread is up, the session's short code is looked up once in the background ("precheck").
    A host whose code was found free in the last 2 min only puts it out, with no lookup on the way.
  - A browser guest that reads a relay-less ticket under a short code asks again up to 3 times, 2 s apart, before it
    says the host has Relay off.
- `net.rs` CLI (`hst net`):
  - `--warm SECS`: network up and running a Find for SECS before the command, like the Clubhouse's lobby count.
  - `HST_NET_LOG=1`: the network thread's own log lines on stderr.

## Tests
- New `a_host_is_joinable_before_its_relay`: a host with relays on, whose relay never comes, must say Joinable and seat
  a guest by short code within 2 s. It fails on main ("not joinable 2 s after Host with the relay still to come") and
  passes with the change.
- `a_joined_guest_makes_a_stuck_host_joinable` now marks its host relay-first (as a browser's is) via a test-only switch.
- `hst-base` net tests: 73 pass. Web check (wasm build) passes.

## Timings
Method: release-style `hst net` runs against the real n0 relay and the mainline DHT, from a home LAN, with R21's script
(host and guest on one machine). Numbers are seconds from Host to Joinable on the script's clock.

| run set | seconds to Joinable |
|---|---|
| before (main) | 9.26, 7.41, 6.01; join by code 5.06-6.06 |
| after, cold (network started with the command) | 3.00, 2.35, 1.90, 5.06 |
| after, warm (`--warm 5`) | 0.45, 4.65, 12.01, 3.00 |
| after, warm, with logs (put alone) | 0.38, 2.0, 10.0 |

The DHT put itself varies 0.4-10 s, and this task cannot cut that. B909 puts the code out ahead while warm, so Host no
longer waits on it. On a cold host the put still decides when the code is joinable.

## Not verified / not 1:1
- Browser host and guest not run; only the wasm build was checked.
- A browser guest in the first ~3 s gets the relay-less record and retries (up to 6 s).
- On a cold host, "1-2 s" holds only part of the time, since the DHT put (0.4-10 s) still decides; the pre-put helps
  only when warm.
- Online is our addition, so there is no original to match.
- One join failed in a run because the CLI reads an all-digit short code ("6953") as a player count. A CLI quirk, not
  this change.

## Review notes
- A browser joining a native host with Relay off now asks for the code's record 3 more times (2 s apart) before
  "That host has Relay off": about 6 s slower to say so, in a case that needs a browser guest and a relay-off host.
- A code found free by the precheck is put out without a second lookup for 2 min after it: someone else taking that
  exact code in between is as unlikely as the browser's unchecked codes (B527, ~1 in 1M per open lobby).
