# F94: Gauntlet team-up climb past King

Online team-up Gauntlet runs now climb past King the same way local runs do (F91). Each match after the top rung is
beaten puts the computer pair on a rising CPU override (skill level and grades), ending at Superstar with all S.

## What it does

1. The host computes the override from its run (`Run::raised` on its ladder) and sends it in the lobby's team-run
   wire as a new optional field, `raised`. The field is omitted when there is none, so older wires still parse.
2. At each machine's launch (`team_kept`), the override goes on both computer players' match slots (1 and 3; a
   team-up match is always doubles), replacing any earlier `--cpu-overrides` flag.
3. Local runs are unchanged. Their launch still sets the override from the run itself; the launch path now skips
   team-up runs so they only take the wire's value.

## Where it shows up

- Ladder card on team-up runs: the climb line, and the raised level and grades on the computer cards.
- "Last: beat" names the level the match was played at, as local runs do. Before, it said "Top of the ladder: every
  win from here stays at the top".
- Guests compute this display from the host's run they already receive. Same data, same result.
- Test: `online::team` test `gauntlet_wire_carries_the_climb`. It checks there is no override on the top rung's first
  match; after King is beaten, the wire carries `Run::raised`; and host and guest launch flags carry it on slots 1
  and 3 exactly once.

## Build note

This slot's `sdl3-sys` build failed: the system `spawn.h` lacks `posix_spawn_file_actions_addchdir`, though the
library has it. Local test runs worked around it with
`CFLAGS="-Dposix_spawn_file_actions_addchdir=posix_spawn_file_actions_addchdir_np"`. Nothing is committed for this.

## Unrelated test

`mods_screen::tests::a_listing_elsewhere_keeps_the_cursor` failed once in a full `hst` run. It passes alone and with
its module, so it looks order-dependent or flaky. Not touched.

## Not verified / not 1:1

1. The climb is our own addition; the original game has no behaviour to match.
2. Not tried in a real two-machine online match. Covered by the unit test of the wire and the launch flags only.
3. The override display on guests is computed locally from the host's run, not read from the wire.
