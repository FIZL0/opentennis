# B1140 — Key legend's first frame

## Bug

The very first pause of a match drew the bottom key strip's keys (W S Move, Enter J Choose, Backspace K Resume, Esc Resume) at about 30% brightness for one frame. The bar behind them and everything else on screen was already right.

## Reproduced (on main, before the fix): yes

```
HST_CLIP=12 HST_SIZE="640 360" HST_WEATHER=0 HST_PAUSE=10 tools/shot.sh context/B1140/before/f.png --play --pads -,-,-,- --shot-at 9.92
```

- Frame 4 (first paused frame): keys dim (brightest key pixel 73 vs 238 on later frames; dim ≈ bar + 0.27 × (full − bar)).
- Frames 5–7: identical to each other.
- Full-frame diff of frame 4 vs 5: only the keys' rectangle differs.

Captures: `context/B1140/before/` (not in git).

## Cause

Not the pictures being new (the task's guess). A probe showed the new key nodes on their first frame have UI draw-order (stack) index 0, so they draw at the very bottom of the UI, under the pause screen's shade. The next frame they get 701/702, above the strip (700).

Why: a game mode runs its own schedules (`crates/hst-play/src/mode.rs`). The mode's whole PostUpdate (where `legend::draw` spawns the keys) runs as one system inside Bevy's PostUpdate, ordered only before UI Layout. Bevy's `ui_stack_system` (`UiSystems::Stack`) was not ordered against it, so it ran first, and anything a mode spawned in its PostUpdate missed that frame's draw order. Ordering `legend::draw` itself before Stack had no effect, because orderings don't cross schedules.

Tried and ruled out along the way (all inside the mode's schedule, no change): drawing before Bevy's asset events, dropping the key pictures' mip levels, ordering before UI Propagate, before Stack, and before visibility propagation.

## Fix

`crates/hst-play/src/mode.rs`: the mode's PostUpdate runner is also ordered before `UiSystems::Stack`. This is outside the task's listed file (legend.rs) but is the cause, and it also covers any other UI a mode spawns in its PostUpdate. `legend.rs` is unchanged.

## After

Same command into `context/B1140/after_fix/`: frame 4 is pixel-identical to frame 7 (ImageMagick compare AE 0 at fuzz 2%). The keys are at full brightness from the first paused frame.

Test: `the_mode_spawns_before_the_ui_stacks` in `crates/hst-play/src/mode.rs` (fails without the fix, passes with it).

## Not verified / not 1:1

- Only the first pause of an all-CPU singles match was captured. Other UI a mode spawns in its PostUpdate (menus, popups) now also gets its draw order on its first frame, but that was not captured screen by screen.
- The front-end and legend look are ours, not compared with the original game, per PLAN.md.
