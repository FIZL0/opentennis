# B907: the lobby is ready the moment the player presses Online (2026-12-04)

Problem: after the player chose Online, a host was joinable 2-12 s after Host, and Quickplay waited out a 3 s LAN
search then hosted, or dialled a listing whose host had left (a 30 s timeout each). Warm-up was only the Clubhouse's
lobby count (M203).

## Change
- `crates/hst-base/src/net/thread.rs`, new `crates/hst-base/src/net/thread/warm.rs`:
  - Warm-up stays on the Clubhouse's lobby count (M203): with the Online party chosen on the main menu, the network
    starts and searches every 30 s. No new menu trigger. The list-style home (`HST_MAIN_STYLE=list`, `home.rs`) gets
    no warm-up (dev style).
  - The network thread keeps the last search's list, and Quickplay's own, with their times. Quickplay picks from a
    list under 45 s old. It tries only lobbies whose host answered that search's ping in the last 2 min (a listing
    lingers on the DHT after its host leaves). With none fitting, it opens a lobby at once. With no recent search, its
    own search is cut at 3 s (the LAN wait), then it hosts. A lobby found later shows in the menu's next search. Two
    lone Quickplay hosts merging is filed as B918.
  - The session short code is looked up ahead, as B909 did. Now, found free, it is also put out ahead with the
    endpoint's ticket: after its home relay, up to 10 s, so browsers can dial it. It is put again each minute while the
    menu searches. Host then says Joinable at once and republishes its current ticket behind it. Keyed by endpoint, so
    a network restarted after an online quit is a new endpoint.
  - Decision: this writes a DHT record for a machine not hosting yet. Nobody holds the code until a lobby shows it, so
    nobody dials it. Cost: one lookup and one put a minute while the Online party is chosen.
  - Join: the wait for the home relay (up to 10 s) moved from before the code's lookup to after it. The lookup now runs
    while the relay connects (R21 saw a ~3 s wait before the lookup). In the runs below, the dial followed the lookup
    within 0.05 s.

## Tests
- `warm/tests.rs`, test-only: a network can be pointed at a local DHT testnet by its player name.
  - `a_quickplay_after_a_search_opens_a_lobby_at_once`: lobby in 20 ms. With the warm list switched off (main's
    behaviour) it fails at 3.0 s.
  - `a_warmed_host_is_joinable_at_once`: 21 ms. It also passes on B909's code, since puts on a local testnet take
    milliseconds. The real-network timings below are the proof for hosting.
  - `quickplay_tries_only_hosts_that_answered`.
- `hst-base` net tests: 76 pass. `hst online`: 141 pass. Web check passes.

## Timings
Method: release `hst net` runs against the real n0 relay and the mainline DHT, from a home LAN, both processes on one
machine. Numbers are seconds from the command on the script's clock.

| case | seconds |
|---|---|
| Host, menu up 8 s (`--warm 8`), to Joinable | 2.05, 0.05, 0.05 |
| before (B909, warm 5 s), to Joinable | 0.45, 4.65, 12.01, 3.00 |
| cold guest, join by code to seated | 3.15, 3.15, 8.06 (lookup 3.05-7.96; dial 0.05) |
| warm guest (6 s), join by code to seated | 5.06, 11.06, 20.07 (all in the DHT lookup) |
| Quickplay alone, menu up 8 s, to lobby | no lobby in 40 s (two runs: dead listings); after the filter 0.05, 0.05 |
| Quickplay, live warm host open, menu up 8 s, to joined | 0.05, 0.05 (before the filter); 0.05, 0.05, 0.05 (after) |

Put-ahead logs: the code was looked up ahead in 2.2-4.0 s, and put out ahead at 4.5-10.0 s after the network started.

## Not verified / not 1:1
- Not run through the real game's menus (Clubhouse, Online, Match) by eye. The CLI's `--warm` mimics the lobby count's
  searches. Nothing to match against the original: online is ours.
- Joining by code is still slow, 3-20 s, because of the DHT's most-recent query. Outside this task's files: filed as
  B917. The brief's "joinable by others in under 1 s" is met on the host's side (Joinable 0.05 s). A Quickplay join
  dials by endpoint, not by code.
- With the menu up for less than the put ahead takes (lookup, relay and put: 4.5-10 s here), Host puts the code out
  itself as B909 did (run 1, measured before the review fix, waited 2.05 s for the put ahead instead).
- A listed host that answered a ping up to 2 min ago but has left since is still tried, with a 30 s dial. A listed live
  host whose ping has not come back yet is skipped; Quickplay hosts instead.
- The browser sends no put ahead (as B909: it never checks codes). Its Quickplay uses the warm list the same way, with
  its pings going over the relay.
- Two players pressing Online together with no lobby each host alone: filed as B918.

## Review
- Fixed: Host waited up to 5 s for a put ahead still under way; it now puts the code out itself at once (B909's path).
- Fixed: the module note said the early record is never dialled; a guest holding the code from an earlier lobby can
  dial it and is refused, as before.
- Kept: the join's relay wait after the lookup (the relay connects on its own meanwhile); the ping filter (dead
  listings cost 30 s); the 3 s cold search; a lobby found later while hosting: B918.
