# B1124 — Japanese bot match point-over check asked a tick early

## Symptom

`hst-sim` score test `match_s05_post_point` failed on main on the Japanese disc (SCPS-15113):

    vsync 44220: call 5: Some(Point): port asked early (Some((Serve, 192))), game at tick 192

## Reproduced

Yes. In a scratch worktree at d87368c5 (main just before the T162 merge), the command

    HST_FULL_TESTS=1 cargo test -p hst-sim --test score match_s05_post_point -- --nocapture

fails with exactly that message. Japan is the only disc off; US and Europe pass.

## Current state

The same command on main at 46188b3d (this branch's base, which includes the T162 merge fd801179) passes.
Japan: 11 point-over phases, call line ends `[(5, 0), (5, 35), (2, 34), (5, 35)]`, 2 change-ends phases.

## Cause

The phase's end (the ask for the serve) fell in a gap of both Japanese recordings. The test therefore saw
the ask only on the next phase's sample and called it early. The port (`hst_sim::flow::PostPoint`) was right;
the test was wrong.

Already fixed by T162 (commit f547f668, journal `2026-12-10-t162-post-point-gap`): the test now times a
phase whose end falls in a gap from the game's frame counter.

## Change in this task

None in code. This journal entry only.

## Not verified / not 1:1

None. The check is against the original's recordings and passes bit-exact on all three discs.
