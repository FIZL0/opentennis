# T62: the online match tests held 8 GB together; `a_cup_match_waits_for_its_watcher` was only blamed

The merge's memory watch (2026-12-06) ended the hst-play test binary in slot s3 at about 8 GB while
`play::netplay::tests::a_cup_match_waits_for_its_watcher` (crates/hst-play/src/play/netplay.rs) was listed as running.
It was filed as T62.

## Findings

- Code read: the test builds two Netplay values on a three-name room and checks `started` four times. There is no loop,
  no disc and no Bevy app. Nothing here can grow.
- Measured alone (debug test binary, `--exact`, peak RSS from getrusage/wait4 of the child): passes in 0.007 s, peak
  41 MB. Not the culprit.
- The whole `play::netplay::` filter (49 tests, 12 ignored, 16 test threads): 70 s, peak 7.7 GB.
- Each test measured alone: none grows without bound. The heaviest are the `tests::matches` ones, which build two to
  four Bevy match apps with disc data, at 440-960 MB each: a_japanese_disc_plays_a_us_hosts_match 961 MB,
  a_us_disc_plays_a_japanese_hosts_match 944 MB, a_dropped_match_resumes_from_the_lobby 800 MB,
  a_resumed_match_takes_a_changed_character_at_the_saved_score 799 MB, four_peers_on_a_bad_network 692 MB.
  About 15 of them running together made the 8 GB.
- Fix: in the `matches` test module, a counting turn (`MATCH_TURNS` = 3, a Mutex+Condvar counter) is taken by
  `take_match_turn()` at the start of `app_in` (the only place those tests build an App). The turn is held in a
  thread-local `MatchTurn` until the test's thread ends, and is given back on pass, fail or panic. A test's later apps
  share its turn.
- After: the same 49 tests pass via tools/check.sh. The `play::netplay::` filter with 16 threads peaks at 2.7 GB and
  takes 121 s (it was 70 s). Under check.sh's default RUST_TEST_THREADS (nproc/3 = 5 here) the time cost is smaller.
- Why 3: about 3 GB worst case for these tests, while keeping some parallelism.

## Not verified / not 1:1

none. This is a test-only change; no gameplay code was touched.

The whole hst-play lib suite, measured the same way with RUST_TEST_THREADS=5 (check.sh's default here): 385 passed, 21 ignored, 122 s, peak 4.1 GB (the rest is other modules' heavy tests, e.g. fifty_hz, see T55).
