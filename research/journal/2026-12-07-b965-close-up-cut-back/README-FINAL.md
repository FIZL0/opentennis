# B965: fade back from the player close-up

## What was reported

Between points, the fade back from the player close-up to the court
started on a stale picture: the old court frame from the dissolve into
the close-up, not the close-up's own last frame.

Reproduced: no (visual).

## How I tried

Visual repro attempts, all on main's code, with
`HST_WEATHER_SEED=1234 HST_SIZE='320 180' HST_CLIP=N tools/shot.sh … --play --singles --court 1`:

- (a) All CPU (`--pads -,-,-,-`), 5000 frames at one tick per frame.
  Two cut backs (clip frames ~1726 and ~2970) both hold the close-up's
  own last frame, then fade to the court.
- (b) The same, with a temporary local change making the clip clock step
  two ticks per frame (like a slow device). Not committed. The cut back
  is still correct.
- (c) P2 on the keyboard (`--pads -,k,-,-`), with the skip button (KeyK)
  pressed every frame through `HST_KEYS=@file`. Three skipped close-ups,
  all cut back correctly.

The skip only takes once the score has settled, about 50 ticks into the
close-up, so in every case seen it came after the 14-tick dissolve into
the close-up.

Captures: context/b965/ (run1, run2, run3; sheets s1724.png, s2968.png,
r2_860.png, r3_*.png).

## Cause

Two code paths in crates/hst-play/src/play/cutaway_dissolve.rs can hold
the old court picture:

1. The "a frame of the close-up has been copied" flag was set by the
   tick after the copying pass was wanted, not by a frame that drew it.
   When two match ticks ran before a frame (a slow frame) and the second
   tick was the serve, the cut back held the picture the dissolve into
   the close-up had drawn: the old court.
2. A close-up that ends while the dissolve into it is still running
   (court still fading out under it) left that dissolve running past the
   cut back, so the old court kept fading out over the new court.

## Fix

- The flag is now set by the draw system on a frame where the copying
  pass actually draws (`Dissolve::copy_drawn`). Its render lands before
  any frame that shows the held picture.
- With no copy drawn yet, the cut back is plain.
- A dissolve into the close-up still running when the post-point phase
  ends (or the close-up leaves the screen) stops there: from the serve's
  first tick, while the close-up still shows, no old court over it, then
  a plain cut back. (The spec review caught that the first version still
  blended the old court over that one tick.)
- The tick's cut logic is split into `Dissolve::begin` and `Dissolve::cut`.
  This refactor preserves behaviour.

Before the fix, two new unit tests failed on main's logic (after the
behaviour-preserving refactor): `no_held_frame_without_a_drawn_copy`
("held a frame no copy drew") and `close_up_cut_short_cuts_back_plainly`
("the court before the close-up still fades out over the court").
Output in context/b965/before-tests.txt.

## After

- Both tests pass. `tools/check.sh -p hst-play cutaway_dissolve`: 6 passed.
- After clips (context/b965/after1, after3; sheets a1_44.png,
  a1_1294.png, a3_75.png, a3_945.png, a3_1364.png): run-out and skipped
  close-ups hold the close-up's own last frame and fade to the court.
  No frame shows the old court view.

## Not verified / not 1:1

- The reported stale frame was never seen in a capture. Whether either
  path is what the person saw is unconfirmed.
- Real-time play (uneven ticks per frame, phones, high-refresh screens)
  was not captured frame by frame.
- The plain cut when nothing was copied is ours. The original always has
  a frame to hold, so this was not checked against the original.
- The early-skip path could not be triggered in play, because the skip
  takes only after the score settles.
