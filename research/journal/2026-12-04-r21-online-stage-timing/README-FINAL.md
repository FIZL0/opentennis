# R21: Online stage timing (2026-12-04)

Method: the release `hst` built from main (13:15), `hst net find|host --bots|join <code>` against the real n0 relay,
the mainline DHT and the pkarr relays, from a home LAN (`eno1`) with a live lobby ("Fizlo", a real game on the same
LAN/DHT). Every line is seconds since the command was sent (the CLI's own clock). Script: `research/journal/2026-12-04-r21-online-stage-timing/scripts/r21_join_run.sh`
(host + guest on one machine; runs 6-7 with `HST_RELAY_ONLY=1`, all traffic through the relay; run 8 joins by the
host's ticket instead of the short code). Raw logs in `context/r21/` (not committed). 5 Find runs, 5 + 2 host/join
runs by code, 1 by ID.

## Pressing Online (bind)
`Online.` comes at 0.05 s: bind no longer waits for a home relay (B224). The relay connects later, in the
background: **1.25-1.30 s** (relay-only runs) to **3.05 s** (every direct run, 8 of 8: looks like the net-report probe
timeout, not a network cost). Nothing the screen shows waits for it, except host and join below.

## Find (a lobby exists), 5 runs
| answer | s |
|---|---|
| LAN list (fixed `LAN_WAIT` sleep; carried the live lobby, so mDNS had heard it long before) | 3.05 in 5/5 |
| board slots (short-code slots, DHT reads) | 4.00-4.15 (run 1: 5.0) |
| first host probed (`Pinged`, `PING_SETTLE` 1.2 s inside) | 4.25 |
| DHT board (`get_peers` + one get per lobby) | 13.0 / 8.0 / 11.0 / 8.1 / 17.0 (runs 1-5) |

First lobby on screen: **3.05 s**. All lookups finished (the UI's `finding` counter hits 0): **8-17 s, median 11 s**.

## Find, none found
The live lobby could not be removed from this network, so there is no empty-list run. The UI (`online.rs`
`Event::Found`) says "No open lobbies found" only when the third answer has come, i.e. at the DHT board's finish
(8-17 s, median 11 s, same lookups as above): an empty network waits for the slowest, never-needed lookup. Until then
it says "None found yet: still looking..." (after the LAN's 3.05 s).

## Join by short code, guest (7 runs; direct 5, relay-only 2)
| stage | direct | relay-only |
|---|---|---|
| bind, `Online.` | 0.05 | 0.05 |
| waits for the home relay (`join_in`: `ep.online()`, cap 10 s) before anything else | **3.05-3.10** | 1.25-1.30 |
| short-code lookup (DHT) | 1.9 | 1.8-2.7 |
| connect + hello + `Room` | 0.05 (direct); `Me`/`Room` +0.1 | 0.1 |
| total to seated in the lobby | **5.06** (5/5) | 3.15 / 4.15 |
By ticket (ID): 3.10 s (relay wait, no lookup).
Seated to `Start`: ~4 s, the lobby countdown (`COUNTDOWN_MS`), not a delay.

## Host: "host a lobby" to listed and joinable (7 runs)
| stage | s |
|---|---|
| lobby, room, local code and a first ticket (no relay yet) | 0.05 |
| ticket with the home relay in it (`Code` again) | 3.05 (direct) / ~1.3 (relay-only) |
| short code checked and published on DHT + pkarr (`roll`), then `Short` + `Joinable` | **4.96, 6.01, 7.26, 5.36, 7.01** direct (median 6.0); 4.0, 3.4 relay-only |
So a lobby is listed and joinable **5-7 s** after Host. Of that, ~3 s is waiting for the home relay and 2-4 s the
code roll (a read of the slot/DHT for a free code, then the put).
The first listing broadcast (board slot / DHT `announce`) rides behind the same wait.

## Mod and court warm-up
Not measured: the CLI sends no mods or courts (`--play` uses the donor look), so there is no pack/court stream to
time. Reading the code, `Hello` carries `courts` and a manifest; the host streams packs after `Room` (`read_packs`),
off the path to "sitting in the lobby". Needs its own run with a modded lobby (queued).

## Biggest delays and fixes
1. **Join waits for the home relay before it looks the code up (3 s direct).** The lookup is DHT-only and the ticket
   already holds direct addresses. Fix: run `ep.online()` and the short-code lookup together; connect once the ticket
   is in; wait for the relay only if the direct dial fails. Saves ~3 s of 5.
2. **Host is not joinable until the relay is up (3 s) and the code is rolled (2-4 s).** Fix: publish a ticket with
   direct addresses on the DHT as soon as the lobby exists (LAN and direct guests can join at ~1-2 s), then republish
   with the relay once it's up; and roll the code from a slot read done while the relay connects.
3. **Find shows its first lobby at a fixed 3 s (LAN_WAIT)**, though mDNS has usually answered in well under a second.
   Fix: send `Found` as the LAN hears a host, and let the sleep only finish the search.
4. **Find's DHT board lookup finishes at 8-17 s and decides "none found".** Fix: cap the board lookup (~6 s) or
   count the slots' answer (4 s) as enough for "none"; keep the board filling in quietly after.

## Not verified / not 1:1
- No "none found" run (a live lobby was on the network); inferred from the code.
- Mod/court wire warm-up not timed (CLI has no mods); first-sync after Start not timed.
- One machine and one home network; guest and host on the same machine (relay-only runs force the relay path, but
  RTT to the relay is a home connection to the nearest n0 relay). The browser and phones were not measured.
- The 3.05 s relay-online figure comes from the CLI's events, not iroh's own logs.
