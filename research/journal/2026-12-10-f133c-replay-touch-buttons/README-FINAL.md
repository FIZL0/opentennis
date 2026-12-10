# F133c: replay touch buttons

Dedicated glossy touch buttons for a playing instant replay, instead of the generic face-button labels.

## What changed

- Pictures `skip.png`, `replay_camera.png`, `replay_next.png` (192x192, from `context/ui-icon-concepts/touch/`)
  are in `crates/hst/assets/touch/` (embedded in native builds) and `web/touch/` (listed in `SHELL` in
  `web/sw.js`, preloaded by `web/touch.js`).
- While an instant replay plays (replaying, phase Serve or Rally), the face buttons are relabelled by their binding:
  - Slice button (default ○) says Skip.
  - Topspin button (default ✕) says Next.
  - Lob button (default △) says Camera while the replay can be restarted from another camera
    (`instant_replay::restartable`, offline only), otherwise blank.
  - □ keeps Replay while a replay can be asked for.
  - Rebound buttons follow their actions.
- `replay_words` in `crates/hst-play/src/play/touch_pad.rs`, called from `relabel`.
- `touch_icons.rs` `SHOTS` grew to 7; row icon indexes now count from `SHOTS.len()`.
- `web/touch.js` `SHOTS` maps Skip/Camera/Next to the new pictures (face buttons only; the top-row Camera keeps its pill).
- `MATCH_WORDS` gained Skip and Next, so B1093's loading-screen pre-bake covers them.

## Verified

- `tools/check.sh -p hst-play touch`: 31 passed, including new `replay_buttons_say_skip_camera_next` (labels,
  rebinding) and `replay_buttons_have_art` (art indexes, PNG decode).
- Disc-backed `square_shows_while_a_replay_can_be_asked_for` now asserts Next/Skip, and Camera only when restartable,
  during real replays. A deliberately wrong expectation failed it, so it runs.
- `tools/webcheck.sh` clean.
- `HST_TOUCH=1 HST_REPLAY_EVERY=1` screenshot of an all-CPU match (`context/f133c/run1/b.png`) shows Next, Skip and
  Camera pictures on the face buttons during the replay.

## Not verified / notes

- The browser pad was type-checked only, not shown in a browser (it is driven by the same words).
- The touch replay buttons are our own presentation; there is no original to match.
- With the default bindings, ✕ (Next) and ○ (Skip) both end the replay segment in the game's own handling
  ("✕/○ skip through one"). Labels follow the task's naming.
