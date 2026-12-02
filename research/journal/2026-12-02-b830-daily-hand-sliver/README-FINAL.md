# B830 — Daily challenge hand drawn as a pink sliver after a match (cause not reproduced; hand look now reset)

State: a defensive reset landed. The cause is still unknown; the user's steps would still help.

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

## First round's outcome

No cause found and no fix at the end of the first round; it asked the user for their steps. Their note (quit right after the start) led to the second round below.

## Second round: quitting during the opening (user's note)

The user said it happened when they quit a match right after starting it, before real play. I tried this with the release build, an offline wrapper (`unshare --net`) and a fresh `HST_DATA` each time.

- r1: Save and Quit about 4 s into play.
- r2: Pause on the first match frame and quit.
- r3: `HST_INTRO=1` (the court flyover runs; it is off in `--shot` runs by default). Quit during the flyover.
- r4: `HST_INTRO=1`. Quit during the "Start the Match!" banner.
- r5 (after the change): `HST_INTRO=1`. Early quit, back on the Daily page, cursor over the rows, then Escape to the main menu.

The hand was normal every time. The shots are in the session scratchpad only (not kept).

Suspects checked by reading code, none confirmed:

- Preloaded asset ID collisions between modes.
- The vertex patcher writing to GPU memory. It looks the mesh up every frame, so it cannot hit reused space.
- Bevy's skin data. A skin is only fully rebuilt when it becomes visible or its `SkinnedMesh`/mesh changes. Otherwise only moved joints are rewritten, so a stale joint buffer is possible in theory.
- The texture registry.
- Weather writes to materials.
- Render layer sharing.

Mode switches keep all assets and render-world state, so a leftover there is the leading idea. The sliver looks like a few vertices or joint matrices thrown far out, with pink from a stretched texture.

## The change

`crates/hst/src/play/main_menu/cursor.rs`: the hand's look is put back whenever a page opens.

- That covers the first frame a hand shows after being off screen: a fresh hand, the menu after a match, or anything else that hid it.
- In the main menu it also covers the screen changing, or the Daily page opening over it. This is a new system, `follow_page`, chained before `tick` in `main_menu.rs`.

Putting the look back means:

- The wag restarts from frame 0 and is posed.
- The hand's turn is reset.
- Each material is set back to the copy kept at setup (lit, roughness 0.8, opaque, no depth bias, its own colour and texture).
- Every hand part's `SkinnedMesh` is marked changed, so the renderer rebuilds its whole skin and joint matrices.
- The hand's meshes and textures are marked changed (so they are re-uploaded) where their data is still kept in the main world.

The match's pause menu gets the off-screen trigger only, because it has no pages.

Tests, in the new `crates/hst/src/play/main_menu/cursor_tests.rs` (they need the ISO and are skipped without it):

- `hand_look_comes_back_after_a_match_left_early`: the hand is shown, then hidden as when a match starts, then its joints, turn and materials are spoiled as an early quit might. Shown again, everything is back and the skins are rebuilt.
- `a_new_page_puts_the_hand_back`: opening the Daily page restores the hand. A quiet frame rebuilds nothing.

The existing `daily_hand_keeps_its_shape_after_a_match` test is kept.

## Other menu pages

r5 shows the hand normal on the main menu and the Daily page after an early quit. Other pages (match and tournament select, settings) were not walked after a quit. They share the same hand and the same reset.

## Not verified / not 1:1

- The cause: never reproduced. It is unproven that the reset fixes what the user saw. If it returns, a shot plus the hst-log from that launch, and what was on screen when they quit, would help.
- Meshes or textures whose main-world copy was dropped after upload cannot be re-uploaded by the reset. Only their skins are rebuilt.
- Menus are ours to design, so nothing here is compared with the original.
