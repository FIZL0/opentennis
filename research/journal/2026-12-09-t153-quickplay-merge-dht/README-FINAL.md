# T153: quickplay merge test race (DHT)

Task T153 makes `net::thread::merge::tests::two_lone_quickplay_lobbies_merge`
(crates/hst-base/src/net/thread/merge/tests.rs) robust. It failed in B1028a's merge gate:
"still two lobbies of one after 30 s", both hosted, neither merged. It passed when run alone.
T124 fixed a different cause (the shared session short code).

## Problem

- Reproduced: 12 copies of the test binary at once beside 16 busy-loop CPU burners: 1 of 12 failed the same way.
- Temporary prints showed: both lobbies were listed on the test's local DHT testnet, and each look saw the
  other's listing. The lower-ID side (the one that leaves) pinged the other host once. The ping failed (no
  answer within its 6 s), and the look then passed that lobby over for good. The higher-ID side never leaves
  by the rule. So both stayed alone.

## Cause

- The test puts both networks' DHT on a local testnet (TESTNETS). But the endpoint's address lookup for a bare
  endpoint ID (`DhtAddressLookup` in `endpoint`, crates/hst-base/src/net/thread.rs) was built with the default
  DHT client: the public internet mainline DHT, plus machine-wide mDNS (shared with every other test process
  and slot).
- So dialling the other host by ID depended on the internet DHT's publish/lookup timing, or on multicast, on a
  loaded machine, against the ping's wall-clock timeout.

## Fix

- thread.rs: `endpoint_on(relay, dht, mdns)`. `endpoint` calls it with the public DHT and mDNS, so players' path
  is unchanged.
- crates/hst-base/src/net/thread/warm.rs: `warm::bind_for(name, relay)`. A test network named in TESTNETS gets an
  endpoint whose ID lookups go to that testnet; one in NO_LAN gets no mDNS. Anything else binds as before.
- The network thread's `run` binds through `bind_for`.
- No timeout was widened. The test itself is unchanged.

## Verified

- After the fix: 14/14 passed (14 copies beside 18 burners), and 2 rounds of 24/24 (24 copies beside 32 burners).
  Every first ping was answered, in 1–2 ms (the 6 s ping limit is far off); each whole test took 4.3–5.5 s.
- The other test on a testnet, `a_quickplay_after_a_search_opens_a_lobby_at_once` (not in NO_LAN, so it keeps mDNS), passes too.
- hst-base `net::` tests: 106 passed. Clippy clean. wasm32 check builds.

## Not verified / not 1:1

- No original-game comparison applies: online play is ours, not in the original.
- Players' builds are unchanged: they bind as before.
- The rule that one failed ping passes a lobby over for the rest of that lobby's looks is unchanged. On a real
  network a single slow ping can still leave two lone lobbies apart. Filed as follow-up B1048.
