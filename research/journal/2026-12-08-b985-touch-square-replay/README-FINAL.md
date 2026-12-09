# B985 Touch pad □ (Replay) in a match

## Task

The touch pad hid □ in matches (B765), so touch players couldn't ask for an instant replay. Show □ while a replay can
still be asked for (the Replays per Point cap, `instant_replay::askable`), and hide it once that is used up.

Files: `crates/hst-play/src/play/touch_pad.rs`, `web/touch.js`.

## Findings

B983 (already in this branch's base, still in its merge gate) made the change:

- `touch_pad.rs` `labels` gives □ the word "Replay" when `instant_replay::askable` is true.
- `hidden_with` keeps □ on the pad only when it has a word.
- `web/touch.js` hides the browser pad's □ the same way (`play && !words[i]`).

`askable` covers the cap (`asks()` with `per_point`, and online once a point has been played). So B985 adds no new
behaviour code. It adds an end-to-end test that proves the behaviour.

## Test added

`square_shows_while_a_replay_can_be_asked_for`, in the `touch_pad` tests. It needs the ISO fixture and skips without it.

It runs a real bot match (`instant_replay::tests::app`) with Replays per Point set to 2. Each tick it runs the real
`menu_form` and `relabel` systems and checks:

1. In every rally, □ is off the pad.
2. In the post-point, once the board pauses, □ is on and says "Replay".
3. Pressing it (□ latched on slot 0) plays the replay.
4. At the end of that replay (still the post-point, 1 of 2 asked), □ is on again. Pressing it plays a second replay.
5. At the end of the second replay (2 of 2 asked), □ is off.

Observation: after a replay ends, the match goes straight to the next serve (`point_asked` resets). So "used up" is only
visible at the end of the last allowed replay, in its post-point. One later point allowed no replay, and □ stayed off,
as `askable` says.

## Reproduction

- Before: the test against `touch_pad.rs` from before B983 (commit `74ddd678^`, the code when B985 was filed). It fails:
  "□ not on the pad saying Replay with 0 replays asked (false, \"\")".
- After: this branch. The test passes, and all 14 `touch_pad` tests pass (`tools/check.sh -p hst-play touch_pad`).

Note: local `main` already has B983, so `main` passes the test too.

## Not verified / not 1:1

- The browser pad (`web/touch.js`) was not run in a browser for this task, only read. It uses the same words the Rust
  side sends, so it should follow.
- Not tried on a phone.
- Touch-pad presentation is ours. The original has no touch pad, so there is nothing to compare against.
