# B1129 — What B1117 left: the score check on the Japanese disc

B1117 (European 50 Hz effects: ball-mark life 1500 ticks, bounce ring and red landing marker retimed to 96 ticks)
reported one check as not passing: hst-sim score test `match_s05_post_point`, which failed on B1117's base
(Japanese point-over phase whose end fell in a gap of the recordings). B1117 touched no scoring.

## Reproduced

Yes. In a scratch worktree at d87368c5 (main just before the T162 merge fd801179):

    HST_FULL_TESTS=1 HST_REQUIRE_DISC=1 cargo test -p hst-sim --test score match_s05_post_point -- --nocapture

fails with:

    vsync 44220: call 5: Some(Point): port asked early (Some((Serve, 192))), game at tick 192

US and Europe pass there; Japan fails.

## After

The same command on this branch (base f7715aa8, the B1126 merge, which includes T162) passes on all three discs:

- US: match_s05, 35 point-over phases
- US: 1p3goodcpus, 5 point-over phases
- Europe: eu-bot-match, 47 point-over / 3 change-ends
- Japan: jp-bot-match, 11 point-over / 2 change-ends

## Cause and fix

The test, not the port: T162 (commit f547f668) times a phase whose end falls in a gap of both Japanese
recordings, measured from the game's frame counter. B1124 found the same. No code change in this task.

## Also checked on this branch

- hst-sim effect tests (10): `tools/check.sh -p hst-sim effect`
- `effect_fifty` with HST_FULL_TESTS=1: 9 passed
- hst-base `effects` lib tests: 2 passed

B1117's unrecorded items (smash marker, crater, rain spray at 50 Hz) were recorded and checked by B1126,
which this branch is built on.

## Side note

This slot's target/ had build-script outputs missing (thiserror, serde, rustversion, x11-dl `out/` files not
found). `cargo clean -p <crate>` for each fixed it.

## Not verified / not 1:1

- Drop-kind effects and other releases' 50 Hz variants: still not recorded (as B1117 said); no recording of them exists.
