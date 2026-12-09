# B1062: instant replay sight lines on court mods

Task B1062: instant replay on court mods. A replay camera could sit behind scenery, or out past the court's
walls in the void. Two user reports, singles on the gag_c16_tvstudio court mod (bug-report zips, 2026-12-09).

## Repro

All-CPU singles match on that court, pinned seed (HST_WEATHER_SEED=1234), the game's own replay after every
point (HST_REPLAY_EVERY=1), deterministic clip (HST_CLIP=5400, HST_SIZE 960x540). The before clip is the main
binary, the after clip is the branch. Frames differ only in 1296-1334 and 4426-4536.

- Replay 2, frame 1310, void symptom. Closing shot 0x5b has its eye behind the studio's far wall, outside the
  court's ground plan. The view is a teal/black smear. After: rejected (eye outside the plan), handing on to
  0x5c, which faces the far curtain.
- Replay 4, frame 4470, hidden symptom. Closing shot 0x5a looks into a brown set piece half a metre from the
  lens, so the play is hidden. After: 0x5a, 0x56 and 0x58 are rejected because the eye-to-ball line is blocked,
  and the view shows the player.
- Shots: context/b1062/before-1310.png, context/b1062/after-1310.png, context/b1062/before-4470.png,
  context/b1062/after-4470.png; montage context/b1062/both.png. Scratch, git-ignored.

## What changed

- hst-base court_mod: `opaque()` returns the court.glb triangles of opaque materials only, in game space.
  Blended and masked materials (glass, fences, foliage) do not block.
- hst-play replay_camera/sight.rs, `ReplaySight`: built when a match starts. It is empty on disc courts, so
  nothing is checked there.
- Each replay frame on a court mod, a view is blind when:
  - its eye is outside the ground plan (the triangles' x/z bounds), or
  - opaque scenery is on the eye-to-ball line (stopping 0.3 m short of the ball), or
  - every player's chest line is blocked.
- A blind shot is re-picked from its own list (next in turn), up to 4 tries per frame. It is re-picked on its
  first frame, or after 8 frames blind in a row while running. When nothing passes, the replay cuts to the
  match camera.
- The match camera's own eyes always pass, and the plan reaches out to them. The studio's match camera stands
  outside the open front, and the tracking shot 0x6 uses the same eye. A bounds-only rule wrongly rejected 0x6
  on every replay.
- Picks come from the replay camera's own lists, not the sim RNG.

## Tests

crates/hst-play/src/play/replay_camera/sight_tests.rs (6 tests):

- unit checks: blocked eye, hidden players, eye past the plan, match camera eyes, disc court sees all;
- a bot-match app test: no sight against an empty sight gives identical replays, identical RNG, ball and
  score; a synthetic studio wall turns picks down, no shot opens behind it, and the match itself is unchanged.

Filed B1066 for live post-point cut-aways, which can also sit behind a set piece (an orange piece fills the
view at the "Space Replay" hint). That is out of replay scope.

## Not verified / not 1:1

- The bug-report recordings (hstrec) were not replayed through the fix. The repro is a pinned-seed match on
  the same court and characters, showing both symptoms.
- After the 0x5b rejection, 0x5c (an original pick) shows mostly the far curtain: its ball line is clear, but
  the ball is tiny against it. The check is about sight lines, not framing.
- Back-face culling is not modelled. All of this court's materials are double-sided, so it makes no
  difference here.
- The original game never had court mods, so the fallback order is our design. It is presentation only, with
  no oracle proof.
- Other court mods were not checked by eye.

## Review
Fresh spec review: fixed the bug it found, where a replay's post-point cut-away eye was learned as a match camera eye.
Kept as designed: 8 frames of grace for a running shot; the code lives in replay_camera/ rather than the task line's
instant_replay files. Noted, not changed:
- the ground plan comes from opaque triangles only, so a court whose outer shell is masked gets a smaller plan;
- the ray test is a linear scan with a box prefilter (fine at this court's ~3k triangles; a dense mesh may want a grid);
- a re-pick advances the replay's own pick counters on mod courts.
