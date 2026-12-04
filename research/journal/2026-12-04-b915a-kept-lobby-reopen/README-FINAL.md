# B915a: a kept lobby reopened from the list menu goes home there; the pad that reopens it is 1P (2026-12-04)

## Problem
B908's kept lobby had two bugs:
1. Reopened from the list menu's Online (`HST_MAIN_STYLE=list`), a second "Keep open" went home on Match, not Online.
   `online_prep` clears `net.hosts` (the list page row), and Keep open had cleared it too, so the home-tile choice fell
   back to Match.
2. Reopened from another controller, the lobby's old 1P device came back with the saved select, so the pad that
   reopened it was not 1P.

## Reproduced
A new test, `kept_tests::reopened_from_the_list_menu_with_another_pad`, failed on the main code:
- With the original code, it failed on the pad: "the pad that reopened it is 1P" left `(Some(Keys), Some(Keys))`,
  right `(Some(Pad(7v0)), Some(Pad(7v0)))`. The log is `context/b915a/before.log` (git-ignored).
- With only the 1P fix, it failed on the tile: "Keep open goes home on Online, where it was reopened" left `Local`,
  right `Online`. The log is `context/b915a/before-tile.log` (git-ignored).
- After the fix, all 12 `kept_tests` pass: `context/b915a/after.log` (git-ignored).

## Fix
- `crates/hst/src/play/main_menu/online/kept.rs`: the kept lobby saves and restores the list page row (`net.hosts`) with
  its select. `Menu::kept_home` gives the home tile: the Clubhouse tile that opened it, else Online if the list page
  did, else Match. Keep open uses it.
- `crates/hst/src/play/main_menu/online/home.rs` (`go_online`): reopening a kept lobby marks it as opened from the list
  page, using its saved row, else the first row (Quick play). So Keep open goes home on Online, and Leave returns to
  that page.
- `kept.rs` `reopen_kept` and `Menu::take_p1`: the device that reopened the lobby (`online_prep`'s 1P) takes 1P's seat
  and player. If that device already held a seat, the old 1P device moves into it. With no 1P saved, it takes the first
  seat. Tested in `kept_tests::the_reopening_pad_takes_1p`. This also applies to the Clubhouse's reopen.

## Choices
- Leave after a list-menu reopen of a lobby first opened from the Clubhouse lands on the list page's first row.
- The old 1P device swaps into the new pad's seat instead of being dropped.

## Not verified / not 1:1
- In unit tests the Clubhouse main style is on, where Online is not a main-menu row, so `main_at(Online)` equals
  `main_at(Local)`. The tests check the tile choice (`kept_home`), not the highlighted tile on screen.
- Not checked in the running app with the list menu or with two pads.
- The lobby menus are our own design (PLAN.md). There is nothing from the original to match.
- Spec review: `take_p1` was fixed for the case with no 1P saved, and a test was added for the swap case.
