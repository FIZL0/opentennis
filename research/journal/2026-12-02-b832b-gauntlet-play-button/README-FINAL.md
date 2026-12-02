# B832b Gauntlet Setup: Play button

## What changed

- The Gauntlet Setup page's "Choose your player  >" pill is gone. A Play button sits bottom right, drawn like the online lobby's Start (`frame::start`: ringed gold button, "Play" with a play mark over "Choose your player", focus ring when focused). Code: `crates/hst/src/play/main_menu/gauntlet/draw.rs` (`play_rect`, `play_button`).
- Placement:
  - Beside the Setup strip's last line when the strip's cells keep their room (two lines, at least 150 px each with six cells, 124 px with five).
  - Otherwise in the best-run line's band under the strip. The best-run text stays left of it, and the strip is laid out from just under the rows.
  - Online team runs (no strip): bottom right, over the best line.
  - The ladder column stops above it.
  - Checked by screenshots at 1280×720, 600×900, 900×1000 and 400×900 (in `context/b832b/`, not committed).
- Focus order is unchanged. Play is still the last Setup row, on its own line after the strip: ↓ from the strip reaches it, ↑ from the top wraps to it. A tap or click presses it (hit `Row(i, OK)`).
- Start (pad Start, keyboard N) presses Play from any Setup row (`step.rs`, `gauntlet_play`), in both the local and team Setup steps, without changing the focused row's value.
- Tests in `crates/hst/src/play/main_menu/gauntlet/tests_play.rs`: `play_is_last_in_the_focus_order`, `start_presses_play_from_any_row`, `play_is_tappable_at_any_aspect` (5 aspects, inside the view, no overlap with other row hits, a tap opens the player pick).

## Not verified / not 1:1

- Front-end screen: ours to design, no comparison with the original needed (PLAN.md).
- → from the strip's last cell does not jump to Play when Play sits beside the strip. An existing F29 test pins "the strip's end stays", so Play is reached by ↓ as its own line.
- On narrow pages where Play sits in the best-run band, a long best-run line can be cut a few letters short (e.g. "reached Hopefu" at 600×900).
- Keyboard Enter stays ✕ (presses the focused row), as on other menu pages. N is Start.
