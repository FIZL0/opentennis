# B1161 — the Favorite star covered the character model on the character select

Task B1161. Player report 2026-12-14 (touch screen): on the character select, the Favorite star button sat over the
character model in the card's thumbnail.

## What changed
- `crates/hst/src/play/main_menu/roster/fav_button.rs`: the Favorite button (F135a) moved from the thumbnail's top-right
  corner into the card's footer row, just left of Confirm (B1150/F147), at Confirm's height (a thumb's tap, MIN_TAP).
  Star only where the footer is narrow, star plus "Favorite" where it is wide. It returns the width it takes, so the
  footer text gets the rest. Not drawn before a face is tapped (`face_hidden`), as Confirm is not.
- `crates/hst/src/play/main_menu/roster.rs`: the call moved from the preview drawing to the footer, after Confirm.
  The footer's "8 of 15 · 95 characters" line is left out when the buttons leave too little room to read it. At 4:3
  doubles it had shrunk to an unreadable smudge beside the new button.
- New test `crates/hst/src/play/main_menu/roster/fav_button_tests.rs`, `card_favorite_button_is_off_the_model`: the
  Favorite tap rect must not overlap the thumbnail, must be at least a finger's size, must lie on the card, and must
  toggle the favorite. Cases: phone on its side 874x402 with iPhone notch/home-bar insets (62,0,62,21), 16:9 1280x720,
  4:3 1024x768; singles and doubles. The grid lays the menu out as the character select really is on a phone: the
  on-screen pad is put away in menus (F135, `tucked`), so no room is kept for it. The older helper
  `safe_reach::touch_grid` keeps the pad's zones, which menus no longer do, so it gave a squeezed card that does not occur.

## Reproduced (before/after)
- Before (main's code, with the new test): FAILED. `[874, 402] doubles false: the Favorite button [40.68, 157.11,
  33.33, 32.98] over the model [3.52, 157.11, 70.49, 91.26]`. Log: `context/B1161/run1/before2.txt`.
- After: TESTS PASSED (1 test).
- Shots (`context/B1161/run1/`, not in git), taken with a temporary uncommitted override that forces 1P's tapped face
  (`HST_TOUCH=1 HST_MENU=chars`, `HST_SIZE`). Before: `before-phone1`, `before-phone2`, `before-d169`, `before-d43`
  show the star over the model's head. After: `after-phone2`, `after-notch1`, `after-notch2` (`HST_SAFE=62,0,62,21`),
  `after2-d169`, `after2-d43` show it beside Confirm with the model clear.

## Checks
- `tools/check.sh -p hst card`: 84 passed.
- `tools/check.sh -p hst roster`: 58 passed.
- `tools/check.sh -p hst main_menu`: 935 passed, 1 failed. The failure is
  `daily_challenge::tests_pick::daily_doubles_tier_two_plays_both_picks`, which also fails on main (open task B1164,
  date-dependent).

## Retry (2026-12-14, third session)
- The two earlier attempts were parked because the merge gate failed on main's own broken daily test (fixed by B1165), not on this change.
- The same fix was carried over unchanged onto today's main.
- Re-run on today's main, with main's `roster.rs` and `fav_button.rs` plus the new test:
  - without the fix, `card_favorite_button_is_off_the_model` FAILED with "[874, 402] doubles false: the Favorite button [40.68, 157.11, 33.33, 32.98] over the model [3.52, 157.11, 70.49, 91.26]";
  - with the fix, it PASSED.
- `tools/check.sh -p hst card`: 84 passed. `tools/check.sh -p hst roster`: 60 passed.
- `clippy -D warnings` is clean on the touched files.

## Not verified / not 1:1
- The iOS Simulator shot the task asked for was not taken: the simulator's Metal host crashes and shows a black screen
  there (open B1153). A desktop `--shot` with `HST_TOUCH=1` and `HST_SAFE` faking the iPhone's insets stands in.
- Not tried on a real phone.
- On a phone in singles, the wide "Favorite" pill sits over the bottom of the "82 more" badge in the grid's last row,
  as Confirm does beside it. The footer grows up into the grid there since B1150.
- The costume < > buttons still sit over the thumbnail's bottom corners (F136, not this task).
- Menus do not have to match the original (PLAN.md), so no PS2 comparison applies.
