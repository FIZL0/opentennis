# F96: Everyone's stats, S

Adds S as the last choice of the Offbeat rule "Everyone's stats", after A.

## Changes

- `crates/hst-play/src/play/offbeat.rs`: flag `stats-s` added to `Offbeat::ROWS` (rule value 7). `apply` gets grade 6,
  which is `hst_base` grades::S. Netplay rule strings need no change: they carry `Offbeat::flag()`, which reads ROWS.
- `crates/hst-play/src/play/offbeat/stats.rs`: doc comments only, now saying F through A or S.
- `crates/hst/src/play/main_menu/offbeat.rs`: the rules box choice list gets "S"; the chip (Confirm strip's Rules cell
  and the pause panel's rules tab) says "All S".
- S grading reuses `graded_row`'s existing S (each cell the roster's best, as the gauntlet's computer overrides use).
  No new values.
- Test `everyones_stats_are_one_grade` extended: parse and flag of `stats-s`, and an S apply where every player's run
  and stamina, aim con, timing grades, stroke/volley power and serve match each other. Run speed, serve power and
  stroke/volley power are checked >= A's.
- Found: at S the run Stats equal A's exactly (the one A footworker is already the roster's best), so S differs from A
  only in the other categories.

## Checks

- `tools/check.sh -p hst-play everyones_stats_are_one_grade`: passing.
- `tools/check.sh -p hst offbeat`: passing.
- Build note: sdl3-src 3.4.20's C build fails on this machine (GCC 16.2, glibc 2.44: `posix_spawn_file_actions_addchdir`
  undeclared, the header only has the `_np` one). The tests were run with
  `CFLAGS="-Dposix_spawn_file_actions_addchdir=posix_spawn_file_actions_addchdir_np"`. Filed as a follow-up task.

## Not verified / not 1:1

- The original game has no Everyone's stats rule and no S grade. It is our addition, layered on top; with the rule off,
  matches are unchanged. So there is nothing to compare against PCSX2.
- Not looked at on screen. The pill and chip text only gain one entry of the same length as "All A".
