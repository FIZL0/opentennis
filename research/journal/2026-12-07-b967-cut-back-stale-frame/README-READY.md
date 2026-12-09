# B967: cut back from the player close-up, stale frame

## What was reported

Back from the post-point player close-up to the court, one stale frame
from an earlier dissolve flashed before the fade. Seen in a debug build.

Reproduced: yes.

## How I tried

Command on main's code (abbreviated; the key list has one resize every
second from frame 4 to 80):

`HST_KEYS="4:size=352,198 5:size=320,180 6:size=352,198 …" HST_WEATHER_SEED=1234 HST_SIZE='320 180' HST_CLIP=1760 tools/shot.sh … --play --singles --court 1 --pads -,-,-,-`

- With the window resizes: the Hyprland floating window bounces for one
  frame on each resize request, so the scene image and the dissolve's
  held picture are re-created about every 2 s. On main, both cut backs
  in the clip (clip frames ~497 and ~1726) faded from an old court
  picture, a rally frame with its pink hit effect, over the new court.
- Control, same seed, no resizes: correct. The cut back holds the
  close-up's own last frame.

Captures: context/b967/before1 (main), before2 (main, no resizes),
after6 (fix). A per-frame state log, from uncommitted instrumentation,
is in context/b967/before4.log, after4.log and after5.log.

## Cause

A resized image is a new GPU texture. Bevy only re-binds a material when
the material asset itself changes. The copying pass's material (it copies
the scene image into the held picture) never changed, so after the first
re-creation of the scene image it kept copying the scene image's old
texture: a frozen frame from before that resize. The held picture shown
at the cut back was that old frame.

In a debug build, the automatic graphics lowering the render scale
mid-match re-creates the scene image the same way. That is the likely
trigger for the person's report. The exact trigger was not reproduced:
a single render-scale change (via a temporary hook) and a single window
resize both came out correct on main.

## Fix attempt that did not hold

Touching the existing materials with `get_mut` so they re-prepare
removed the stale picture. But the held cut back then showed the live
court instead of the close-up's frame. The cause was not pinned down; my
guess is re-preparing the composite's material in the same frame its
image is re-created. Replaced by the fix below.

## Fix

In crates/hst-play/src/play/cutaway_dissolve.rs:

- When the scene image is re-created, the copying pass's quad gets a new
  material that reads it.
- When the held picture is resized, the composite's quad gets a new
  material too. The picture then counts as holding nothing
  (`Dissolve::picture_lost`): there is no frame to hold unless this
  frame's copy draws into it. A held cut back already on screen ends
  there, plainly.
- New unit test `remade_picture_holds_nothing`.

`tools/check.sh -p hst-play cutaway_dissolve`: 7 passed.

## After

Same resize run on the fix (context/b967/after6; after7 after the review change): both cut backs hold
the close-up's last frame, then fade into the next point's set-up.

## Not verified / not 1:1

- The person's exact trigger (debug build, automatic graphics) was not
  captured.
- Real-time play with uneven ticks per frame was not captured.
- A resize during the held frame itself now ends the cut back plainly
  (the picture's content is gone): a jump straight to the court instead
  of the fade. This is rare (it needs a resize in that quarter second),
  it is ours, and it was not checked against the original.
- Needs a human look: the before/after page for the person is waiting on
  approval of the fix.
- After the spec review, a picture resized in a frame no longer counts as
  holding a frame until a later frame's copy draws into it. So a resize
  in the frame or two before the serve gives a plain cut back with no
  fade (seen once in after7, first point). That is a plain cut, not an
  old picture.
