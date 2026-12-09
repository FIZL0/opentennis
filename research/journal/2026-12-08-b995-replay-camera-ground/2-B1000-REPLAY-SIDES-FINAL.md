# B1000 — which side a replay's stroke close-up orbits from

## Task

Follow-up of B995 (`README-FINAL.md` here). Find what else decides a replay stroke close-up's orbit side (forced
replays showed 0x2d, 0x37, 0x38, 0x3d, 0x43, 0x4d from the other side, but slot 5's natural match-point replay,
B172's fixture, shows 0x38 as scripted), and close the remaining eye offsets (0x45 at 2.6 m, 0x5a at 2.4 m,
0x54 and 0x58 varying per point).

## What was measured

Everything from the original over PINE, black-box; no decompile read.

- Reproduced: yes. A natural (unforced) recording of slot 5's match shows 0x38 on the scripted side at the
  match-point replay (vsync 33648), as B172's did. Main's rule puts it 2.98 m off there.
- `scripts/b995_replay_cams.py` (this dir) got an optional 4th argument `every`: force a replay only on every Nth
  point (0 = never, natural replays only). It also writes samples while a post-point cut-away is on (the camera
  handler's shot byte set). Same sample layout as B995.
- Run nat1: slot 5, 34600 frames, no forcing. 31 cut-aways and the one natural replay (match point, from vsync
  33592). `context/b1000/nat1/` (test copy `fixtures/replay_sides_natural_s05.bin`, git-ignored).
- Run every2: slot 5, 36000 frames, replays forced on every 2nd point. 16 replays, with a cut-away-only point
  between each. `context/b1000/every2/` (test copy `fixtures/replay_sides_every2_s05.bin`).
- B995's every-point forced fixture, `fixtures/replay_cams_s05.bin`.
- Analysis: the ignored test `shot_sides` in `crates/hst-sim/tests/replay_camera.rs`
  (`HST_CAMS=<abs path> cargo test -p hst-sim --test replay_camera shot_sides -- --ignored --nocapture`). Per shot it
  prints the median eye distance from the game's, with the scripted orbit and with the side turned the other way.
  Outputs: `context/b1000/sides2_{forced,every2,nat1}.txt`; before the offset fix, `context/b1000/turned.txt`.

## Findings

1. **One camera side is shared by cut-aways and replays.** Post-point cut-aways alternate sides (the first one as
   scripted), as P16a found. With a replay forced on every point, every post-replay cut-away is turned the other
   way. With every 2nd point, the cut-away after a replay has the same side as the cut-away before it. So a replay
   turns the shared side over exactly once.
2. **A replay shot's side follows the side going into the replay**: the last cut-away's side, or mirrored if no
   cut-away came before it.
   - Take that side: 0x1f, 0x21, 0x23 (serve), 0x2d, 0x37, 0x38, 0x3d, 0x43, 0x4d.
   - Take the opposite: 0x20 (serve), 0x26, 0x2b, 0x30, 0x31, 0x33, 0x3e, and the closing shots 0x55, 0x56, 0x58,
     0x5a, 0x5f, 0x60.
   - Scripted with the side either way: 0x1d, 0x22 (serve), 0x41.
   - This explains B172's conflict. In the natural match, the cut-away before the match point (vsync 32732, 0x63)
     was scripted, so 0x38 was scripted. Every forced replay started with the side turned.
   - Which shots take the opposite isn't in the shot's own record: 0x37's and 0x2b's records are byte-identical, and
     their order in the list shows no pattern either. So this is a measured per-shot table. Court half,
     forehand/backhand and timing don't decide it.
3. **Eye offsets.** The shots whose record has byte 0x47 set (0x45..0x48, 0x56..0x5a) carry their subject offset
   round with the orbit's yaw, not its pitch. 0x45's script orbits 180° and 0x5a's −170°. At −170°, the eye sat on
   the wrong side of the subject: R(−170°)·(0,0,−1.2) − (0,0,−1.2) = (0.21, 0, 2.38), exactly 0x5a's measured offset
   in the subject's axes. With the flag clear, the offset must stay in the subject's own axes. Turning every shot's
   offset breaks the court intro flyover test (`tests/intro.rs`, court 1 frame 162).
   Results, median eye distance from the game's:
   - 0x45: 2.58 → 0.34 m.
   - 0x5a: 2.39 → 0.00 m.
   - 0x56: 0.93–1.82 → 0.05–0.76 m.
   - 0x58: 1.39–1.98 → 0.00–1.79 m.
4. **Not closed.** 0x54 has no offset flag. Its distance is 9 m and it follows its target's yaw. It still varies
   0.00–2.35 m per point. 0x53 varies 0.37–1.29 m either side. Follow-up task B1003 (see Changes).

## Changes

- `crates/hst-sim/src/cutaway.rs`: `replay_mirror(n, side)` (was `replay_mirror(n)`), the per-shot table in
  finding 2. `rec::OFFSET_TURNS` (0x47): the basis offsets use the subject's axes turned by the yaw channel when set.
- `crates/hst-play/src/play/cutaway.rs`: `Director::replay_side()` returns the director's side, turned over.
  Added method only.
- `crates/hst-play/src/play/replay_camera.rs`: `ReplayCamera.side` (serde default), taken from
  `Director::replay_side()` when a replay starts. A △ restart counts as a new replay (B992). Shots start with
  `replay_mirror(n, side)`.
- Follow-up filed with agent-runner: **B1003**, "find what moves 0x54's eye per point, and 0x53 and 0x58". After B1000.

## Tests

- New `replay_sides_follow_the_cut_aways` (hst-sim, `tests/replay_camera.rs`). It uses both new fixtures and checks
  that the side is kept as the director does: each cut-away turns it over and uses it, and a replay takes it then
  turns it over. Every shot whose two sides differ by more than 0.3 m must sit nearer the game on our side. 52
  shots over 17 replays pass.
  With main's fixed rule it fails: `replay_sides_every2_s05.bin: shot 0x38 from vsync 9864 sits 2.98 m off on our
  side, 0.004 m on the other` (`context/b1000/before.txt`).
- `every_replay_shot_on_the_games_frames` tightened: 0x45 and 0x5a are now held to 1.5 m like the strokes. Only the
  0x54-type closing shots keep 2.6 m.
- `cargo test -p hst-sim`: all pass (intro, director, alt camera included).
- `tools/check.sh -p hst-play replay_camera`: 6 pass. `cutaway`: 12 pass.

## Not verified / not 1:1

- Not watched in our game. A bot match only replays at match point, and B995's port shot run never reached one. The
  director rule is checked by the sim test, not on screen.
- Natural replays only come from the match point. Replays a human's shot triggers (slots 3/4 need a driven pad) and
  demo-mode replays were not recorded. Forcing every 2nd point stands in for them.
- △ restarting a replay turning the side over again: assumed (it starts as the match's next replay), not recorded.
- Shots seen with only one side state going in (0x31, 0x33, 0x37, 0x3d, 0x3e, 0x43, 0x56, 0x5f, 0x60): their group
  is inferred from that one state. Shots never seen in a replay (0x2e, 0x46, 0x48, 0x4a..0x50, 0x5b, and 0x5d's side)
  orbit as scripted.
- 0x1d, 0x22 (4-frame serve shots) and 0x41 were scripted in both states. Either a third behaviour, or an artefact
  of short or mis-fitting runs. Not explained.
- Remaining eye offsets: 0x54 up to 2.35 m per point, 0x53 up to 1.3 m, 0x58 up to 1.8 m on some points, 0x45 at
  0.34 m. Open in B1003.

Review notes (spec review before done):
- Several natural replays in one match: not possible with slot 5, since computer players only earn a replay at match
  point (one per match). Slots 3/4 need a driven human pad. Forcing every 2nd point stands in: it leaves a
  cut-away-only point between replays, so the side alternation is the same as for natural replays.
- In the sim test each cut-away shot turns the side over. In every recorded cut-away there was one shot per point, so
  this is the same as the director's once-per-cut-away. A cut-away with two shots was never seen.
- With no cut-away director (no match running) a replay keeps the last side it had. In a match the director is always there.
