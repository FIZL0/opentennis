# B992: △ Change Camera during an instant replay

During an instant replay, the original's △ restarts the replay from its serve with the next tracking camera. We had
no △ during replays. This entry covers what the original does, what we changed to match it, and what is still not
1:1.

## What the original does

Observed over PINE on the running game, from a save state at a □-asked replay, doubles. Captures: `context/b983a/tri1`
to `context/b983a/tri4`; hint screenshot `context/b983a/tri4/grid.png`.

- During a replay's serve or rally, △ starts the replay over from its serve. It counts as one more replay and one more
  asked replay. There is no cap of its own: every press restarts it.
- The restarted replay is the match's next replay, so its director picks that replay's tracking camera pair. The
  pairs went 0x06, then 0x15, then 0x10, then 0x09. In doubles, 0x08 shows as 0x09.
- The stroke and serve shot lists' counters carry on: the stroke list gave 0x38, then 0x33. The closing shot comes
  from the end lists.
- It fast-forwards to just before the highlighted shot, the same skip as any replay start.
- No serve close-up showed after a restart.
- The bottom hint reads "△ Change Camera ○ Skip".

## What we do

- `crates/hst-play/src/play/instant_replay.rs`: △ during a replay's serve or rally sets the replay pending again. It
  counts in `asked`, not in the point's `point_asked`, so Replays per Point does not hold it back. That cap is ours;
  the original has none. `start` on a restart queues the pads it logged so far plus the ones not played yet, and
  keeps the outside source it already holds. A new `restartable()` says when △ would restart. It is offline only.
  Online, △ is masked during a replay: presses there are this machine's alone, and a restart would split the
  lockstep.
- `crates/hst-play/src/play/replay_camera.rs`: the director re-initialises when the match's replay count changes
  while it is on. The restart therefore picks the next tracking pair, and the lists' counters run on.
- `crates/hst-play/src/play/instant_replay/hints.rs`: a "△ Change Camera" chip, using the Lob binding's glyph, sits
  just left of "○ Skip" in the same row. It shows while △ would restart. It lays out at any aspect ratio, with a
  unit test at several sizes.
- `crates/hst/src/main.rs`: HST_KEYS knows KeyL (△) and releases it, so scripted runs can press it.

## Checks

- Tests:
  - `triangle_starts_the_replay_over_and_ends_in_the_same_place`: □ asks, and △ mid-rally restarts. No pads are lost
    across the restart. The match state at the replay's end equals the state the point left. Counts: 2 replays,
    2 asked, 1 against the point.
  - `triangle_starts_the_replay_over_on_the_next_tracking_shot`: the camera is the second replay's tracking shot,
    from tick 0.
  - Hints tests extended.
  - `tools/check.sh -p hst-play replay`: 21 passed.
- Live: `--shot` run at 960×720 with scripted Space and KeyL. Captures `context/b992/tri43g`, log `context/b992/run.log`.
  Each L during a replay restarted it. Tracking went 0x6, 0x15, 0x10, 0x9, 0xf, 0x6, matching the original's order.
  The chip shows beside Skip: `context/b992/cam43/t020.4.png` and `tri43g/t014.4.png`.

## Not verified / not 1:1

- After a restart our director still cuts briefly to the serve shot, about 0.1 s before the fast-forward passes it.
  The original showed no serve close-up after a restart.
- Pad and touch chip glyphs are checked by unit test only. The captures are keyboard, so L shows as the key.
- Restart is offline only. Online, △ does nothing during a replay.
- The shot counters were compared over one replay sequence only, not across a whole match.
