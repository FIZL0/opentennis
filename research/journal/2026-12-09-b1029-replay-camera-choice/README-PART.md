# B1029: instant replay camera choice (black-box, part 1)

## What was done

- Probed the original over PINE (PCSX2): slot 5 bot match with a replay forced at each point, and slot 4 with the
  □ button asking for replays (capture `context/b1029/orig_ask4.txt`, not yet analysed). Probe scripts:
  `research/b1029_replay_probe.py` (bot, forced) and `research/b1029_replay_probe_human.py` (human slot, □ asked or
  forced). Captures are in `context/b1029/`, `context/b1016/log.txt` and `context/b996/run1`.
- Added the test `replay_shots_hold_and_end_on_the_close` in
  `crates/hst-play/src/play/replay_camera/hold_tests.rs`. It is ignored until B1029a. It runs through the frame loop
  and checks: no replay shot but the last one is on screen for under 30 frames; every replay ends on a closing shot;
  a replay won by its last shot shows a close-up of it.

## Reproduced (before)

Bug reports `context/bug-reports/20261209-042054`, `-042436` and `-042616` (build 10f5ccf) show:

- The serve shot (0x1d) is shown for 0.33 s between two tracking shots.
- Shot 0x21 is shown for 0.01 s.
- Replay 3 stays on the fixed tracking camera 0x10 for its whole 912 ticks, with no close-up and no closing shot. A
  fixed tracking camera blocks the serve pick, and the closing shot only follows a shot that is listed.

## Rules fitted from the original

- Marked replay (the last shot won the point): fast-forward first. During it the serve shot flashes by (about 4
  vsyncs) and tracking 0x6 shows. Then comes the close-up of the hitter's swing, slowed, lasting 80 to 117 vsyncs.
  Then the closing shot, taken from the end lists (0x53 to 0x5a; shot 0x52 still sits between 0x37 and 0x4d), into
  the post-point. Then the cut-away 0x61 to 0x68. Tracking drawn before the close-up shows only a frame or two after
  the fast-forward.
- Unmarked replay (the last shot lost the point, or was an ace): nothing is drawn until about 20 ticks before the
  last shot. At the first drawn tick, a shot from the fast-forwarded replay's first-shot list is shown (0x5b, 0x5f,
  0x5d in turn), held for 18 ticks (about 37 vsyncs at half speed). Then it hands over to the next shot number
  (0x5b to 0x5c, 0x5d to 0x5e, 0x5f to 0x60). This was seen as 0x5f to 0x60 at ticks 1164 to 1182 and 0x5d to 0x5e at
  336 to 354. That shot holds to the replay's end and into the post-point. Then the cut-away. There is no closing
  shot from the end lists.
- Asked replays (□, earlier capture `context/b1025/orig_asked2.txt`): the serve shot is shown from the toss to about
  10 ticks after the serve, then it cuts straight to the closing shot.
- Pick and end windows per recorder kind, in ticks: serve (−10, 10), plain 10, and kinds 2 to 6: 20, 15, 30, 15, 15.

## Left for B1029a

- Make the director follow these rules. Unmarked own replays open on the first-shot pair at the first drawn tick; the
  pick counter already exists but is unused.
- A fixed tracking camera never blocks the close.
- Ours skips in one frame where the original's fast-forward is visible. A shot that would show only a frame or two
  after the skip (tracking before a close-up, the serve shot) is replaced by the next shot at the first drawn tick,
  with a minimum hold of about 0.5 s.
- Then un-ignore the test and make side-by-side sheets, ours against the original.

## Not verified / not 1:1

- No change to the director yet. No side-by-side sheets yet.
- The 0x5b to 0x5c pair is inferred from the other two pairs, not seen.
- The slot-4 □ capture is not analysed.
- Where the camera sits relative to the hitter and ball was logged (camera matrices in the captures) but not compared
  with ours.
- Pokes of positions or shot type were not done (optional in the brief).
