# B990 — which replay shots get the full-size smash burst

Follow-up to B984. The B680 spec (`research/journal/2026-10-26-b680-bounce-court-fx/SPEC.md`) says the smash burst's
clods are smaller when the replay's camera is not one of the close-up modes. B984 ported that rule, but it treated
"close-up" as `ReplayCamera`'s four close-up shots (0x56..0x59). The question was which shots really count.

## What the question was

- Which replay shots give the full-size smash burst, and which give the smaller one (size scale 3.0 → 2.5 on grass
  and clay; 2.5 → 2.0 on hard and indoor courts).
- The spec's numbers were right, but its name for them was wrong: shots 6..10 are the wide tracking shots, not
  close-ups.

## What the original does

- The camera mode byte the original reads is the replay's current shot number. Logged with
  `research/b990_replay_cam.py` on slot 5 with forced replays, the byte follows the shot number. Replays use tracking
  shot 6 between the scripted shots, plus serve, stroke and closing shots such as 0x1d, 0x45, 0x53, 0x61 and 0x5a.
- Disc data gives the replay tracking shots as 6, 8 (9 in doubles), 15, 16, 20 and 21.
- The smash burst is full size only under shots 6..10. Every other replay shot, close-ups included, gets the smaller
  burst.

## Measurement

Scripts: `research/b990_find_smash.py`, `research/b990_smash_pool.py`. Logs: `context/b990/run1`.

- Slot 5 was fast-forwarded to vsync about 32480 (scratch state 9). The live smash landed at vsync 32654. Its first
  clod size, 0.0855, matches the B680 fixture.
- The point's forced replay played the same smash at vsync 32852, under shot 0x53.
- That replay was run again with the camera mode byte written by hand from vsync 32840. The 30 clod sizes were summed:
  - shots 6, 8, 9, 10: total 3.3818 (min 0.0714, max 0.1411).
  - unpoked 0x53, and shots 5, 0xb, 0x56, 0x59: total 2.8182 (min 0.0595, max 0.1176).
- The ratio is exactly 1.2, which is 3.0 / 2.5.

## The change

- **`crates/hst-play/src/play/replay_camera.rs`:** new `ReplayCamera::full_size_smash()`. It is true when a replay
  camera is on and its shot is in 6..=10.
- **`crates/hst-play/src/play/bounce_debris.rs`:** passes `far = !full_size_smash()` to the smash burst.
- With no replay shot on, the clods are smaller. The original's mode byte is 0 then, which is outside 6..10.
- **Before this change** the port had it backwards for both groups: the close-ups (0x56..0x59) got the full-size burst,
  and the tracking shots 6, 8 and 9 got the smaller one.

## Reproduced

Yes. The new test `only_the_wide_tracking_shots_throw_a_full_size_smash` in `replay_camera.rs` failed on main's rule
("shot 0x6: left false right true"). It passes after the fix:

- `tools/check.sh -p hst-play only_the_wide_tracking`: 1 passed.
- `tools/check.sh -p hst-sim replay`: 7 passed.

## Not verified / not 1:1

- **Frames with no replay shot yet:** not measured. The log shows mode 0 there, so the rule makes the burst smaller.
  No smash was checked in those frames.
- **Hard and indoor courts (2.5 → 2.0):** only one replayed smash was measured, on slot 5's grass court. The hard and
  indoor case follows the same rule, but it was not measured.
- **By eye:** the port's replayed smash was not compared side by side with the original at the same moment.
- **Doc comment in `crates/hst-sim/src/effect.rs`:** the `far` field's comment ("a far shot (not a close-up)") now
  reads wrong. That file is outside this task's files, so it was left alone.

## Follow-ups

- Fix the `far` doc comment in `crates/hst-sim/src/effect.rs` whenever that file is next touched. No task is filed for
  it.
