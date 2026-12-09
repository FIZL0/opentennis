# T132: the b742 snapshot test did not grow; the memory watch named the wrong process

Task T132, "make play::snapshot::b742::a_rollback_over_a_weather_change_draws_the_clouds_again stop growing". Code
read: `crates/hst-play/src/play/snapshot.rs`, module `b742`. No code changed.

## What the run showed

The merge2 run log (2026-12-07T12:02:35) has the memory watch ending pid 1695105. The line reads "the run's biggest
process (1.2 GB) with 3.7 GB of memory left, under [run] min_free_mem_gb (4 GB)". That process was the whole
`hst_play` test binary (`--skip play::netplay::`), not a single test. The watch then named all 13 `play::snapshot`
tests that had not reported yet as "the test it was running", and T132 to T144 were filed, one per name.

## What the test does

- An empty World and a thread-local sky with 4 clouds.
- Two `point_clouds` calls, 20 `rand()` draws each.
- One save and restore of the empty world.
- Debug strings of three Rngs.

There is no loop and no list that grows. Run alone it peaks at 15.7 MB RSS, finishes in 0.00 s, and passes.

## Where the memory goes

- All 13 `play::snapshot` tests together peak at 1.67 GB RSS (33 s).
- All of `play::` minus netplay peaks at 2.36 GB.

So the memory comes from the snapshot tests that run a match with the disc (T133 to T144 cover those), and from
parallel tests sharing one process. It is not this test. T132 therefore has nothing to bound here. The watch blamed
the wrong test, and T133 to T144 should be checked against the same question before anyone edits them.

## Side finding

`play::match_stats::tests::singles` failed once in a parallel `play::` run, with a panic at `match_stats.rs:933`
(the match-time digits assertion, `digit(489, 359, 2) && digit(510, 359, 3)`). It passed 3 of 3 runs alone. Filed as
T145: find the shared state it reads and make it pass beside other tests.

## Not verified / not 1:1

None. This is a test-memory task: no gameplay, no looks.
