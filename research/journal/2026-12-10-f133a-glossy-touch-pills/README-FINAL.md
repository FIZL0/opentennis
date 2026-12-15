# F133a Glossy touch pills and stick

## What landed

- **Pictures:** 7 PNGs from `context/ui-icon-concepts/touch/` copied into `crates/hst/assets/touch/` (embedded, native only) and `web/touch/` (added to `SHELL` in `web/sw.js`, preloaded in `touch.js`). The person running the task updated the pills twice mid-run: crystal-glass pills with a 3 px shadow margin on 208x96, and the stick as an airy notched ring with a clear glass knob. The final versions were re-copied and byte-checked.
- **Native** (`touch_icons.rs`, `touch_pad.rs`):
  - In a match, the top-row buttons (Pause, Camera, L1 Cheer, R1 Taunt) show their pill PNG, centred, keeping its 208:96 shape, at 106.7% of the button's height so the pill's rim (3 px in of 96) lands on the button's edge.
  - The button has no border and no fill (a light fill when pressed).
  - The old drawn SVG row icons (`row_parts`, `svg_path`, `row_pixmap`) are gone.
  - The stick base and knob are `ImageNode`s with `stick_base.png` and `stick_knob.png` at the base's and knob's circle size (`spawn_stick`). Plain circles only if a picture is missing (the wasm build never draws the native pad).
- **Web** (`touch.js`):
  - Row buttons with an icon, and the chat button, draw their pill as a `::before` (same 106.7% / 208:96 geometry), with no border or backdrop blur.
  - `.base` and `.knob` use the stick PNGs.
  - `ROW_SVG` and the bubble SVG are removed.
  - Menus and the pause keep text labels.

## Verified

- `tools/check.sh -p hst-play touch`: 28 tests pass. The new `pills_and_stick_load` checks pill sizes, the 3 px shadow margin, the scale geometry and the stick sizes.
- `tools/webcheck.sh` passes; `node --check` on `touch.js` and `sw.js`.
- Native shots with `HST_TOUCH=1 HST_SIZE='852 393' HST_SAFE=59,0,59,21`, in `context/f133a/` (git-ignored):
  - `context/f133a/match2.png`: the pills in the top row.
  - `context/f133a/edit2.png`: Settings > Touch Controls, with the menus' fixed stick showing the new ring and knob.
- A shot of the Edit Touch Layout screen itself was not taken. The scripted keys landed on the Touch Layout row and flipped this worktree's settings to Classic. The user then decided to drop Classic (queued as F137), so the run stopped there.
- Headless chromium harness of `touch.js` at 844x390: pills, chat pill, stick ring and knob all draw.

Follow-up: F137 drops the Classic touch layout (user decision 2026-12-10).

## Not verified / not 1:1

- **Not 1:1 by design:** the original game has no touch controls. The pictures are ours (PLAN: presentation is ours).
- The pill is 208:96 and the row buttons are about 2.2:1, so the pill draws a little wider than the button (about 0.05 u each side) instead of being squashed.
- No real phone or tablet in an unattended run. Checked only with desktop `HST_TOUCH=1` shots and headless chromium.
- No screenshot of the Edit Touch Layout screen itself (reason above). The stick there uses the same nodes as the menu shot.
