# B1149 — the Ready-to-play, handicap, name and Swap teams screens still drew the pad's buttons

## Report
On a phone whose on-screen pad has taken 1P's seat (B752), four screens still drew the pad's button art after B1147 hid it only on the roster card: the Ready-to-play confirm, the handicap stepper, the name-entry screens and the doubles Swap teams pill. Goal: a phone worked by taps shows no keys (B1084).

## Cause (reproduced)
- `Menu::art_pad` picks the seat whose button art a screen draws. B1147 used it on the roster card only.
- New test `crates/hst/src/play/main_menu/tap_art_tests.rs` (`a_phone_worked_by_taps_draws_no_keys_for_the_on_screen_pads_seat`, mounted from confirm.rs). It draws each screen with taps-only on, once with the on-screen pad holding the seat and once with a real controller, and counts button-art quads.
- Before, glyphs on the on-screen pad's seat (controller's in brackets): Ready to play 2 (2), name typer 2 (3), name list 1 (2), Swap teams 1 (4). Test failed.

## Fix
- confirm.rs: the Rules cell's Select key and the top bar's Singles/Doubles key take `art_pad` through a new `tap_seat` helper that filters `frame::page_glyph`.
- handicap.rs: the stepper's △ key uses `art_pad`; with taps only, no keyboard key chip (B1084).
- names.rs: the list's Remove key, and the typer's Back/OK keys, use `art_pad`; with taps only and no pad art on the seat, no key at all.
- roster.rs: the Swap teams pill keeps its words with no key. The swap glyph became optional so it doesn't fall back to "Leave". A keyboard seat on taps-only also shows no key.
- roster/card.rs: the compact card's Rename (Start) hint. The test found it as the last Start glyph on Ready to play. card.rs was not on the task line but has the same bug.

## Check
- After: all four counts are 0 for the on-screen pad's seat; the controller's counts are unchanged. The test passes.
- `tools/check.sh -p hst main_menu`: 931 tests pass. Clippy clean.

## Not verified / not 1:1
- Not run on a real iPhone (unattended run). Checked by drawing the menus in unit tests in the iPhone's taps-only mode.
- The front-end is ours to design (PLAN.md), so nothing is compared with the original.
- Left alone: `card_remove::hint` (the Remove/Kick pill on a hovered card) still takes 1P's pad art. On a taps-only phone a card is not hovered, so it is not changed.
