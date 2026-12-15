# B1093 — iOS mid-match stutter: everything a match shows made under its loading screen

## The bug

- iOS 2.5.0 report: at the start of the first point, a burst of images (830 → 848) and 16 frames of 33–40 ms.
- At the first smash: 4 frames of 40–51 ms, while held textures went 848 → 850.
- On 2026-12-10 the user widened the scope to "no stutters on any device": everything a match can show or play
  must load under its loading screen.

## Reproduced (desktop, main's code)

- Bot doubles match with the HD texture pack and `HST_FPS=1`, 120 s.
  - Image count: 770 after the cover lifted, 772 at about 20 s, 776 at about 75 s.
  - Slow frames: 41.5 ms at 9.58 s, 34.0 ms at 51.8 s.
  - No render pipelines were queued after the cover lifted, so warm-up already covers them.
- Main's code plus the new guard, with `HST_TOUCH=1` (touch pad on desktop) and `HST_REPLAY_EVERY=1`
  (a replay after every point), 150 s. The guard logged 10 mid-match loads:
  - the players' name tags on the point boards ("COM" at two squeezes);
  - the game and set boards' name ribbons (4 at once at the first game board);
  - the replay hint chips (Replay, Skip, Change Camera);
  - the touch pad's "Replay" word at the first replay.
- Likely iOS cause, from the code: the touch pad's pictures and words, and the boards' name tags, were all made
  the first time they were shown.

## What changed

- **Guard** (`hst_base::mid_match_load`, armed by `play/mid_match_load.rs`). From the moment the match's loading
  screen comes down (stricter than "after the first serve"), any image, mesh, sound bank, disc read or render
  pipeline that is made logs `mid-match load: <kind> <name> at <t> s`, once per name per match. Images are named by
  their texture key, a label (name tags), or the entity showing them. It is always on.
- **Name tags**: under the loading screen, `popups/rehearse.rs` lays out every board (point, tiebreak point, game,
  set) at every step of its show, from both ends. `name_tags` then makes every tag at each squeeze, and every ribbon
  and pill name's lines, for the panel's plates and those boards.
- **Replay hint chips and the camera hint chip** are made under the loading screen for the current device.
- **Touch pad**: its icons and every word it can show in a match (`MATCH_WORDS`) are baked under the loading screen.
- **Tests**:
  - `mid_match_load_tests.rs` (counting and arming);
  - `popups/rehearse_tests.rs` (every board rehearsed, names reach the plates);
  - `touch_pad_words_tests.rs` (every match word is baked).

## After

- 300 s bot match with the HD texture pack: no mid-match loads; the image count stayed flat after the cover lifted.
- 150 s with `HST_TOUCH=1 HST_REPLAY_EVERY=1` and 7 replays: no mid-match loads. Images held flat at 806 from 10 s
  (main's code went 793 → 798 in the same run).

## Not verified / not 1:1

- Not run on iOS or Android (no device reachable unattended). The touch-pad fix is checked on desktop with
  `HST_TOUCH=1` only.
- Smashes, lobs and net cords aren't logged by shot type, so the runs can't show that a smash happened. Lob/smash
  fx and the lob marker didn't trigger the guard in the 7.5 minutes played.
- Emotes, emote voices and human-only HUD aren't exercised by bot matches. The guard (sound banks, images, meshes)
  would log them.
- Runs were 150–300 s and never reached the result screen or ceremony. Those still read their voice and music at
  match end, behind the end screens. The guard will log them; left as is, since stalls under menus and covers are fine.
- Switching input device mid-match (pad ↔ keys) still makes the new device's hint chips then.
- Update stalls of 200–1200 ms with no disc reads, new entities or images showed up both before and after the
  change, with and without replays. They happened while the machine's load average was 22–25 from other runner
  slots. They aren't loads (the guard is silent). Re-check frame times on an idle machine.

## Spec review
- Fixed: disc reads now warn once a match, not again at every new read size.
- Kept: the guard arms when the loading screen comes down, earlier than "after the first serve", so it is stricter. It also covers the pause and result screens, so first-time pictures there get logged too.
- Not done, with reasons: the review asked for preloading of effects, smash fx, the lob marker, cameras, crowd and umpire animations, sound banks and pipelines. The existing preload and warm-up already load all of those under the loading screen: the guard logged no image, mesh, sound bank or pipeline for any of them across 7.5 minutes of play, cut-aways and 7 replays included. Only the pictures listed above loaded late, and those are fixed. The HD pack's textures load at match setup too (the image count was flat after the cover lifted).
- Not done: a headless full-match test asserting zero mid-match loads, because a whole match is far past the ~10 s test budget. The desktop runs above are the check, and B1093a covers the phone run.
- Board rehearsal: ranks only add rank quads, not plates. The match-over and final boards belong to the result screen, behind the end screens.
