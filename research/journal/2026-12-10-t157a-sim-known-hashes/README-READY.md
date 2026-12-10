# T157a — known-good hashes for hst-sim's recording tests: not applicable (needs a decision)

Task: give hst-sim's slow port-vs-recording tests the hst-oracle known-good-hash scheme from T157
(`crates/hst-oracle/src/known.rs`: normal run hashes the port's results, full comparison only under
`HST_FULL_TESTS=1`), to make `tools/check.sh -p hst-sim` faster.

## Timing (2026-12-10)

Debug test profile, with hst-sim and hst-data at opt-level 3. Each test run alone with `--exact`. The machine is
shared with other slots, so the numbers are noisy. Sum of all hst-sim tests ≈ 65 s run one at a time. A cold page
cache made the first pass much slower than the second.

Slowest tests on the warm pass:

- `player::pelvis_table_from_disc` 5.8 s
- `line_calls::live_ball_comes_to_rest_as_the_game` 4.1 s
- `swing::recorded_dives` 3.9 s
- `platforms::same_state_hash_on_x86_64_aarch64_wasm32` 3.3 s (already a hash test; cross-builds)
- `motion::nodes_ram` 2.5 s
- `timing::timed_launches_like_the_game` 2.2 s
- `motion::clip_sampler_ram` 1.9 s
- `live::live_ball_frames_match_the_game` 1.8 s
- `motion::arm_table_ram` 1.1 s

Run alone with a warm cache, `arm_table_ram` took 1.08 s and `live_ball_frames` 0.36 s. Much of the spread is
contention and disc reads.

## Finding

Unlike hst-oracle, no hst-sim test runs an emulator: hst-sim's dev-dependencies are only hst-sim and hst-data. In
hst-oracle the "original" side is the function oracle, which emulates the game's code; that is the expensive part
the hash skips. Here it is not there.

In every slow test, the recording or RAM image is the port's own input:

- each step is loaded from the recorded frame (live ball, dives, launches, rests), or
- the RAM image picks which character, costume or player the port computes for (arm tables, clip sampler, pelvis rows).

The comparison itself is a bit-equality check on values the port already produced.

Measured split:

- `live_ball_frames_match_the_game`: reading and parsing the recording 36–65 ms; building the court world from the
  disc 11–15 ms; stepping and comparing 101–118 ms per disc.
- `arm_table_ram`: RAM image read about 8 ms each; about 16 ms per player's arm table from the disc (the port);
  comparison negligible.

A normal run under the hash scheme would still have to read the recording and run the port, so it saves nothing.
It would only weaken the tests (a hash instead of a per-value diff message).

The real cost is disc parsing: the same XB archives are parsed again per test and per disc. Most disc tests run on
all three discs present (US, EU, JP). The other cost is the volume of recorded frames.

## Options for the person to choose (none promised)

- Cache parsed disc archives, skeletons and clips per test binary (a shared `OnceLock` helper in the test files).
- Run the EU/JP disc passes only under `HST_FULL_TESTS=1`.
- Do nothing: about 30 s per hst-sim run is acceptable.

## Not verified / not 1:1

None: no port changed. Timings are noisy (shared machine).

## State

READY. Needs the person's decision: drop the task or redirect it.
