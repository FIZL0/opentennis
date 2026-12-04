# B915c: kept lobby tests through the menu's poll and apply (2026-12-04)

## Problem
B908's kept lobby (Keep open on the "Leave the lobby?" prompt) had unit tests only on the menu's own functions. Nothing
ran the menu's real poll and apply systems against it, so the paths that end a kept lobby or reopen the network were
not covered where they actually run.

## Tests added
All in `crates/hst/src/play/main_menu/online/kept_tests.rs`. No game code changed.

Helpers:
- `polling`: an App running the menu's real poll system on a wired test `Net`.
- `hear`: pushes an event into that `Net` and runs one frame.
- `applied`: runs Online effects through the real apply, as the step system does.

Cases:
- `fx_off_ends_a_kept_lobby_and_its_network`: Fx::Off through apply ends the kept lobby at once and removes the
  network. It is checked right after apply, before the next poll, because poll also drops a kept lobby once the
  network is gone. Match then searches afresh.
- Event::Start while away: covered by B915b's `a_start_while_away_does_not_pull_the_guest_in`, which runs through poll
  (no launch, Leave sent, menu stays where it is).
- `opening_another_lobby_leaves_the_kept_one`: `online_open` with a lobby kept forgets it, and through apply Leave
  reaches the network before the new Host.
- `in_room_is_off_while_kept`: the network's `in_room` is true in the lobby, false while kept (poll's `set_away`), and
  true again after Match reopens it.

## Review
A spec review found the Fx::Off test would still pass with apply's own drop removed, since poll drops the kept lobby
too. The fix is the assertion placed right after apply, as above.

## Result
The 10 `kept_tests` pass: `tools/check.sh -p hst kept_tests`.

## Not verified / not 1:1
- Unit tests on a wired `Net` only. No real network, no running app.
- The menus are our own design (PLAN.md). There is nothing from the original to match.
