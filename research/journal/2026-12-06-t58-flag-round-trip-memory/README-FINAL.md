# T58: `offbeat_first_server_flag_round_trips` doesn't grow; it was blamed, not guilty

The merge's memory watch (2026-12-06, same event as T48-T59, see T48's and T49's journals) ended the hst-play test
binary at about 3 GB and listed `play::first_server::tests::offbeat_first_server_flag_round_trips` as running
(crates/hst-play/src/play/first_server.rs). It was filed as T58.

## Findings

- Code read: the test only parses command-line flags. It makes three `FirstServer::from_args` calls on fixed 1-3
  element lists, then runs a fixed loop over the 4 slots that builds the flag (at most 2 strings) and parses it back.
  No disc, no match, no loop that can run on, no list that grows. Nothing to bound, so no code was changed.
- Measured (debug test binary, run from crates/hst-play, VmHWM read from /proc every 0.1 s):
  - this test alone: peak 8.8 MB, finishes in under 0.01 s;
  - the whole first_server module (3 tests): peak 145 MB in 1.75 s;
  - the other two tests: comes_from_the_hosts_room 3 MB; reaches_the_match 148 MB. That is T57's and T59's test,
    and the same verdict applies to them.
- Whole hst-play binary as the gate runs it (all 406 tests in parallel, no filter): RSS went from 1.36 GB to 2.6 GB
  between 14 s and 15 s, at about 90 tests reported. I stopped it at 2.5 GB to stay clear of the runner's guard. A
  first try was SIGKILLed at 72 s, most likely by that guard.
- Then each of the 406 tests was run alone in its own process: all pass. The sum of the per-test peaks is 38 GB, and
  22 tests peak above 400 MB. The biggest:
  - fifty_hz `the_european_generators_play_as_recorded`: 1.16 GB;
  - netplay::tests::matches `a_japanese_disc_plays_a_us_hosts_match` 986 MB, `a_us_disc_plays_a_japanese_hosts_match`
    983 MB, `a_dropped_match_resumes_from_the_lobby` 829 MB, `a_resumed_match_takes_a_changed_character_at_the_saved_score`
    823 MB, `four_peers_on_a_bad_network` 690 MB, `a_slow_peer_leaves_three_others_at_full_speed` 683 MB;
  - save_game::tests::save_game: 598 MB;
  - about 10 more netplay match tests at 535-590 MB.
- Conclusion: the 3 GB is several of these heavy tests (netplay matches, fifty_hz recordings, save_game) running
  together in one process, not any one test growing. The memory is held per test while it runs, so the total depends
  on which of them overlap. Filed as T123: keep the hst-play test binary under about 1.5 GB by letting at most one or
  two heavy tests run at once, through a shared test lock in a new heavy_tests module.

## Not verified / not 1:1

I did not reproduce the exact 3 GB of the merge run, which ran all crates' tests at once with other slots building.
I measured only the hst-play binary as a whole, and each test alone. No gameplay or test behaviour changed.
