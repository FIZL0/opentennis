# F134a: Pause screen left side

## Task

Pause screen left side, from the user's phone shot `context/notes/uploads/20261210-102605-IMG_2934.PNG`:

- Court banner's Speed/Bounce meters bigger, reaching the banner's right edge.
- Clean the scuffed black strip behind them.
- Move the banner, menu and chips higher.
- Bigger "Match conditions" label and chips.
- Top-left pill shows "Paused" over "Resume"; show one.

## What changed

- `crates/hst-play/src/play/conditions_art.rs`: meter ball 9 to 13 disc px, gap 1.5 to 2, label cap 6.5 to 9. Strip 22 to 24 high. The dark strip now spans the full banner width as one anti-aliased rounded rect (black, alpha 150, radius 4), instead of a square alpha-107 rect only as wide as its contents. Surface name stays left; the two meters are laid out from the right, so the bounce meter's last ball ends at the strip's right padding. Chips: heading 9 to 13, chip height 14 to 19, row gap 3 to 4, heading gap 3 to 4. New test `meters_reach_the_right_edge`.
- `crates/hst/src/play/menu.rs`: `Place::new` puts the left column's top level with the live board's top (centred on it only when the column is the taller). The `View` has a new `touch_pill` flag, set from `touch_pad::row_drawn()` (the touch pad's shoulder row with Start = "Resume" is on screen). When set, the top bar's "Paused" word and B1068's "P2 paused" are not drawn. Tests: `fits_any_screen` asserts column top ≤ board top; the pauser test asserts neither word is under the pill.
- `crates/hst/src/play/menu/saved_board.rs`: one line, the new `View` field (false).

## Checked

- `tools/check.sh -p hst-play conditions_art`: 4 pass.
- `tools/check.sh -p hst menu`: 842 pass.
- `--shot` with `HST_TOUCH=1 HST_PAUSE=8 HST_WEATHER=0 --play --court 2` (Aloha Beach, clay), at 852×393 with `HST_SAFE=59,0,59,21` (19.5:9) and at 1280×720 (16:9). Shots in `context/f134a/run1/`. Meters end at the banner's right edge, strip is clean, banner top is level with the score card's top, only "Resume" shows at the top left.

## Choices the brief left open

- Hid the bar's "Paused" word, not the touch pill. The pill is the touch way back to the match; the ○ Resume button also exists.
- In a multi-player touch match, "P2 paused" is hidden too; the hand keeps the pauser's colour.
- Column tops are levelled with the board rather than set to a fixed offset.

## Not verified / not 1:1

- Not run on a real phone. Desktop `HST_TOUCH` shots only; no device in an unattended run.
- Not compared with the original game. The pause screen front-end is ours by PLAN.md, so no original reference is needed.
- The Offbeat chips' wrapping at the new size is covered only by the unit test; there is no shot with many chips.
