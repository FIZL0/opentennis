# B1017: Online lobby cancels mod downloads no seat still picks

Discord report: with Online Mod Downloads on Always, every pick the host locks in started a download. Repicking left the
old one in the wanted set, so the lobby's progress bar averaged stale downloads. It sat at 9% and looked like the lobby
was pulling all of the host's mods.

## Cause

`settle_to` added each pick to `net.wanted` and never removed it. The progress bar (`fetching()`) averages over
`wanted`, so a repicked or switched-off mod kept dragging the average down.

## Reproduction

Tests were written first, in a new file, `crates/hst/src/play/main_menu/online/mod_fetch/stale_tests.rs`, against the
unchanged code:

- `a_repicked_mod_leaves_the_downloads` failed: after the host repicked 7 to 8, `wanted` was {7, 8} and progress was
  {7: 18/200, 8: 100/200}.
- `never_turns_the_downloads_into_stand_ins` failed: after switching Online Mod Downloads to Never, mod 7 was still in
  `wanted`.

## Fix

`crates/hst/src/play/main_menu/online/mod_fetch.rs`: a new `drop_unused`, called at the start of `settle_to`. It runs
every frame on the lobby, the character select and the confirm screen.

- Any hash in `wanted` that no seat's mod pick uses, and that is not the host's court mod, is removed from `wanted`
  and `progress`.
- With Online Mod Downloads on Never, every wanted hash becomes a stand-in (looks = none) first.
- A pack or byte count that arrives later for a dropped hash is ignored: `got_pack` and `download_progress` already
  check `wanted`.
- If the mod is picked again, it is fetched again.

## Result

Both tests pass. All 198 online tests pass.

## Not done, not verified

1. The download itself is not stopped. The network thread (`crates/hst-base`, `net.rs` `want` and `thread.rs`) has no
   cancel command. A mod-store fetch or peer transfer that was already started runs to its end, and its bytes are
   discarded. Follow-up: B1020. It may matter for the "ping 80000 ms over a VPN" part of the report, which this
   fix does not address.
2. Not replayed live with two machines. The bug is in the menu's bookkeeping, and the tests cover it.
3. The lobby and menus are ours, so there is no comparison with the original.
