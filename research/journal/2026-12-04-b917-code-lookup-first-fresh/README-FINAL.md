# B917: joining by code takes the first fresh answer (2026-12-04)

Problem: joining a lobby by its short code took 3-20 s on the real DHT. The lookup waited for the DHT's whole
most-recent query: n0-mainline's get_mutable_most_recent drains every node's answer before it returns.

## Change
- `crates/hst-base/src/net.rs`:
  - A code's lookup for joining (`resolve`, and the code page's peek in `thread.rs`) reads the DHT's answers as they
    arrive and takes the first fresh one (written under STALE = 150 s ago).
  - The code server (own relay, else relay.pkarr.org, via relay_get) is asked at the same time. Its answer wins if it
    is fresh first.
  - With no fresh answer, the newer of the two is used once both are in. An error only if neither could be read.
  - Board slot reads and the host's code-taken check still use the full most-recent query: they need the newest
    listing, not just a live one.
- `crates/hst-base/src/net/code_lookup_tests.rs`, new:
  - `first_fresh_answer_wins_without_waiting_for_the_query`: a stream that never ends after a fresh answer; returns
    within 1 s.
  - `no_fresh_answer_gives_the_newest`.

## Tests
- `hst-base` net tests: 78 pass.

## Timings
Method: release `hst net host` and `hst net join <code>` on the real n0 relay and mainline DHT, from a home LAN, both
processes on one machine. Numbers are seconds from the join command to seated.

| case | before | after |
|---|---|---|
| cold guest (network just started) | 3.15, 3.15, 3.15 (lookup 3.1 s) | 3.15, 3.20, 3.15 |
| warm guest (`--warm 6`, network up 6 s, as when the menu has been open) | 7.06, 4.05, 8.06 | 0.10, 0.15, 0.10 |

The cold 3 s is the fresh DHT node's start-up, not the query: the host's own ahead check of its code also takes 3.0 s.
This change leaves it alone.

## Not verified / not 1:1
- Not run through the game's menus by eye (CLI only).
- A cold guest's first lookup still waits ~3 s for the DHT node to start. That is outside the query. A guest whose
  menu has been up a few seconds does not see it.
- The first fresh answer may be an older, still-fresh record of the same code (e.g. B909's first, direct-addresses-only
  put). Fine for a native guest. The browser still asks again for a ticket with a relay (existing loop).
- Nothing to match against the original: online is ours.

## Review
- Fixed: with the DHT's answer in and nothing fresh, a refusing code server (it asks again on 429) held the lookup to
  the caller's timeout and the DHT's stale record was lost ("didn't answer" instead of "stopped answering N minutes
  ago"). The server now gets 3 s more after the DHT answers. Warm join after the fix: 0.15 s.
- Kept: the code page's peek uses the same lookup (it is the first half of joining by code). Native lookups now also
  ask the code server, as the brief says; dropped as soon as a fresh answer is in.
