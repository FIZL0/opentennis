# B1029b: the replay director follows B1029's fitted rules

## What changed

- Rules taken from research/journal/2026-12-09-b1029-replay-camera-choice (the B1029/B1047 probe of the
  original over PINE).
- At the replay's first drawn tick (the last tick of the instant skip), a new module
  `crates/hst-play/src/play/replay_camera/hold.rs` acts:
  - The game's own replay of a point with no marked (winning) shot, which plays at half speed, opens on the
    first-shot list of the fast-forwarded replay, in turn (cameras 0x5b, 0x5f, 0x5d from the disc's list).
    It holds each for 18 ticks (`hst_sim::cutaway::FIRST_SHOT_HOLD`, about 36 frames at half speed), then
    hands over to the shot numbered after it (0x5c, 0x60, 0x5e) and holds that to the end.
    No other shot is picked, and no closing shot from the end lists follows.
  - Any other replay: if the shot showing would be replaced within 30 frames (half a second, counted from
    the replay pacing's frames per tick), the next shot is brought on at once. On a marked replay that
    means it opens directly on the winning shot's close-up instead of 2 frames of tracking camera 0x6.
  - After the first drawn tick too: at the end of a listed shot's window (not the last shot's), the shot
    stays on until it has been drawn 30 frames, and stays on instead of cutting to a tracking shot that
    would show under 30 frames before the next pick. The fast-forward's first shot hands over to the
    partner number set when it opened (not whatever is on screen plus one).
- A fixed tracking camera (0xe–0x10) no longer stops the closing shot. The closing shot after the last
  shot's window comes even when the shot on screen is an unlisted tracking shot. (Bug report replay 3
  stayed on 0x10 for 912 ticks.)
- `replay_pace::Pace` gained read-only accessors (first drawn tick, half speed, frames per tick).
  `ReplayPicks::first_shot` was added in hst-sim `cutaway.rs`.
- Test `replay_shots_hold_and_end_on_the_close` (hold_tests.rs) is un-ignored. It runs two 3-minute bot
  matches with a replay forced at every point. Every shot but the last holds at least 30 frames, and every
  replay ends on a closing shot. The post-point cut-away's frames are skipped, because the replay camera
  has no shot there. A replay won by its last shot must show its close-up.
  The test also needed to ignore that trailing cut-away.
- The B1022 feel test's "close-up slowed from its first tick" check now also accepts a close-up that opens
  the drawn replay and slows within the next 3 ticks (counted from the hitter's swing).

## Reproduced (before / after)

- Before (branch base 654353e7, test run with `--ignored`): fails with
  "[6, 1] replay 1: shot 0x6 on screen 2 frames, [(6, 2), (38, 6f), (53, 6d), (0, 74)]".
- After: passes. Example lines:
  - marked: "[(38, 71), (53, 6d)]" (close-up 113 frames, closing 109);
  - unmarked: "[(5b, 24), (5c, 48)]" and "[(5f, 24), (60, ab)]".

## Ours vs the original (camera timelines, frames/vsyncs)

- Original, slot 5, 10 forced replays (context/b1029b/orig/log.txt):
  - marked replays: serve shot 3–4 vsyncs; tracking 0x6 19–53 vsyncs (the visible fast-forward);
    close-up 81–117; closing 94–187 (one with still shot 0x52 78 between); cut-away about 119.
  - unmarked replay: 0x5f 37 vsyncs, then 0x60 222, then cut-away 0x68.
- Ours (the test, 18 replays):
  - marked: close-up 0x30–0x78 frames (48–120); closing 0x4e–0xde.
  - unmarked: 0x5b / 0x5f 36 frames, then 0x5c / 0x60.
- Side-by-side sheet: context/b1029b/sheet_orig_vs_ours.png. The original rows are from the screenshots of
  research/b1029_replay_probe.py; ours are from context/b1029b/drive.sh on the release build.

## Spec review
- Fixed: the hand-over now goes to the stored partner shot; the half-second hold also applies to the shot
  brought on and to tracking shots mid-replay; the sheet's "ours" tiles are grouped per burst (cameras
  logged during the unseen skip all show the first drawn picture) and labelled with the camera on screen.
- Kept: the B1022 feel test (feel.rs) change. The new opening (close-up from the first drawn tick) needs
  it; it still asserts every close-up plays slowed and every replay cuts away.
- Ordering: `replay_pace` plans the first drawn tick in the tick the replay starts, before the camera step
  first sees the replay, so no new system order was needed.

## Not verified / not 1:1

- The sheet's points are not the same points. The original ran slot 5's match; ours is a fresh all-CPU
  match, because our build cannot load the original's save state. So the pictures compare camera choice
  and framing, not the same moment.
- Several of the original's screenshots came out truncated or lagged: PCSX2's snapshot was taken while the
  next one was being written. Some original tiles therefore show a later camera than their label. The vsync
  timelines in the log are the reliable comparison.
- Our skip is instant, so the original's visible fast-forward is not shown: the serve shot flash and the
  20–50 vsyncs of tracking 0x6 before the close-up. This is by design (B1029 rules).
- The 0x5b → 0x5c pair is inferred from the other two pairs. It is seen in ours and was never seen on the
  original.
- Shot picks made during the unseen skip still advance the pick lists' counters, as before. Whether the
  original's fast-forward advances them the same way was not checked.
- Asked (□/△) replays were not re-checked against the original here.
- The sheet's "ours" frames were captured before the mid-replay hold fix; that fix only changes cuts after
  the first drawn tick, which these own replays did not hit (the test's timelines are unchanged).
