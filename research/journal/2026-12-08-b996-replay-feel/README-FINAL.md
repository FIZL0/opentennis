# B996: instant replays side by side with the original

Task: instant replays didn't feel like the original. Compare several replays side by side and fix each difference by eye (in-match presentation rule), without touching the sim RNG or match timing.

User, 2026-12-08: no culling and no anti-blocking during replays. That is not a difference to fix.

## How compared

- Original: PCSX2 on slot 5, with nine replays forced after points. A per-vsync RAM log of tick, phase, replay camera shot and replay state is in `context/b996/run1/orig.txt` (scripts `context/b996/orig*.py`, `seq.py`, `tl.py`).
- Screenshots: `context/b996/run1/shots/rN_vVSYNC_tTICK_sSHOT_pPHASE.png`, for example `r1_v8584_t855_s45_p3.png` (the close-up), `r1_v8768_t970_s61_p4.png` (the post-point) and `r1_v8540_t0_s00_p2.png` (the replay's start). Also `context/b996/run3/shots/r1_v8541.png`. PCSX2's F8 screenshots land 40+ vsyncs late and queue up, so their vsync names are approximate.
- Ours: a new frame-loop test, `crates/hst-play/src/play/replay_camera/feel.rs`. It plays an all-CPU singles match through the real FixedUpdate chain with replay pacing, and forces a replay after every point. It prints each replay's camera timeline and the frames held per tick. The ignored `probe` test prints the full timeline.
- A live `tools/shot.sh` run (`context/b996/ours1/sheet.png`) caught no automatic replay in an all-CPU match, only the Replay offer. The slot's environment also drew no court. So ours is compared through the frame-loop timeline, not screenshots.

## Differences found

| Difference | Original | Ours before | Now |
| --- | --- | --- | --- |
| Which shot slows | Slows the point's last shot (the winner), right as its close-up cuts in. | Slowed the second-to-last shot, so the close-up (17–24 frames) played at full speed. | Slows the last shot. |
| Lead-in | The slow-down starts on the tick the hitter starts the winning swing (the close-up's cut). The 62-frame lead-in is spread over the swing ticks. Replay 9: 4 swing ticks held 15, 15, 12 and 8 frames. The picture comes back the tick before the swing. | A fixed 2 ticks. | The lead-in follows the swing's length. `replay_pace` tracks each swing start. Test: `a_longer_swing_spreads_the_lead_in`. |
| Post-point | Cuts away to the players' reactions in the replay's post-point, as in a live point. | Held the replay's closing shot. | `cutaway.rs` runs in a replay's post-point. The cut-away director is kept across the replay's state restore, so its alternating side carries on. The match-ending point keeps its closing shot to the end, as before (B172). The test checks this. |
| Skip before the first draw | Skip is not drawn. | Drew one frame of the serve before the skip. | The skip runs before the first draw. B997 recorded the original's skip as unseen. |
| Per-shot-type slow motion | Replays 1, 4, 7 and 8 slow other ticks (replay 8 twice). | Not done. | Not done here. Choosing that row needs the decompile, so it is a follow-up: B1011 (spec first). |

Hints and marker: the "Replay" marker and "○ Skip" look the same. The turtle balloon in the original's shots is a gameplay balloon, not a slow-motion icon.

## Before / after

Before (`context/b996/before.txt`): "close-ups at full speed: 0 of 11 slowed". For example, replay 1's slowest tick is 348, and its close-up starts at tick 423 and lasts 20 frames.

After (`context/b996/after.txt`): all 12 replays slow on the close-up's first tick, with the tick before at 1 frame. Close-ups last 107–118 frames (the original's last 80–117 vsyncs). Each replay's post-point has a cut-away, except the match point's.

Test: `tools/check.sh -p hst-play replays_slow_on_the_close_up`. The `replay_pace`, `cutaway` and `instant_replay` suites also pass.

Reproduced: yes.

## Sim RNG / timing

Pacing and cameras only. The replay restores a snapshot and replays the same ticks. The live match is restored after it, so match timing and the match's sim RNG are unchanged. Reaction voices in the replay's post-point now depend on what its cut-away shows, as on the original.

## Not verified / not 1:1

- The skip: the original's RAM log advances about 20–25 ticks per vsync for 11–62 vsyncs from the serve to the shown tick, with camera shots changing meanwhile. Whether that fast-forward is drawn was not settled, because of screenshot lag. Ours keeps B997's unseen skip.
- Other slow-motion rows by shot type: B1011.
- The original's post-point holds some ticks for 4 vsyncs. Not chased.
- Sound and hint timing were compared only roughly, not frame by frame.
- Replays asked with □ (B997's) are not recorded again here.
- Ours was not screenshotted in a replay (see above).
- When replays trigger: forced after every point on both sides, so the trigger rule itself wasn't compared (unchanged).
- How a replay ends and hands back: in both timelines the replay runs its post-point, then the next serve follows; no difference seen, nothing changed. `instant_replay/hints.rs` untouched for the same reason.
- An ace (a single shot) has no swing to measure and keeps the old 2-tick lead-in; no ace replay was recorded on the original.
