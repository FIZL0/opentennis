# B1128 — Japanese score check left unchecked by B1106

B1106 (Japanese AI timing, guess, singles aim and singles serve tests) left one item open: "Not checked: hst-sim score test match_s05_post_point (unrelated Japanese score failure, filed B1125)". B1125 was folded into B1124, which is ticked.

## Reproduced

Scratch worktree at d87368c5 (main just before T162's merge):

    HST_FULL_TESTS=1 cargo test -q -p hst-sim --test score match_s05_post_point -- --nocapture

Fails on SCPS-15113 Japan 1.00: `m163a1a/jp-bot-match: 1 off: vsync 44220: call 5: Some(Point): port asked early (Some((Serve, 192))), game at tick 192`. US and Europe pass there.

## After

Same command on this branch (base f2b37059, B1122's merge, which includes T162 f547f668 and B1124) passes:

- Japan: 11 point-over phases; call line ends `[(5, 0), (5, 35), (2, 34), (5, 35)]`; 2 change-ends phases.
- US: 35 + 5 phases.
- Europe: 47 phases.

Note: since T157a, non-US discs only run under `HST_FULL_TESTS=1`. A plain run skips Japan, so that variable is required for this check.

## B1106 tests rechecked on all three discs

    HST_FULL_TESTS=1 cargo test -p hst-sim --test ai --test ai_serve

ai: 12 passed. ai_serve: 4 passed. Japan lines printed, e.g. serve counts tosses/swings/aims [9, 9, 9].

## Cause

Test-side: a point-over phase end fell in a gap of both Japanese recordings. Fixed by T162 (journal 2026-12-10-t162-post-point-gap; see also journal 2026-12-10-b1124-jp-post-point-early). The port was right.

## Change in this task

None in code. This journal entry only.

## Not verified / not 1:1

None. The checks compare against the original's recordings and pass on all three discs.
