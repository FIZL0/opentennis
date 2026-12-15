# T155: making save_and_quit_writes_off_thread robust

- **Symptom:** `play::save_game::tests::save_and_quit_writes_off_thread` (crates/hst-play/src/play/save_game.rs) failed under load in B1069's merge gate but passed when run alone.
- **Cause, two races:**
  1. Bevy's `AsyncComputeTaskPool` is global to the test process. The test's first half assumed no pool existed, so `Writing::start` would write at once and `poll()` would return the result right away. But another test (`menu_art::tests::a_deferred_sheet_lands_the_same`) and this test's own second half call `get_or_init` on the pool. If one of them ran first, the write went to the pool and `poll().expect("done")` failed straight after the start. Which one ran first depends on test order.
  2. The pooled half had a 5-second wall-clock limit, which a loaded machine can go over.
- **Fix:** the timed write closure is split out into `Writing::write`. `start` calls it, and what it does hasn't changed. The at-once half builds `Writing { done: Some(write()) }` directly, so it no longer cares whether a pool exists. The pooled half checks that the job really went to the pool, then blocks on it with the existing `Job::wait` (hst-base jobs.rs) instead of a timed poll loop. No timeout was widened. It also uses the module's `scratch()` dir so a stale dir from an earlier run is cleared first.
- **Verified:** `tools/check.sh -p hst-play play::` passed 3 times in a row (439 tests each, the pool-starting test included).
- **Not verified / not 1:1:** none (test-only robustness; no gameplay).
