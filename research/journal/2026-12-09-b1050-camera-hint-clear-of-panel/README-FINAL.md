# B1050: the change-camera hint clears the score panel

B1030 moved the "Change camera" hint to □ Replay's top-right spot. There it could land on the score panel's
Sets/Games strip. This entry covers the bug, what changed, and what is still not checked.

## Bug

At the first serve, the change-camera hint lay over the score panel's Sets/Games strip whenever the panel's top
block sat on the right. That happens at 4:3 and at 21:9. The text "Sets: 0 Games" was covered by "Change camera".

## Reproduced

Reproduced on main's code (commit 44880c46) with `--shot`.

- Run: `context/b1050/run.sh` wraps `tools/shot.sh` with `--play --pads -,k,-,-`, unsets HST_BG (`env -u HST_BG`),
  and takes a shot every second from 2 to 9 s. Both aspects were run: 960×720 and 1680×720.
- Before: `context/b1050/before43/` (960×720) and `context/b1050/before219/` (1680×720). Crops:
  `context/b1050/before43_grid.png`, `context/b1050/before219_grid.png`, and `context/b1050/before43_t03_top.png`.
  At t03 and t04 at 4:3, "Change camera" covers "Sets: 0 Games".

## What changed

Only `crates/hst-play/src/play/camera_hint.rs` changed. `panel.rs` is untouched.

- The draw step reads where the score panel's quads were placed this frame (their Nodes, as a percent of the window).
  It takes the bounds of the visible ones in the window's top-right quarter. That is `top_right_block`.
- If the hint's spot overlaps that block, `clear_of` moves the hint into the same row. It ends a small gap left of the
  block, the same 0.3-chip gap that □ Replay uses. If there is no room left of the block (a very narrow window), the
  hint goes at its own right edge, just under the block.
- The block is latched: it grows as the panel slides in and is kept for the rest of the match's flashes. Without this,
  the hint would jump back when the panel fades at the rally. The latch is reset when a new match starts.

## Checks

- Unit test `camera_hint::tests::keeps_clear_of_the_score_panel`. It covers: beside the block in its row; under it
  when there is no room; unchanged when the block is elsewhere or absent; left-side quads ignored. It runs at 960×720
  and 1680×720.
- `tools/check.sh -p hst-play camera_hint`: 4 passed.
- After the change: `context/b1050/after43/` and `context/b1050/after219/`. Crops:
  `context/b1050/after43_grid.png`, `context/b1050/after219_grid.png`, and `context/b1050/after43_t02_top.png`.
  At both aspects the hint sits left of the strip, in the strip's row. The score is readable.

## Not verified / not 1:1

- Touch pad layout (the panel runs along the top) and split view were not captured. They are covered only by the
  generic rect logic.
- Pad and touch chips were not captured. The captures are keyboard only.
- The under-the-block fallback is covered by the unit test only. No real window narrow enough for it came up.
- Presentation only (ours, B651). There is no sim, RNG or match-timing change, so there is nothing to prove against
  the original.
- In both the before and after runs the court did not render (blank backdrop). The HUD was not affected.
