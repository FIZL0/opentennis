# B1049: Challenge and Daily Challenge backdrop stops at the safe zone

## Problem

The Challenge's and Daily Challenge's background (the orbit stage sky and its photo) stopped at the view, the safe zone.
On notched phones, with the Safe Area margin, and on wide windows, that left bare bands at the window edges. This is
the same bug the Gauntlet had (B1032).

## Reproduced

The new test `daily_challenge::tests_bleed::challenge_backdrops_fill_the_window` failed on main's code:

    [874, 402] [62.0, 0.0, 62.0, 21.0] challenge: photo [-152.44, 0, 944.88, 432] short of the window [-230.55, 0, 870.55, 472.69]

A before `--shot` (874×402 window, `HST_SAFE=62,0,62,21`, `HST_MENU=challenge-list`) showed dark bands at the left, the
right and below.

## Fix

- `crates/hst/src/play/main_menu/challenge_screen.rs` and `crates/hst/src/play/main_menu/daily_challenge/draw.rs` now pass
  `m.grid.reach.out_to_window(m.grid.view)` to `arena::over_wall` instead of `m.grid.view`. The page content stays laid
  out in the view.
- No render change: B1032 already made `render.rs` copy `Tex::Backdrop` out past the view.
- `crates/hst/src/play/main_menu/daily_challenge.rs`: registers the new `tests_bleed` module.

## Test

`daily_challenge::tests_bleed::challenge_backdrops_fill_the_window` covers both screens:

- a notched phone on its side both ways (874×402 with insets 62,0,62,21; 852×393 with insets 59,0,0,21);
- a 21:9 window (2520×1080) with a Safe Area margin.

In each case the photo covers the window and is copied past the view. With no window, it covers the view as before.

The test passes after the fix. `tools/check.sh -p hst challenge` (97 tests) and `tools/check.sh -p hst daily` (46 tests)
pass.

## Checked by --shot

- `challenge-list` and `online-daily` at 874×402 with `HST_SAFE=62,0,62,21`, and at 1680×720 (21:9): after the fix the
  photo reaches every edge, there is no bare band, and the content stays inside the view.
- Before and after shots are in `context/b1049/` (scratch, not in git).

## Not verified / not 1:1

none (front-end screens, ours to design; nothing to compare with the original).

## Not on these screens' sample shots

The Special Class cards page (`challenge_cards`) and the Daily celebration draw go through the same layouts' `over_wall`
call, so they get the fix too. No shot was taken of either.
