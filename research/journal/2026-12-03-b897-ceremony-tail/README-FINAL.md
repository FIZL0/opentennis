# B897: The ceremony starts on the match's clock

After match point the match's fixed clock kept running until the winners' ceremony began. The ceremony waited for its
disc read (a background job) and for the dissolve's still (a wall-clock settle). So the number of match ticks after
match point depended on the machine: one of six replays of a bug report (B891) ran 2 ticks fewer than the others.

## Fix

- `crates/hst-play/src/play/match_stats/ceremony.rs`: a FixedUpdate system `tail` (after simulate, registered in
  `match_stats.rs`) counts match ticks from the one that ended the match. On the 15th (`TAIL`) it stops the match
  clock, as the ceremony's first tick already did.
- `begin` cuts to the ceremony only once the disc read is done AND the tail has played.
- The count restarts at each match end (`start_tail`, called from `match_over`) and when the ceremony begins.
- It counts only while the match has its result, so an ending left over from a match quit before its ceremony
  never stops the next match's clock (review finding).
- 15 is about what a desktop ran before: dissolve settle (3 frames / 50 ms), still, and 10 frames of wait.
- The picture is held from match end (`hold.rs`, B600), so the extra ticks don't show. The dissolve still runs in
  parallel, so on a normal machine the ceremony doesn't start later.

## Checks

- New unit test `tail_stops_the_clock_once` (`ceremony.rs`).
- Passing: hst-play ceremony (11), match_stats (37), hold (4) tests.
- Live windowed run (release build, `HST_STATS=4`, all-CPU doubles, screenshot at 9 s): the ceremony began and showed
  confetti and the Game Set Match banner.

## Not verified / not 1:1

- Not checked against the original. The tail is our own presentation timing, and the original has no disc-read wait
  like ours. No PINE run.
- Did not re-record and replay a bug report to count the ticks. The count is fixed by construction and covered by the
  unit test.
- Online matches (rollback/lockstep) were not tried. The clock now stops 15 ticks after match end instead of when the
  ceremony starts, which is roughly the same moment.
- A match ending while the fixed clock is already stopped (only the `HST_STATS` test hook during the intro) would never
  start the ceremony. Real matches always end on a tick.
- An online rollback that undoes the tick that ended the match doesn't undo the count (a static, like the ending
  the ceremony already kept before this change).
