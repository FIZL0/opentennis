# T49: `eu_match_seed_search` doesn't grow; it was blamed, not guilty

The merge's memory watch (2026-12-06 17:33, run.log) ended the hst-play test binary at 2.8 GB, with 3.4 GB free under
the 4 GB min_free_mem_gb. It filed one task per test in `play::fifty_hz::tests` that it listed as "running":

- T48: a_bot_match_at_50_hz_plays_the_european_program
- T49: eu_match_seed_search
- T50: eu_point_reseeds
- T51: the_european_bot_match_plays_as_recorded
- T52: the_european_first_point_ends_as_recorded
- T53: the_european_first_serve_set_up_plays_as_recorded

## Findings

- `eu_match_seed_search` is `#[ignore]`. tools/check.sh and tools/gate.sh run `cargo test` without `--ignored`, so the
  gate never runs it. It could not have been holding memory during the merge.
- `eu_point_reseeds` and `the_european_bot_match_plays_as_recorded` are ignored too. The runner's attribution lists
  every test in the module, ignored ones included, not just the ones actually running.
- Measured standalone (debug build, `hst_play-… play::fifty_hz::tests::eu_match_seed_search --ignored --exact`): it
  passes in 1.7 s with a peak RSS of 91 MB. It finds the seed (output 0x5bf93473, 793 602 outputs back, the 81 875th
  from boot).
- Code read: the walk is a fixed `for` over 875 477 rand() states. Each step builds a fixed-size MT19937 (array) and a
  fixed-size weather schedule (array of GAMES). No Vec grows per step. The only allocations are reading GAME.BIN once
  and the 33 MB RAM dump once. It is already bounded, so no change was made.
- Where to look instead: the 2.8 GB belongs to one of the non-ignored fifty_hz tests running in parallel
  (a_bot_match_at_50_hz…, the_european_first_point_ends…, the_european_first_serve_set_up…,
  the_european_generators…). Those are covered by T48, T52, T53 and T54.

## Not verified / not 1:1

none. No gameplay changed; the test's behaviour and result are unchanged.
