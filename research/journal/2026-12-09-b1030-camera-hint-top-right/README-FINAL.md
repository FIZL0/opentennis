# B1030: the change-camera hint moves to the top right, beside □ Replay

The B651 "Change camera" hint sat under the score panel, far from the instant replay's "□ Replay" hint at the top
right. It now sits beside □ Replay, in the same style. This entry covers the bug, what we changed, and what is still
not checked.

## The bug

Reproduced on main's code. The release binary is saved as `context/b1030/hst-before`.

- The hint flashed as a dark pill centred under the score panel: rect 640×448 at x170 y72, w300 h18.
- □ Replay's hint is at the top right. The two were never near each other.

Captures:

- `context/b1030/r/before43/` (960×720) and `context/b1030/r/before219/` (1680×720).
- `context/b1030/r/before43_pair.png`: t03 camera hint beside t19 Replay hint.
- `context/b1030/r/pair219.png`: rows are before t03, after t03, after t19.

Run: `context/b1030/run.sh` wraps `tools/shot.sh` with `--play --pads -,k,-,-`. P2 is the human on this machine, so
Select switches the camera. It takes a shot every second from 3 to 60 s. HST_KEYS times are absolute seconds. Unset
HST_BG (`env -u HST_BG`), or the hint never shows because of the runner's background flag.

## What changed

- `crates/hst-play/src/play/instant_replay/hints.rs`: after its layout system sets `Drawn`, it publishes where
  □ Replay's row is each frame as `AskSpot`, and `None` while hidden. A new `top_right(aspect, view, drop, ask)` places
  another top-right hint. It goes just left of □ Replay in its row when that shows. Otherwise it takes □ Replay's own
  spot. It uses the same right-edge pinning, height and touch-pad drop. A hint now stores its layout key only once it
  is placed, so a failed chip retries and the published spot is never stale. This came from the spec review.
- `crates/hst-play/src/play/camera_hint.rs`: draws after `Drawn` and places itself with `top_right`. The chip is 5/6
  of the row height, as □ Replay's is. Timing (4 flashes at first live play), the Key Hints switch and the device chips
  are unchanged. The old centred rect is removed.

## Checks

- Test `camera_hint::tests::sits_beside_the_replay_hint`:
  - Alone: the chip sits at □ Replay's right edge, row and height.
  - With □ Replay: the chip sits just left of it, in the same row and at the same height.
  - Both cases stay inside the window at 640×480, 960×720, 1680×720, 2520×1080 and 720×1280.
- `tools/check.sh -p hst-play camera_hint`: 3 passed. `hints`: 7 passed.
- After the change: `context/b1030/r/after43/` and `context/b1030/r/after219/`. Crops are
  `context/b1030/r/after43_pair.png` (t04 camera hint top right, t19 Replay hint) and `pair219.png`. The camera hint
  now shows at □ Replay's spot, in the same style.

## Not verified / not 1:1

- Overlap: at the first serve, the score panel's Sets/Games strip is at the top right. At 4:3 and 21:9, the hint lies
  over that strip for its few flashes. It is placed at □ Replay's spot as asked. Follow-up B1050 asks to move it clear
  of the panel.
- "No dark pill": we kept the dark rounded backing. □ Replay's hint, the style this entry is asked to match, has the
  same backing, so the two asks clash.
- Both hints at once: the camera hint flashes only at a match's first live play. □ Replay shows only after a point. The
  two never showed together in a run. The left-of-□-Replay layout is checked by the unit test only.
- The captures are keyboard only. Pad and touch chips are unchanged code.
- In these shots the court did not render (blank backdrop) in either the before or the after run. It did not affect
  the HUD.
- Presentation only. There is no sim, RNG or match-timing change, so there is nothing to prove against the original.
