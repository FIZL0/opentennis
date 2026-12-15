# B1139 — Pause menu's first frame

## Bug

The first frame after pausing showed an older-looking pause menu before the current one.

## Reproduced (on main, before the fix): yes

```
HST_CLIP=12 HST_SIZE="640 360" HST_WEATHER=0 HST_PAUSE=10 tools/shot.sh context/B1139/before2/f.png --play --pads -,-,-,- --shot-at 9.92
```

`HST_CLIP` takes N consecutive frames from `--shot-at` on the same game clock as `HST_PAUSE`'s timed pause.

- Frame 4 (first paused frame): old layout. Dialog centred, no live stats board, only 3 rows (no Controllers).
- Frame 5: board present, but "COM" placeholders for player names and no "Stats" title.
- Frame 7: the 3D hand appears; it was missing on frames 4–6.

Captures: `context/B1139/before2/` (not in git).

## Causes and fixes

1. **Menu state** (`crates/hst/src/play/menu.rs`, `step`): on the frame the pause opened, `step` returned before setting the board open and the "Controllers" / "Save and Quit" flags, so that frame drew the `Menu::opened()` defaults with no board. New `frame_state` sets them on the opening frame and every frame after.
2. **Board words** (`crates/hst-play/src/play/match_stats.rs`): `plate::refresh` (names, "Stats" title) was not ordered after the pause menu's `step`, so it could run a frame late. Now in the `pause_board::Build` set: `step` runs before it, draw after.
3. **Hand camera** (`crates/hst/src/play/menu.rs`): the hand's 3D camera was only turned on in `Last` (`cursor::show`), after Bevy works out what each camera sees, so it drew nothing that frame. New `hand_camera` system turns it on in Update right after the pause draws its hand (after `cursor::tick`).

## After

- Second pause, after resuming and play going on (score changed: Carol 1 point, 1 ace):
  `HST_KEYS="12:Escape 13.5:Escape 22:Escape" HST_CLIP=200 ... --shot-at 16.5`.
  The first paused frame (`f_0185`) is pixel-identical to the following ones (ImageMagick compare AE 0 at fuzz 2%), and shows the current score and stats. Captures: `context/B1139/after4/`.
- First pause of a match: board, rows, names and hand all correct on the first frame. Captures: `context/B1139/after5/`.

Test: `first_frame_is_this_pause` in `crates/hst/src/play/menu.rs`.

## Not verified / not 1:1

- The very first pause of a match still draws the bottom key legend's key pictures faded or missing for one frame. They are made fresh on that frame; later pauses use cached ones and match. The code is in `hst-play` `legend.rs`, outside this task's files: filed as B1140.
- Online (netplay) pause opened by a peer (`set_paused`) not captured. It goes through the same `step` path on the next frame.
- The test checks the state the first frame is drawn from, not a rendered frame (a `Game` needs the disc). The frame captures are the rendered proof.
