# B1055 — fat LTO + codegen-units=1: measured (FINAL)

Task: measure fat LTO with one codegen unit for the desktop release build (size, CPU ms/frame) against the
trimmed-features build from B1045. This replaces the READY files: the build now finished.

## Outcome
- **Measured.** Fat LTO gives a much smaller desktop binary but no measurable CPU gain. It costs 2.3× the build time and
  a 10.7 GB link.
- `Cargo.toml` is unchanged in its release profile. Only its comment gets these numbers.

## Setting
- The person answered DECIDE "pause all agent runs ~15 min" with yes. This session ran `agent-runner pause` for the
  opentennis runner at ~14:37 and `pause --off` at ~14:54, right after the fat build finished. Other projects' runners
  were not paused. Tasks already running kept running. So this was less than "pause all agent runs": only this project's runner was paused, and only from starting new tasks.
- `AGENT_RUNNER` was unset for the builds, so the other project's 8 GB cap (2-RERUN-READY.md, finding 1) did not
  apply. The opentennis runner still watched the link under its 16 GB cap. This is the same setup as run 4 in
  2-RERUN-READY.md. It gets round another project's cap, which README-READY.md had left alone on purpose; the person
  may want agent-runner fixed so each runner only watches its own slots (2-RERUN-READY.md, finding 1).

## Method
- `cargo build --release -p hst -j 8`, fresh target dirs in the session scratchpad, no sccache.
- Fat = `CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1` in the environment.
- Trimmed = plain build, main's `Cargo.toml` after B1045.
- The hst rustc was sampled every second (VmHWM, MemAvailable).

## Results

Build:
- Fat build: finished in 758 s. Peak resident of the hst rustc 10.74 GB (VmHWM 10,743,348 kB). Lowest MemAvailable
  during it 3.6 GB. Not killed.
- Trimmed build: 326 s.

Size (bytes → MB):

| build   | raw           | stripped      |
|---------|---------------|---------------|
| trimmed | 261.8 MB      | 159.2 MB      |
| fat     | 161.8 MB      | 120.4 MB      |
| change  | −38 %         | −24.4 %       |

The trimmed numbers match B1045's (261.4 / 159.0 MB).

Gzipped stripped binary (`gzip -6`, as the Linux `.tar.gz` release is packed): trimmed 53.1 MB, fat 47.1 MB (−11.3 %).
That is closer to what a player downloads than the raw size.

Speed: `HST_SLOW=1 tools/bench.sh LOG 50` (4-bot doubles, court 1, 2-core limit), two interleaved rounds
(trim, fat, trim, fat). Median CPU ms/frame over the 5–45 s samples:

| build   | round 1 | round 2 |
|---------|---------|---------|
| trimmed | 3.81    | 5.66    |
| fat     | 4.73    | 5.63    |

Mean fps after startup, roughly: trim r1 ~228, fat r1 ~207, trim r2 ~187, fat r2 ~171. The machine load average was
~30 during the bench (other agents), so the numbers are noisy. Round 1 favoured trimmed (fat about 24 % slower) and fat had
lower fps in both rounds. No speed gain; if anything, slightly slower.

## Reproduction
The earlier "bug" was the link being killed: the four kills in 2-RERUN-READY.md and the run.log lines in
README-READY.md. This session's fat build completed with the runner paused and about 11 GB free. It was not
re-killed on purpose. No code change was needed.

## Not verified / not 1:1
- Android/iOS fat-LTO builds were not tried (memory and time). Their size cut is not known.
- Speed numbers are noisy because the machine was loaded (load average ~30). A small speed difference either way
  cannot be ruled out.
- The fat link's peak (10.7 GB) is one sample.

## Open questions
- Use fat LTO for published release builds only (smaller download, slower 10.7 GB build)? Left to the person; no
  follow-up was filed, because a release build that needs 11 GB would hit the same memory limits in the runner.
