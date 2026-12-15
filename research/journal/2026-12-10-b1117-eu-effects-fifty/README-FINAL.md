# B1117: European disc at 50 Hz: sparks, trails, flight ribbon, markers and bounce effects

## Task

On the European disc the game runs at 50 Hz, not 60. The effects that count frames (sparks, the flight ribbon, swing trails) already line up, but the bounce marks and the red landing marker count ticks in a way that only fits 60 Hz. The goal: find which effects are off on the European disc, retime them, and prove each one against a recording of the European game.

## Method

Black-box only: no decompile was read. Each effect was recorded from the European disc (SCES-54535) on PCSX2 2.9.179, from the save state `fixtures/m169/eu-bot-late.p2s`, loaded into scratch slot 8. The recorders were `tools/record_sparks.py`, `tools/record_flight.py`, `tools/record_trails.py` and `tools/record_bounce.py` with `8 6500`, and the new `tools/record_marker.py 8 3000`.

The recordings are in `fixtures/b1117/` (git-ignored): `sparks_eu.bin`, `flight_eu.bin`, `trails_eu.bin`, `bounce_eu.bin`, `marker_eu.bin`.

The recorders now look up each release's addresses through `tools/rec.py`, and they use `tools/quiet.py`, T160's guard, now shared. It keeps only frames read while the game sits between updates, and drops catch-up frames. An earlier run with the old recorder had torn frames: for example, the newest flight-ribbon sample sat halfway along.

The test `crates/hst-sim/tests/effect_fifty.rs` compares the port with each recording bit for bit, every frame. After a skipped frame, it waits until the effect ends and resumes from the game's own state.

## Measured

- Hit sparks, the flight ribbon and glow, and swing trails already match at 50 Hz with no retiming. They count whole frames; the European game simply runs fewer per second. Checked: 47 spark bursts and 25251 spark frames; 45 ribbons and 43 glows; 54 swings and 1726 drawn frames.
- Bounce marks: at 50 Hz a mark lives 1500 frames, not 1800. That is 30 seconds either way. The longest life seen in the recording is 1499. The fade divides by the shorter life too.
- Bounce ring: its model plays at the European 96 ticks a frame, as B1108 found for the hit effects. 39 rings and 908 frames match.
- Red landing marker (chakudan_p): its looping pulse wraps every 100 frames, not 120. That is the same 96-tick rate. 10 wraps and 1057 frames match.

## Fix

- `Bounce::for_build` in `hst-base`: the mark life, plus the ring, crater and spray model rate.
- `BallBounce::for_build` and `LandingMarks::for_build` in `hst-base`.
- Both are wired in `play.rs` from the disc's build.

## Results

Before and after, on main's code:

- Before: the test fails at "frame 1 mark 0" (mark alpha with the 1800 divisor).
- With only the mark life fixed: it fails at "frame 224 ring weight 0".
- Without the marker retime: it fails at "frame 252 weight 0".
- With the fix: all 5 `effect_fifty` tests pass. So do the effect, bounce, bounce_debris, sparks, flight and trails tests, and the `hst-base` effects tests.

Reproduced: yes.

## Not verified / not 1:1

- The yellow smash marker (smash_p) and the smash crater were never shown in the recorded bot match, because no smash landed. They get the same 96-tick retime as the ring and the red marker, since they come from the same kind of model player. This is assumed, not recorded.
- Rain spray: the recorded court had no rain. It is retimed the same way, but not recorded.
- Drop-kind effects and other releases' 50 Hz variants were not recorded.
- Re-recording `tools/record_effects.py` (B1108's hit effects) with the quiet recorder was not done. B1108 already verified those.
- Follow-up: B1126 records a smash landing and a wet court to check these.
