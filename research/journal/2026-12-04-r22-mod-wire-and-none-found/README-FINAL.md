# R22: mod/court wire time and "none found" (2026-12-04)

Follow-up to R21 (`../2026-12-04-r21-online-stage-timing/`). Same release `hst` (13:15 main), real n0 relay and mainline DHT,
one machine on a home LAN.

## Mod and court warm-up (the pack stream)
The CLI seats only disc characters, so a throwaway test (not committed, reverted) hosted a lobby whose seat is a mod
character and whose court is a court mod, with real packs from the mods folder, a real `host`/`join` on `Relay::N0`
and the real DHT, and timed the guest: seated, `Want`, first `Progress`, whole `Pack` (`net.rs` `read_packs`/`send_pack`).
Packs are the mod's files uncompressed (cap 128 MB). Installed mods: 93 characters (median 8 MB, mean 19, max 84) and
16 courts (median 65 MB, 42-79).

| path | what | result |
|---|---|---|
| direct (same machine, loopback) | pack + hash of a 20 MB character and a 42 MB court, on the host | 0.13 s together (0.35 s with an 88 MB one) |
| direct | seated with the mod's wire in the Room | 3.09 s (the same relay wait as R21's join) |
| direct | first progress after `Want` | 0.03 s (0.24 s for 88 MB) |
| direct | 20 MB character whole / 42 MB court whole | 0.04 s / 0.08 s (~500 MB/s); 88 MB: 0.43 s, court 0.17 s |
| relay only (`HST_RELAY_ONLY=1`) | host ticket with the relay in it | 1.16 / 2.32 / 1.30 s |
| relay only | seated with the wire | 0.24 / 1.18 / 3.30 s |
| relay only | first progress after `Want` | 0.08 / 0.48 / 0.38 s |
| relay only | **20 MB character whole** | **166 s and 171 s (0.12 MB/s)**; the third run was not whole at 300 s |
| relay only | 88 MB character | 0.35 s to first progress, not whole at 300 s |

Loopback says the wire itself, the pack building and the hash cost nothing (well under a second). A real internet
link between two homes was not measured (one machine only): over a direct path the time is size / link speed
(20 MB at 10 MB/s is 2 s; a 65 MB court is 6.5 s). Through the n0 relay the stream is throttled to ~0.12 MB/s: a
typical character takes ~3 minutes, a court (42-79 MB) 6-11 minutes. A guest with no direct path would not finish a
mod or court download in any lobby wait. Not timed: first sync after Start (needs a match window; the CLI's `--play`
draws the donor look).

In the app a mod named by id comes from the mod store (`Event::Pack` via `Net::want`, the HF cache) before the owner's
stream, so the stream is the fallback for a mod the guest cannot get from the store; this run covers that fallback.

## Find, none found: 5 runs on an empty network
The lobby that blocked this in R21 was gone; `hst net find` x5 saw `Found([])` three times each (seconds since sent):

| run | first | second | third (UI says "No open lobbies found") |
|---|---|---|---|
| 1 | 3.05 | 3.55 | 13.07 |
| 2 | 2.15 | 3.05 | 11.02 |
| 3 | 2.10 | 3.05 | 8.06 |
| 4 | 3.05 | 3.05 | 13.02 |
| 5 | 3.05 | 4.16 | 14.02 |

The first two are the board slots (2.1-4.2 s) and the LAN's fixed 3 s wait; the third is the DHT board lookup,
8-14 s (median 13 s). So on an empty network the player reads "None found yet: still looking..." for 8-14 s,
and the answer that decides it is the slowest, least useful lookup. Confirms R21's fix 4 (decide from slots + LAN).

## Queued
- B912: mod/court packs through the relay crawl (0.12 MB/s).
- B913: "none found" after slots + LAN instead of the 8-14 s board lookup.

## Not verified / not 1:1
- Pack stream timed with a throwaway test through `host`/`join` with real packs, not with the app's Online screen;
  the guest's disk write and mod load after the pack are not included.
- Guest and host on one machine: "direct" is loopback (no real internet speed); "relay only" is that machine's
  connection to the nearest n0 relay, three runs, one never finished the first pack in 300 s.
- The 0.12 MB/s may be the n0 public relay's rate limit or this link; not separated.
- First sync after Start not timed.
- Empty-network Find is on the real DHT with no lobby, five runs, one machine; other networks differ.
