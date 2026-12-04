# B920: online mod packs: late direct paths, relay fallbacks, shared mods, honest status (2026-12-04)

Problem: B912 (`../2026-12-04-b912-mod-packs-direct-only/`) left gaps in its own "Not verified" list:
- A link that starts over the relay and turns direct after the 10 s wait kept the stand-in for the whole lobby.
- A stream whose path fell back to the relay mid-send kept crawling.
- When two seats share a mod, only the first owner was asked.
- The status line always blamed "your connection to its owner", even when the relayed leg was the owner's link to
  the host. It also said "isn't on the mod store" even when the store couldn't be reached.

## Change
- Sender (`pack_path::offer` / `when_direct` in `crates/hst-base/src/net/thread/pack_path.rs`):
  - Waits up to 10 s for a direct path, as in B912.
  - Streams in 64 KB chunks and checks the path between chunks. If the path stops being direct mid-send, the stream
    is reset (the receiver drops the partial pack) and `NoPack` is sent.
  - After a refusal (either kind), keeps watching the path for up to 10 more minutes (`LATE_WAIT`). If it turns
    direct, the pack streams. Closing the connection ends the watch at once.
  - `NoPack` is sent only once per offer.
- No pack streams while a match is on. A process-wide flag is set when the network thread reports a match start and
  cleared back in the lobby or a new lobby, so a late pack never takes bandwidth from a match.
- Host (`pack_path::Refusals`, `ask`, `none`):
  - Records which owners refused a mod and who was told.
  - On a refusal from one owner, uses its own copy if one of its own seats or CPUs has the same mod. Otherwise asks
    the next guest owner of that mod. Only when none are left are the waiting guests told.
  - A later ask for a mod that every owner refused is answered with `NoPack` at once, with no new 10 s wait.
  - Those told take the pack if it arrives late.
  - An owner that comes back on a new connection is asked again: its refusals are forgotten.
- `Msg::NoPack` and `Event::NoPack` now carry `theirs`. It is true when the relayed leg is the owner's link to the
  host (a guest waiter hears this when the host passes on an owner's refusal), and false for the receiver's own link.
- `modstore::fetch_looks` now says whether the store was unreachable (no answer, list fetch failed, or a candidate's
  download failed), or whether the store simply doesn't have those looks. `Net::want` sends a new `Event::StoreDown(h)`
  before it falls back to the owner.
- Menu (`mod_fetch.rs`):
  - The status line says "the mod store couldn't be reached" or "it isn't on the mod store", and "its owner's
    connection to the host" or "your connection to its owner", as the facts require.
  - A mod on its stand-in because there was no direct path takes a late pack. The status reads "A mod's files came
    after all (a direct connection was found)." This works until the match starts; after that the stand-in stays.
  - The two new sets are cleared when a new lobby opens.

## Decisions
- "Ask again" is done by the owner pushing the pack once its path turns direct, not by the waiter re-asking. The
  waiter can't see the owner-to-host leg; the sender can see its own path.
- The wire message changed shape (`NoPack` now carries `theirs`). The build check keeps older builds out of the
  lobby, so no mixed-version lobby can misread it.
- Files beyond the brief's list were needed for the status text: `net.rs`, `modstore.rs`, `events.rs`, `online.rs`.

## Tests
All pass.
- hst-base `pack_path` tests:
  - `packs_wait_for_a_direct_path` (from B912), using the local test relay.
  - `a_relayed_link_that_turns_direct_brings_the_pack` (iroh's local test relay): the connection starts Relayed, turns
    direct by hole punching, and the pack streams whole.
  - `a_late_direct_path_still_brings_the_pack`: the path is faked to turn direct 1 s after the wait. Result: `NoPack`
    once, then the whole pack.
  - `a_stream_that_falls_back_stops_and_says_so`: the path is faked to drop after two chunks. Result: the stream is
    reset, the receiver gets nothing, and `NoPack` is sent once.
  - `a_shared_mod_asks_the_other_owner_first`.
- hst menu tests, `no_pack_tests`: the existing test, plus `a_refusal_says_which_link_and_why_the_store_missed` and
  `a_late_pack_replaces_the_stand_in`.

## Review
A fresh spec review of the diff found these gaps, all fixed on this branch:
- The late watch ignored a closed connection.
- A late stream could run during a match.
- Refusals were never forgotten on rejoin.
- The menu sets were never cleared.
- There was no relay test for the new behaviour.

## Not verified / not 1:1
- Not tried live between two homes.
- The mid-send fallback and the late-after-10-s cases are tested with a faked path check over a direct local
  connection. A real relay can't be made to drop a direct path on cue. The real relay test only shows relayed to
  direct upgrading; on one machine the path turns direct within the wait.
- The 10-minute late window is a choice, not a measurement.
- Refusals from a peer who left stay until it rejoins. This is harmless: a new pick has new looks.
- Online mod transfer is the remaster's own feature. There is no original-game behaviour to match.
