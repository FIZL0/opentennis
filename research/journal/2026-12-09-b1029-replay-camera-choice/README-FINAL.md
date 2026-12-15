# B1029: instant replay camera choice (done)

README-PART.md has the research (the original's director rules, fitted over PINE). This closes the task with what
was shipped in B1029b (commit 6259f037).

## What B1029 found

- A marked replay (the last shot won the point) opens with a fast-forward, then a close-up of the winning swing,
  then a closing shot from the end lists, then a cut-away.
- An unmarked replay (the last shot lost the point, or was an ace) draws nothing until about 20 ticks before the
  last shot. It then opens on the first-shot list of the fast-forwarded replay (cameras 0x5b, 0x5f, 0x5d), holds
  each for 18 ticks, and hands over to the next number. It has no closing shot.
- Asked replays (□) cut from the serve shot straight to the closing shot.

## What B1029b shipped

- Marked replays open on the winning shot's close-up at the first drawn tick, not on two frames of tracking camera.
- Unmarked replays open on the first-shot pair and hold it, instead of hopping between shots.
- A fixed tracking camera no longer blocks the closing shot (bug report replay 3 had stayed on 0x10 for 912 ticks).
- Shots that would show under 30 frames are not cut to; the next shot comes on instead.
- Code: `crates/hst-play/src/play/replay_camera/hold.rs`, with `replay_pace` accessors and `ReplayPicks::first_shot`.

## Evidence

- Side-by-side sheet, original against ours: `context/b1029b/sheet_orig_vs_ours.png`.
- Test `replay_shots_hold_and_end_on_the_close` in `crates/hst-play/src/play/replay_camera/hold_tests.rs`. It is
  un-ignored and passes (2026-12-09). It checks that every shot but the last holds at least 30 frames, that every
  replay ends on a closing shot, and that a replay won by its last shot shows its close-up.

## Not verified / not 1:1

- The rules are fitted black-box from PINE pokes of the original. They cover presentation only. The close is not
  1:1 with the original (user 2026-12-09).
- Camera choice for rare points is not checked against the original: lets, double faults, doubles points, and mod
  characters.
- Exact cut timing is not matched frame by frame. Our skip is instant, so the original's visible fast-forward
  (the serve-shot flash and the tracking 0x6 before the close-up) is not shown.
- The 0x5b to 0x5c hand-over is inferred from the other two pairs; it was never seen on the original.
- The sheet's points are not the same points: the original ran slot 5's match, ours is a fresh all-CPU match. Some
  original screenshots were truncated or lagged, so the vsync timelines in `context/b1029b/orig/log.txt` are the
  reliable comparison.
- Whether the original's fast-forward advances the pick counters the same way ours does was not checked.
- Asked (□/△) replays were not re-checked against the original after B1029b.
- The slot-4 □ capture (`context/b1029/orig_ask4.txt`) was never analysed.
