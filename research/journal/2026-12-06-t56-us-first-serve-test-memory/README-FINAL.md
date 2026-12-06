# T56: `the_us_first_serve_set_up_plays_as_recorded` doesn't grow either; it now lets its recording go before it plays

The merge's memory watch (2026-12-06, same event as T48-T55) ended the hst-play test binary at about 3 GB and listed
`play::fifty_hz::tests::the_us_first_serve_set_up_plays_as_recorded` as running. It was filed as T56.

## Findings

- Standalone (debug build, run from crates/hst-play with CARGO_MANIFEST_DIR set, peak read with getrusage on the
  child): passes in 0.76 s, peak RSS 343 MB. It plays a fixed 380 ticks and keeps generators for 240. Every loop it
  runs is bounded: the seed search walks a fixed rand() state and allocates nothing. No Vec grows without a bound.
- Whole hst-play test binary, 10 test threads on this 16-core machine: peak 6.5 GB, 76 s. 383 passed. Two tests failed,
  `play::match_stats::tests::singles` and `play::match_stats::hold::tests::the_match_end_holds_its_last_picture`. Both
  are unrelated to this task and were not touched.
- Every non-ignored test run alone, one at a time, peak RSS: the biggest are
  `the_european_generators_play_as_recorded` at 1138 MB, `a_us_disc_plays_a_japanese_hosts_match` at 961 MB and
  `a_japanese_disc_plays_a_us_hosts_match` at 951 MB, then about twenty netplay match tests at 400-800 MB. T56's test
  (343 MB) is not in the top 25. So the 3 GB is many recording-heavy and netplay tests running at once, not one test
  growing. The runner's attribution names whatever is running when the watch fires.
- Change made: the test's setup helper `us()`, shared with the ignored `the_us_bot_match_plays_as_recorded`, held the
  220 MB slot-5 match recording and the 15 MB generator recording for the whole played match. Neither is read after the
  recorded ticks are taken. The helper now drops both before the match plays. Peak stays about the same (327 MB, set
  while the recording is read). During the match, most of the test's run time, it holds 80-115 MB instead of about
  330 MB, so it adds less while overlapping other tests.
- Lever if merge memory stays tight (not done, not asked): run the biggest tests above one at a time (a shared lock),
  or cap test threads in the gate.

## Not verified / not 1:1

none. No gameplay or test assertion changed. The test passes as before (`tools/check.sh -p hst-play fifty_hz`: 359 passed).
