# B912: mod and court packs stream only over a direct path (2026-12-04)

Problem: R22 (`../2026-12-04-r22-mod-wire-and-none-found/`) measured that a mod or court pack streamed through the n0
relay (no direct path between the two machines) crawls at about 0.12 MB/s. A 20 MB character took 166-171 s, an 88 MB
one never finished in 300 s, and courts are 42-79 MB. A mod named by id is already fetched from the mod store first
(`Net::want`, unchanged). The owner's stream was only the fallback, and over a relay it never finished inside a lobby
wait.

## Change
- New `crates/hst-base/src/net/thread/pack_path.rs`. Before streaming a pack, the sender waits up to 10 s for the
  connection's selected path to be direct. Hole punching usually gets through within a few seconds of joining. The
  sender is the host (for its own mod or a passed-on one), or a guest for its own mod that the host asked for.
  - Direct: the pack streams as before.
  - Not direct: the sender sends a new `Msg::NoPack(hash)` instead.
- The host passes a guest owner's `NoPack` on to everyone waiting for that mod. It is only accepted from the mod's
  owner. The host's own game gets it too, as `Event::NoPack`. A guest that hears `NoPack` from the host raises
  `Event::NoPack` the same way.
- The menu (`no_pack` in `mod_fetch.rs`, plus an arm in `events.rs`):
  - The wait ends. The mod plays as its stand-in: a character's base character, or a standard court.
  - The lobby's Ready goes out.
  - The status line says the mod isn't on the mod store, and that the connection to its owner goes through a relay
    (too slow).
  - A refusal for a mod nobody is waiting for changes nothing.
- The wait is shown as before: the seat's note "Downloading this mod..." or its percent, and the lobby's per-player
  download percent (M122/B537). The wait now ends after 10 s at most when there is no direct path, instead of minutes.
- Crossplay's game-data stream (M171) is unchanged. It is not a mod pack.

## Measurements
Before, with a 2 MB pack streamed through n0's public relay to a receiver with no direct path. This is the ignored
test `net::thread::pack_path::tests::n0_relay_pack_rate`, run with `--ignored`:
- 2 MB in 16.7 s, which is 0.12 MB/s and matches R22. The path reported Relayed.

After, on the same connection:
- `direct_within` reports no direct path within the wait, so the pack is refused (`NoPack`) instead of streamed.

## Tests
- `packs_wait_for_a_direct_path`: a LAN connection streams at once, in under 2 s. A connection through a local test
  relay is refused after the full wait.
- Menu test `mod_fetch::no_pack_tests::a_mod_that_cant_come_plays_as_its_stand_in`.
- The existing mod-pack network test (direct, local) still passes.

## Not verified / not 1:1
- Not tried in the real menus between two homes. The relay path was tested with iroh's local test relay, plus one
  real-relay speed probe on one machine.
- A path that would only turn direct after 10 s gets the stand-in. A path that falls back to the relay mid-stream still
  crawls, because the check is made once, before streaming.
- The 10 s wait is a choice, not measured across many networks.
- Browser players connect through the relay, not their WebRTC LAN link. So a pack to or from a browser over the
  internet is now always refused. The browser had no pack channel on its LAN link anyway.
- An older build that doesn't know `NoPack` won't be in the same lobby (build check). Not tried.
- Online mod transfer is the remaster's own feature. There is no original-game behaviour to match.

## Review
A fresh spec review was started on the diff and brief, but the session hit its context limit before its findings came back; none were applied. Review it again before trusting the edge cases above.
