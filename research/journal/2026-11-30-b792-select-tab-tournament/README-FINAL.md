# B792 Select Tab reaches Tournament online

## Problem

- In an online lobby, the host's Tab (□) on its own character select only swapped Singles and Doubles.
- With three or four seated it was refused, so Tournament was only reachable from the lobby view.

## Change

- `crates/hst/src/play/main_menu/online.rs`:
  - `online_can_swap` now gates on `can_cycle`, the same check as the lobby's mode pill. `can_switch` is removed (no longer used).
  - `online_swap` sends `Menu::mode_cmd(room)` instead of `Cmd::Doubles(!doubles)`, so the cycle is Singles → Doubles → Tournament → Singles.
- `crates/hst/src/play/main_menu/online/lobby.rs`: the top bar's □ glyph on the select uses `can_cycle` like the lobby, so it stays visible with three or four seated.
- `crates/hst/src/play/main_menu/legend.rs`: the select's help line names the host's online □ "Mode" (as the lobby's). Offline is unchanged ("Singles / Doubles").

## Tests

- `online_flow_host_and_code` updated:
  - Four seated: the host's □ sends `Cmd::Tour(true)`.
  - New: three seated sends `Tour(true)`, and once in Tournament the next press sends `Tour(false)`.
- `tools/check.sh -p hst main_menu`: 348 passed.

## Not verified / not 1:1

- The three-machine live check was not run: host a doubles lobby, two guests join, host presses Tab on its select, and the pill reads Tournament on all three.
- An unattended run has no three networked game instances.
- Covered by unit tests on the command sent. It is the same broadcast room path the lobby pill already uses.
- Front-end, so no 1:1 requirement applies.
