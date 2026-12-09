# B1057: asked replays and the replay pick counters, checked against the original

## What was checked (black-box over PINE, presentation only: close, not 1:1, user 2026-12-09)

- Slot-4 □ capture `context/b1029/orig_ask4.txt` (11 asked replays), analysed for the first time.
- Older slot-5 capture `context/b1016/log.txt` (27 forced game-own replays), and a new rerun
  `context/b1057/run2/log.txt` (the same 27, deterministic; the match ends after replay 27).
  Probe: `research/b1057_first_shot_probe.py`.
- New slot-4 probe `research/b1057_triangle_probe.py` (`context/b1057/tri1/log.txt`): □ on each point, △ once in
  the first replay's rally.

## What the original does

- Asked (□) replays are drawn from the serve set-up and open on the serve shot. The serve list's next shot is used in
  turn: one list 0x1d, 0x21, 0x1e, 0x22, 0x1f, 0x23, 0x20 for both servers. It holds for about 7–20 ticks after the
  serve (about 35–115 ticks in all).
- A point the serve ended (3 of 11) cuts straight to the closing shot. This is the only case of the old rule
  "serve, then straight to the closing shot" (from B1029 / b1025's short point). It is not the general rule.
- A rally goes to tracking shot 0x6, then the close-up of the winning shot (slowed), then the closing shot from the
  end lists, then the cut-away. This is the same as a marked game-own replay, but the rally is shown at full speed.
- Every replay with no △ tracks on 0x6 (all 37 in the two matches).
- After one △, the restarted replay and every later replay track on 0x15 (never 0x14). The restarted replay shows no
  serve shot: 0x15 is on screen from its tick 1.
- Unmarked game-own replays (the last shot lost the point, or an ace) never advance the serve list. Serve shots ran
  0x1d, 0x21, 0x1e, [unmarked], 0x22, and again ...0x1e, [unmarked], 0x22 at replays 26/27.
- The first-shot list (0x5b, 0x5f, 0x5d) advanced exactly once over the 24 marked replays between the two unmarked
  ones (0x5f at replay 4, 0x5d at replay 26). So marked replays' fast-forward does not advance it.
- The 0x5d to 0x5e hand-over was seen (ticks 336 to 354). 0x5f to 0x60 was seen again.

## Reproduced (before, main's code)

- New test `asked_replay_opens_on_serve_then_closes` failed:
  `[6, 1] asked 2: rally not tracked on 0x6: [(21, 5e), (15, 2da), (33, 76), (5a, 7a), (0, 74)]`.
  Ours picked the tracking pair by the match's replay count (0x6, 0x15, 0x10 fixed, 0x8, 0xf in turn). So replay 3
  could sit on fixed 0x10 (the old bug-report replay 3). Saved: `context/b1057/before_asked.txt`.
- New test `unmarked_replay_leaves_the_serve_list` (with the tracking fix, without the skip fix) failed:
  `[3, 6]: unmarked true, serve counter 3 -> 4`. Saved: `context/b1057/before_serve_counter.txt`.

## What changed

- `crates/hst-play/src/play/replay_camera.rs`: the tracking pair, and the shot within it, follow the match's △
  changes (new field `changes`), not the match's replay count. This fits all the evidence: 0x6 with no △; 0x15 after
  one; B992's 0x6, 0x15, 0x10, 0x9 over repeated △.
- `crates/hst-play/src/play/replay_camera/hold.rs`: `unseen_unmarked`. A game-own replay with no marked shot picks
  nothing before its first drawn tick, so its unseen skip leaves the counters alone.
- New `crates/hst-play/src/play/replay_camera/asked_tests.rs` with three tests:
  `asked_replay_opens_on_serve_then_closes`, `unmarked_replay_leaves_the_serve_list`,
  `changed_camera_carries_to_later_replays`.
- `crates/hst-play/src/play/replay_camera/hold_tests.rs`: `app_of` made `pub(super)`.
- After the fix all three pass. `tools/check.sh -p hst-play replay` gives 63 passed.
- Ours after the fix, example asked timelines (shot, frames in hex):
  - `[(1d,5e),(6,83),(38,6f),(53,6d)]`
  - serve-ended point: `[(22,5e),(55,71)]`
- Original, slot 4: serve 0x1d 93 vsyncs, 0x6 145, close-up 0x38 116, closing 0x53 about 106.

## Not verified / not 1:1

- The 0x5b to 0x5c hand-over is still inferred. Slot 5's bot match ends after 27 replays with only two unmarked ones,
  so the third (0x5b) never comes up. No other bot-only state was seen.
- The original's first-shot counter at a fresh match is unknown. Slot 5's state already sits at 0x5f. Ours starts at 0x5b.
- The within-pair choice after many △ (whether 0x14 ever shows) is fitted, not seen. Only up to three △ restarts were
  observed (B992).
- Lets, double faults and doubles points were not spot-checked on the original. No doubles or let/double-fault point
  came up in the captures, and slots 3/4/5 give no way to force one. Ours treats them by the same rules.
- After a △ restart the original shows no serve shot. Ours still cuts to it briefly (known since B992, not changed here).
- Serve-shot hold length is not matched tick for tick. Ours ends 10 ticks after the serve; the original 7–20.
- Mod characters not checked.
