# B816a — Singles/Doubles pill words stay inside their pills

## Problem

On the Mode screen (purple grid, "Game Selection", the Singles/Doubles choice) the pill word was drawn at 0.8 × the
pill height, with its line top 0.09 × the height down. The g's tail in "Singles" reached past the pill's fill and
over its ring/rim.

## Cause

The code is `mode_bar` in `crates/hst/src/play/main_menu.rs` (the task line guessed `home.rs`/`frame.rs`; those are
not the cause, see below).

Our font's ink, in glyph-sheet units (line 32, baseline 28, capital 22), measured once from MPLUSRounded1c-Bold with
fontTools: highest ink 5.4 (l, j), lowest 35.0 (g tail). At 0.8h the tail ended ~0.97h down, past the fill (rim and
ring take 4/38 of the height each side).

## Fix

New module `crates/hst/src/play/main_menu/pill_words.rs`, `fit(h, most)`: the word's capitals are centred on the pill's
middle, and the word is sized to the asked share of the height but capped so the furthest ink (the tail, 18 units
below the capital's middle) stays inside the fill with a 2 % gap. For the 47-high pills this gives ~0.67h instead of
0.8h. Test `words_stay_inside_the_pill` sweeps pill heights and asked sizes. The fit works in board units, so it holds
at any window size.

## Also checked

- `frame.rs` top-bar Singles/Doubles button (20-high words in a 40-high button): tail ends at ~32 of 40, inside.
- `home.rs` list pills: tail ends ~33.3 of 38, fill edge at 34, inside.

Both unchanged.

## Check

Shots with `HST_MENU=mode` via `tools/shot.sh` at 1280×720 (16:9) and 960×720 (4:3), kept in `context/b816a/`
(not in git: `mode-169.png`, `mode-43.png`). The g's tail sits inside the pink fill in both; Doubles too.

## Not verified / not 1:1

None to verify: the Mode screen is our own front-end design, with no original to match. The ink constants are measured
once from the font, not read at run time; a font change would need them re-measured.
