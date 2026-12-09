# T123: heavy hst-play tests take turns

Goal (from T123): keep the hst-play test binary under about 1.5 GB when the gate runs it. Heavy tests (netplay match
tests, fifty_hz recording tests, save_game; each 0.5-1.2 GB alone, see T58's journal
research/journal/2026-12-06-t58-flag-round-trip-memory) overlapped to 2.6-3 GB.

## What landed

First pass, commit 6b90eea4, merged on main; T126 and T128 followed up.

- New module crates/hst-play/src/play/heavy_tests.rs. Each heavy test takes a "heavy turn" sized to its measured peak
  before it builds anything big. Turns in use add up to at most a 1200 MB budget: two 500-600 MB tests at once, the
  bigger ones alone.
- A turn belongs to the test's thread and is released when the thread ends (pass, fail or panic).
- Lock order: the European disc lock (fifty_hz EU_DISC) before the heavy turn; the heavy turn before a netplay match
  turn.
- The test binary also limits glibc to two malloc arenas and trims freed memory when a turn ends. Per-thread arenas
  kept the binary at 3 GB even with only one or two heavy tests running.
- Users: netplay match tests take 600 MB (take_match_turn). The six 700 MB-1 GB ones take 1000 MB at their start.
  fifty_hz European recording tests take 1200 MB (run alone); US ones 350 MB. save_game takes 600 MB.
- Unit test heavy_turns_stay_within_the_budget checks the budget and the release when a thread ends.

## This retry (2026-12-06)

- Checked that all three files use the lock as the task asked. Nothing was missing, so the task gets ticked.
- The fifty_hz test a_bot_match_at_50_hz_plays_the_european_program holds only the EU disc lock and no heavy turn. It
  builds the match once (one update) and checks the loaded data, so it plays no match. It is not in T58's list of
  heavy tests.

## Not verified / not 1:1

- The whole binary's peak memory with the lock in place was not measured in this retry. Two tries to build the hst-play
  test binary (tools/check.sh) failed when the memory guard killed the hst-base compile (signal 9), with about 4 GB free
  while other slots were building. The merge gate's memory watch is what will check it.
- Nothing here has to match the original game: this is test plumbing only.
