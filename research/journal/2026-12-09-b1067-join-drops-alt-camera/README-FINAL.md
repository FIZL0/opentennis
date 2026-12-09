# B1067 — a player joining mid-match breaks the alternate camera

## Cause
With 1P on the alternate camera against the computer, a drop-in 2P (`drop_in::apply` changes `Pads::seats` at a
point's set-up) puts humans on both teams. `alt_camera::step` then found no single team (`team()` = None) and
returned early, every tick, so the alternate camera stayed chosen and its last view stayed in `OwnCam::alt`. Select
then went to the split (`split_view::press`), but `plain_play` is false while `OwnCam::alt` is set, so both halves
showed the one main-camera picture: 1P's stale alternate view. Select again turned the split off, back to that same
stale view, and the alternate camera's own Select was never read (no single team).

## Fix
- `alt_camera`: remembers the humans on this machine; when they change mid-match, `drop_choice` resets the camera's
  whole state (choice, start choice, glide, fade, follow) and clears `OwnCam::alt` (removing the passive carrier),
  so the shared camera shows. The saved `camera.txt` choice is left for the next match.
- `split_view`: remembers who is human by seat; when it changes mid-match the split is turned off.
- Select then works as at a match's start (alternate camera with one team of humans, split with both).

## Proof
Two new tests in `split_view.rs` (they need the ISO):
- `a_player_joining_drops_the_alternate_camera`: 1P on the alternate camera, 2P joins → camera off, no stale view,
  the shared camera shows, no split; Select then splits with each half's eye behind its own human through the serve
  and rally, each half on its own camera (`plain_play`).
- `a_player_leaving_drops_the_split`: split, 2P leaves → no split, no alternate camera.

Before the fix (main's code) both fail (`the alternate camera is off`, `no split`); after, both pass. Saved outputs:
`context/b1067/before.txt`, `context/b1067/after.txt`. Reproduced: yes (by test, not on screen).

## Not verified / not 1:1
- Not checked on screen with a real second controller joining over the pause menu: the tests set the seats the way
  the drop-in does. Mid-match joining is our addition (no original behaviour to match).
