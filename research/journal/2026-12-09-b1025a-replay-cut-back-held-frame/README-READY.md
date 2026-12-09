# B1025a: the frame held at the cut back after an instant replay

## Report

The user's iPhone bug report (`context/bug-reports/20261209-042054/`, build 2.3.0) said that after an instant
replay they asked for, the post-point ended on a black frame around the replay's cut-away (code 0x66). In the
log the user took two screenshots at about 80.7 s, right as the replay ended ("culling back as set" = replay
over). That is the cut back from the replay's shot to the next serve, where the cut-away dissolve holds the
shot's last frame.

## Reproduced: partly

The cause is in `cutaway_dissolve`. While a replay plays, the dissolve's step returns early, so the copying pass
never copies the replay's own post-point shot. But the "a frame was copied" flag from the live point's shot
(copied before the player asked for the replay) survives the replay's rewind. On the next serve the cut back
holds that picture from before the replay: whatever the picture held at that time.

New test `crates/hst-play/src/play/cutaway_dissolve/replay_tests.rs`,
`the_cut_back_after_a_replay_holds_no_frame_from_before_it`: a bot match on the frame loop with the cut-away
director, and a replay asked for during the live cut-away. On main it failed with "the cut back after the replay
holds the picture copied before it" (trace: kept set at tick 566 of the live post-point, replay ran with keep
off, serve tick 0 started a held run). After the fix it passes, and it asserts the replay's own last frame is
held.

## Fix

`crates/hst-play/src/play/cutaway_dissolve.rs`, `replay_tick`: during a replay, a kept frame is dropped once no
shot is on screen (the replay's serve or rally), and the replay's post-point shot turns the copying pass on. So
the cut back at the replay's end holds the replay's own last frame, same as after a live point. The replay
itself still cuts plainly into its shot, unchanged.

Unit test: `a_replay_drops_the_frame_kept_before_it`. All 9 `cutaway_dissolve` tests pass.

Second fix, in `draw`: it used to mark a frame as copied on the same frame that turns the copying camera on. Now it
only marks it once the copying camera was already on for the frame before, so at least one frame has rendered the
copy before a cut back can hold it. On a very short shot (one frame of copying) the cut back is plain instead.

## Desktop render check

Release build, singles, P2 on keyboard. Space (□) was pressed during the live cut-away 0x61 by a driver script,
which then saved every frame from the replay's 0x66 cut-away to past the serve (`context/b1025a/before`,
`context/b1025a/after`). Before and after look the same, pixel for pixel, offset by 10 frames. In this match the
player stands still in the same pose in both shots, so the stale picture looked like the fresh one. Not black on
desktop (Vulkan). Re-captured after the second fix (`context/b1025a/after2`): the same hold and fade as before.

## Not verified / not 1:1

- The black frame itself: not reproduced. On desktop the stale held picture shows the live shot's frame, not
  black. Why the iPhone (Metal) showed black is not known. The fix stops any picture from before the replay from
  being held, which removes the frame the user screenshotted, but whether that was the black one needs the phone.
  Asked the person to check on an iPhone (Needs you).
- Whether the copy renders before it is held on Metal (the task's question): on desktop the copy renders on the
  frame it's turned on; on Metal it can't be checked here. The new one-frame wait covers a copy that doesn't render
  on its first frame, but not one that never renders (a pipeline that fails on Metal).
- Whether the original dissolves back from the replay's post-point shot to the serve as it does after a live
  point: not compared against PCSX2. We now treat it like a live cut back (held 2 ticks, 14-tick fade).

## Spec review

- The reviewer said the Metal question wasn't addressed. Fixed by the second fix (one-frame wait before a hold).
- The device check isn't possible here; asked the person (see above).
- The new test file `replay_tests.rs` is a test module of `cutaway_dissolve.rs`, kept as is.
- "A replay starting with a shot on screen keeps the old flag": the replay's serve and rally never show a shot, so
  the flag is always dropped before the replay's shot. The test trace shows no shot from the replay's first tick.
- The tests mirror `draw`'s rule in a helper, since the headless tests have no GPU.

State is READY because the person needs to check it on the phone.
