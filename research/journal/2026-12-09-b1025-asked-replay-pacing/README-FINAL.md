# B1025: instant replay broken on iPhone after B1022

Reproduced: yes.

## Cause

The iPhone replays were ones the player asked for (a tap, the same as □: `Start::Toss`). Since B997 our code played
asked replays at full speed throughout. The original slows the marked winning shot in asked replays too.

Captured over PINE on PCSX2 with `context/b1025/probe.py` (outputs `context/b1025/orig_asked2.txt` and
`context/b1025/orig_asked3.txt`):

- Slot 4's □ replay of a won rally shot holds its swing and hit exactly as our won-rally-shot rows say (lead 6:
  10, 10, 9, 8, 6, 4, 2, 3, 5, 6, 6, 6, 5, 5, 5, 4, 4, 3, 3, 3, 2 frames a tick).
- Slot 3's □ replay of an ace plays every tick at one vsync.

## Fixes

Files: `crates/hst-play/src/play/replay_pace.rs`, `crates/hst-play/src/play/replay_camera.rs`.

1. Asked replays slow around their marked shot (`asked_slow`), and never use the half-speed row. Test:
   `an_asked_replay_slows_its_winning_shot`. It failed with the old full-speed plan: `(83, Full)` where
   `(83, Marked(Shot))` was wanted.
2. A long frame mid-replay: every replay frame runs at most 3 ticks' worth of real time (keeps real time down to
   20 fps; it was 250 ms). A slowed tick drops whole ticks of time banked before it (`hold_banked`), so a stall can't
   run slowed ticks back to back. Test: `feel.rs` `a_long_frame_mid_replay_still_slows_the_close_up`, with 105 ms
   frames right after each skip and every 25th replay frame. Before the fix: "close-ups at full speed: 0 of 13
   slowed". After: passes.
3. Camera hop: our asked replay showed a tracking shot (0x6), then the serve's pick (0x1d) for only 20 ticks around
   the serve (a third of a second), then tracking. The original shows the serve's pick from the first drawn tick to
   10 ticks after the serve. The serve pick now fires as the server begins the toss. Test: `feel.rs`
   `an_asked_replay_opens_on_the_serve_camera`. Before the fix it failed with `[6,6,6,...]` before 0x1d; after, it
   passes.

All 48 hst-play replay tests pass. Presentation only: no sim RNG or match timing touched.

## Spec review

- Kept the asked-replay slow motion. The reviewer flagged it as unasked, but it is the lost slow motion this report
  describes, since the iPhone replays were asked ones.
- Raised the per-frame cap from 2 to 3 ticks after the review noted that sub-30 fps devices would play replays slower
  than real time.

## Follow-ups

- B1025a: black frame before cut-away 0x66 on iOS/Metal.
- B1034: celebration voice plays twice.
- B1035: replay starts too soon after the point vs slot 5.
- B1036: post-point voice lines cut off at replay end.

## Not verified / not 1:1

- The black frame at the replay's post-point end on iPhone (`cutaway_dissolve` on Metal): no device here. Filed as
  B1025a.
- No replay of the user's own recording: HST_REPLAY recordings don't carry touches, so the iPhone match plays out
  differently. Reproduced on a desktop bot match on the frame loop, and against PCSX2 slots 3 and 4 (□ replays), not
  slot 5's game-own replay.
- The 105 ms stall itself (likely the skip frame's hundreds of ticks) isn't removed. The fix makes the replay robust
  to it. Not measured on the phone.
- Other camera hold times weren't compared shot by shot with the original. Only the serve-opening hop was found and
  fixed.
- The 3-tick cap per frame is our choice (presentation), not from the original.
