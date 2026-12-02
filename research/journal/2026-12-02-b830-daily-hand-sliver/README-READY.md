# B830 — Daily challenge hand drawn as a pink sliver after a match (not reproduced)

State: READY. Needs the user's steps to reproduce; no fix landed.

## Report

After quitting a match back to the Daily challenge page (Doubles daily, run over, tier 5 "vs Ashley & Big Chief" row highlighted, its Match conditions panel with the 3D opponents shown), the row's hand drew as a stretched pink sliver across the rows. User screenshot: `context/notes/uploads/20261202-084652-image.png`.

## Analysis

- The sliver lies inside the hand's padded image area (the hand quad's 3× box). So the layout quad itself looks fine.
- The hand is its own 3D render: the skinned menu cursor model (`menu/3d/cursor`), drawn by its own camera into an image (`cursor.rs`). The sliver looks like that render came out broken (skinning or vertex data), not a wrong quad.
- Each mode (menu, match) builds its own hand at Startup, so after a match the menu gets a fresh one. Nothing obviously shared or cached across modes was found in the model loader or the texture code.
- UI slots (`render.rs`) reset rotation, border and colour every frame, so a stale "turned" slot is ruled out.

## Reproduction attempts

All used release builds with `--shot` runs driven by `HST_KEYS`: main menu, Daily, play a tier, pause, Quit, Save and Quit, OK, back on the page, then the cursor moved over the tier rows.

- Singles daily.
- Doubles daily.
- Cursor on tier rows with 3D opponent previews.
- With a copy of the user's `settings.txt` (4× AA, hst_hd texture pack, upscaled textures, 120 fps) and the user's mods folder.
- A ~70 s match instead of ~9 s.

Every time the hand was normal. Shots are in `context/b830/run10` to `context/b830/run14` (earlier runs `run1` to `run9` are in the same folder).

## Side effect to record

The first two attempts, before I ran offline, posted two test entries named "Player" (Carol 2/5, Kent 0/5) to today's (2026-12-02) public Singles daily leaderboard. Later runs had no network (`unshare --net --map-current-user` wrapper as `HST_BIN`, `context/b830/hst-offline`) and fresh `HST_DATA` folders, so nothing more was posted.

Tip for later daily repros: use such a no-network wrapper and a fresh `HST_DATA` folder.

## Added

- Test `daily_hand_keeps_its_shape_after_a_match` in `crates/hst/src/play/main_menu/daily_challenge/tests_cursor.rs`. It plays a Doubles daily tier and quits. Back on the page, each tier row has exactly one hand quad, source [0,0,64,32], size 64×32, at the same place as before the match. It passes, so the layout is not the cause.

## Status

- No fix landed. No cause found without a repro.

## What unblocks

- The user's steps: which build (desktop release or dev), which quit option, anything done in the match, whether it stays broken or fixes itself on moving the cursor, and whether other pages show it.
- Or a short video of the broken state.

## Not verified / not 1:1

The fix itself: not done, because the bug did not reproduce. The hand's look after a match was only checked on this machine's `--shot` runs.
- Other menu pages after a quit: not checked — the bug never showed on the Daily page itself here, so there was nothing to compare against.
