# B1020: Online lobby keeps downloading mods nobody picks any more

Follow-up to B1017. B1017 dropped a repicked or Never'd mod from the menu's wait, but the download itself kept
running to its end. Discord report: over a VPN the ping read 80000 ms while those downloads ran.

## Cause

The network thread had no cancel command. A mod-store fetch or a peer pack stream (owner to host, host to guest) ran
until it finished, and its bytes were then thrown away.

## Reproduction

Tests were written first, in a new file, `crates/hst/src/play/main_menu/online/mod_fetch/unwant_tests.rs`, against the
unchanged code:

- Host repicks from mod 7 to mod 8: the network got only `Want(8)`, nothing for 7 (`left: [Want(8)]`).
- Online Mod Downloads set to Never: the network got nothing at all (`left: []`).

Reproduced: yes.

## Fix

- `Cmd::Unwant(h)` (app to network thread) and `Msg::Unwant(h)` (guest to host, host to mod owner) are new.
  `Net::unwant(h)` sets the stop flag of a mod-store fetch for those looks and sends `Cmd::Unwant`.
- `modstore::fetch_looks_until` checks its stop flag every 100 ms. A stopped fetch drops the HTTP download where it is,
  clears its staging folder and never calls back, so it does not fall back to asking the owner.
- `pack_path::Offer`: every pack offer is registered by receiver and mod hash with a stop flag, and `call_off` sets it.
  The stream stops between 64 KB chunks, the wait for a direct path (and the 10-minute late watch after a refusal)
  ends, and no NoPack is said. An owner registers its offer before it packs the mod, so a call-off during packing
  still counts.
- Host `pack_path::unwant` stops its own stream to that guest and removes the guest (or the host's own game) from the
  wait and the late-delivery list. When nobody waits any more, it tells the mod's owners `Msg::Unwant` and forgets
  their refusals, so a later pick asks them again. A pack that still arrives goes to nobody.
- Menu `drop_unused` calls `net.unwant` for each dropped hash (repick, player gone, Never).

## Result

- `unwant_tests` in `hst` (2 tests): a repick sends `Unwant(7)` then `Want(8)`, once; Never sends `Unwant(7)`, once.
  Pass.
- `pack_path/unwant_tests.rs` in `hst-base`: the stream stops partway and no pack arrives; a wait ends at once with no
  NoPack; host relay bookkeeping. Pass.
- All 97 `net::` tests pass.
- The spec review asked for two more tests, which the merge gate runs. They are in
  `crates/hst-base/src/net/unwant_tests.rs`:
  - `unwant_stops_the_store_fetch`: `Net::unwant` sets and forgets the store fetch's stop flag for those looks only, and
    still sends `Cmd::Unwant`.
  - `a_called_off_mod_stops_streaming_to_the_guest`: on loopback (host and guest over the DHT testnet) the guest asks
    for the host's 40 MB mod and calls it off at once. No pack arrives, the stream stops partway, and asked again it
    comes whole. Checked against the bug: with the host's `Msg::Unwant` handling disabled it fails ("the called-off
    pack arrived"), and with it the test passes.
- Live check against the real mod store
  (`HST_LIVE_LOOKS=fore_pc00_phoebe cargo test -p hst-base --lib live_looks_stop`): stopped at 65 557 of 7 268 347
  bytes, no progress after the stop, staging folder gone.

## Not verified / not 1:1

1. A real two-machine lobby over a VPN was still not run. The end-to-end loopback test covers the host-to-guest path,
   the LAN tests cover the rest of the pack path, and the live store test covers the store fetch.
2. The browser's LAN path (WebRTC) streams no packs, so it has nothing to stop.
3. Not compared with the original game: online play is ours, so there is no original behaviour to match.
