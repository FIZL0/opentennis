# B1018: Main menu pills out of the cursor's reach

A player on Discord couldn't move the cursor to the bottom row (Set your name, Settings, Donate, Quit) on the Clubhouse
home after an online match ended.

## Reproduction

New test `crates/hst/src/play/main_menu/clubhouse/tests_reach.rs`, `arrows_reach_every_row_on_home`. From Match it walks
↑↓←→ breadth-first through the home and checks that every row is reached. It runs at 9 aspect ratios (21:9 down to
9:19.5 portrait) × Menu Size 0.8 / 1.0 / 1.13 / 1.3 / 1.5 / 2.0, both fresh and with saved matches (a Continue tile,
as after a match).

On main it failed, e.g. `1.3333334 at 1.13: Profile never reached`. The failing views are every view narrower than
about 572 units: Menu Size 1.13 and up at 4:3, 5:4, 1:1 and portrait, 1.5 at 16:10, and 2.0 at 21:9. At 4:3 with
Menu Size 1.0 (a fresh default desktop) it passed.

## Cause

The four pills need 378 units beside the Online toggle, which is 170 wide. On a narrower view the layout puts the pills
on a line of their own under the toggle. The player sees that as a row under the toggle.

Navigation still assumed the pills sat beside the toggle. ↑ from a top tile jumped straight to the toggle, ↓ from the
toggle went to the tiles, and ←→ on the toggle stayed on its own line. So no arrow ever landed on a pill.

Nothing here is specific to online matches. The likely trigger is the player's window size or Menu Size (Auto picks
about 1.13 on some screens), which made the view narrow.

## Fix

`crates/hst/src/play/main_menu/clubhouse.rs`, `club_step`: when the pills are on their own line under the toggle, ↑ from
a top tile and ↓ from the toggle go to the pill nearest across. ↑ from a pill reaches the toggle and ↓ reaches the tiles,
as before. The beside-the-toggle layout is unchanged.

## Verification

The new test passes. All 57 clubhouse tests pass.

## Not verified / not 1:1

- The online-match-end path was not replayed live (no second player). The fix targets the layout cause the test shows.
- The player's actual window size and Menu Size are unknown, so "that was their case" is inferred.
- The main menu is ours and not 1:1 with the original, so there is no original comparison.
