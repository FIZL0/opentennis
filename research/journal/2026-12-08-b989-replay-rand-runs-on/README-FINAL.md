# B989: rand() runs on through an instant replay

## What changed

- **Before:** the port put the whole RNG back at a replay's start (the serve's snapshot). So after the replay, `rand()`
  was exactly where the point had left it, and the next point's seeds were those of a match with no replay. The
  original never rewinds `rand()`.
- **Now** (`crates/hst-play/src/play/instant_replay.rs` `start` and `end_queue`, new module
  `crates/hst-play/src/play/instant_replay/carry.rs`):
  - At replay start the live `rand()` is kept after the serve's state goes back, so the replayed ticks draw on from
    it. Each replayed tick draws what it drew live (the lens flare's 24).
  - The port's replay debris (blades thrown at replayed bounces and dives) draws on its own copy of `rand()` (FootFx
    crand, presentation only, from B984). The number of draws that copy made during the pass is added to `rand()` when
    the replay's pads run out, or when △ starts the replay over (B992).
- **No special fast-forward draws.** The original's fast first part of a replay is the point's ticks re-run at about
  20 per frame, each drawing the flare's 24, plus the debris bursts at bounces. The re-run ticks give those draws, so
  none were added.
- **Test changes:**
  - `same` in `instant_replay.rs` now ignores `rand()` and the flare's brightness, since they run on.
  - The won-game test presses □ only on points that allow a replay. With the new seeds, one game's point became a
    rally past the recorder's limit, which the game correctly doesn't replay.

## Findings in the original

Script: `research/b989_rand_replay.py` (B984's script, forcing a replay of chosen points: `force=2,3`). Slot 5, doubles
bot match, grass. Data: `context/b989/run1/forced23.tsv` and `context/b989/run1/forced3.tsv` (log:
`context/b989/run1/forced3.log`).

- **Point 2** (replay forced 32 ticks after the point ended): live from the serve set-up to the replay request = 1152
  ticks (27648 draws). The replay drew 28518 = 1152 × 24 + 870. The 870 = 8 bursts of 90 in the fast part, plus 90 and
  60 in the slow part.
- **Point 3** (separate run): live 718 ticks. The replay drew 17592 = 718 × 24 + 4 × 90. Exact.
- **Model:** the original's replay draws = the live draws from the serve to the replay's request, plus the debris
  bursts (90 = 30 blades × 3 spins; one burst of 60 seen, not identified). After the replay, the post-point carries on
  as live, and the next point reseeds from the carried `rand()`.
- A few frames read torn (pairs like 575 / 481 that sum to whole ticks). The totals are exact.

## Reproduced

Yes. New test `rand_runs_on_through_a_replay` (`carry.rs`). A `rand()` draw every tick stands in for the flare, which
the headless app doesn't tick.

- Without the fix: `rand() after the replay vs the point's end (739 ticks replayed) left: 0 right: 739`
  (`context/b989/before.txt`).
- With it: the test passes. `tools/check.sh -p hst-play` gives 376 tests passing (`context/b989/after.txt`).

## Not verified / not 1:1

- **Debris draw count per replay:** the port's count is not checked against the original. It rests on B984's blade
  port (30 blades × 3 spins per first bounce; B991 checks the blades). The original's 60-draw burst is unidentified,
  so the port may not make it.
- **Order within a tick:** the original draws the debris spins and the flare from one `rand()`. The port draws the
  debris on its copy and adds the count at the pass's end. The final `rand()` is the same. The blade spins' and the
  flare's values during the replay differ (presentation only).
- **No end-to-end check of the next point's seed against the original:** the port can't play the save state's match,
  so the proof is the draw-count model (two replays in the original) plus the port test.
- **✕/○ skips during a replay and △ restarts:** the port runs (or re-runs) those ticks with their draws. The original
  was not captured for these.
- **No foot effects resource (headless runs):** the debris' draws can't be counted there, so they are not added.

## Follow-ups

none
