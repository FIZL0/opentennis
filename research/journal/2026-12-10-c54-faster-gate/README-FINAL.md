# C54 — faster test gate

## Timing (before)
`cargo test --no-fail-fast -j4 -- --report-time` over the workspace (netplay matches skipped, as check.sh does), the
machine shared with other slots (load 13–22): 6 min 55 s wall; per-test times summed 3612 s. The `hst-play` lib
binary was 206 s of it, `hst-data/tests/pack.rs` 66 s, the rest of the binaries under 45 s each.

Slowest tests (under that load): own_replay_post_point_runs_as_long_as_the_original 156 s, the_won_jingle_waits_for_the_own_replay
131 s, own_replay_voices_each_reaction_once_in_the_replay 115 s, replay_camera::feel (five tests) 80–92 s each,
a_won_game_stays_won_through_its_replay 92 s, asked_tests 76–89 s, own_banner 70 s, pack_reads_like_the_disc 66 s, hold_tests 65 s.
Run alone, the same tests take 8–23 s each (pack: 1 s): most of the big numbers are CPU contention between ~16 test threads of
Bevy apps, so the lever is the total work, not any single test.

## Cuts
- `replay_camera::feel::a_long_skip_frame_still_slows_the_close_up` removed: `a_long_frame_mid_replay_still_slows_the_close_up`
  runs the same check with the same 600 ms frame after the skip (its k == 0) plus the 105 ms stalls.
- `feel`'s replay tests (`replays_slow_on_the_close_up_and_cut_away_after`, the long-frame one) play 3 minutes of bot match, not 6:
  still 5 replays against the check's minimum of 2. The whole `feel` module: 7.8 s alone.
- `hst-data/tests/pack.rs`: the second `write_pack` for determinism removed; the in-memory `write_pack_to` already asserts
  the same hash and byte-identical bytes to the first file.
- Kept: bit-exact replay and oracle tests (hst-oracle and recordings left alone, T156's), gameplay acceptance tests.

## After
Same command: per-test times summed 1205 s (from 3612 s), `hst-play` lib binary 67 s (from 206 s), 2279 passed, none failed. Wall
time not comparable (the run included the rebuild and a busier machine: 16 min). Not done: the instant_replay jingle/banner/voice
tests (each plays a plain and a forced match, 10–18 s alone) — their checks differ, no duplicate found.

## Not verified / not 1:1
Wall-clock gate time before/after on a quiet machine: the machine was always shared, so only summed per-test seconds and the
binary times are compared. tools/gate.sh itself (clippy, web build) not timed or changed.
