# B1009: local character select's top bar under the touch pad's row

On a phone with the touch pad on, the local character select's top bar sat under the pad's top row: the Start key
(Change name) covered the Back pill, and R1 (Costume) covered the Singles/Doubles pill.

## Reproduction

- New test `roster::pad_tests::the_top_bar_clears_the_shoulder_row` (crates/hst/src/play/main_menu/roster/pad_tests.rs)
  failed on the old code: `852x393 [59.0, 0.0, 59.0, 21.0] doubles false: Back [-145.5, 6.8, 65.9, 24.9] under the
  shoulder row (to 53.2)`.
- `HST_TOUCH=1 HST_SIZE='852 393' HST_MENU=chars` shot (tools/shot.sh) of the old binary: the "Change name" key sits
  over the Back pill (context/b1009/before-chars.png, not in git).

## Fix

- `roster::pad_drop_local(m)`: the online lobby's `pad_drop()` applied to the local select. It is 0 online (the lobby
  drops its own bar) and 0 without the touch pad.
- `roster::chars` moves the whole local top bar (Back, title, Settings pill, title chip, Mode pill) down by that amount.
- `Menu::columns_at` (menu_impl.rs) moves the cards down by the same amount, so they start under the bar.
- Dropping the whole bar, not only its ends: the classic touch layout puts Select/Start in the middle of the row too,
  and one drop keeps the bar on one line.

## Verification

- The new test passes on 5 window/inset combinations, singles and doubles: Back, Mode and Settings pills sit under the
  row, and the cards sit under the bar and keep a row of tiles.
- `tools/check.sh -p hst main_menu`: 778 tests pass.
- After shot (context/b1009/after-chars2.png): the bar sits under the pad's row and the cards are one tile row shorter.

## Not verified / not 1:1

- Not needed for 1:1: the front-end is ours to design.
- Not tried on a real phone; only the 852x393 desktop shot with HST_TOUCH=1.
- The cards lose about one row of tiles on a phone.
