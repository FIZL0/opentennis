# B958: Online matches run at a lower frame rate than offline

A player reported that online matches ran at a lower frame rate than offline matches on the same PC. The desktop
could not reproduce it. The likely cost is online's extra work per frame, and that work is now smaller. The phone
case, which the report came from, was not tested.

## What was asked

- Report: 9070 XT, 1080p, 120 fps cap, vsync off, doubles with 1 human and 3 CPU.
- Match report: `~/.local/share/hst/match-debug/2026-12-05_19-37-41.txt`. Its full log was pruned.
- The user later said they were on the phone when it happened. They asked to try a less powerful device if the PC
  did not show it.

## How it was measured

- Reproduction: `reproduced: no`.
- Online: a local host and join on this desktop (16 cores, 240 Hz monitor):
  `hst net host doubles --bots --relay off --play <iso>` and `hst net join <code> …`, with `HST_FPS` set on both and
  mashed pads from `HST_NET_MASH`.
- Offline: two autoplay matches for comparison.
- Stand-in for a weaker CPU: each instance pinned to one core with `taskset`.
- Results: no run showed lower fps online. Online and offline both held 240 fps (uncapped, vsync) or the cap.
- One earlier run with lag showed stretches locked at 60.0 fps, alternating between host and join. It did not come
  back. It looks like the compositor throttling a hidden window. Not explained.
- Not tested: the phone. No Android device was attached, and the iPhone rig is too heavy to drive unattended.

## Before

- Whole-process CPU differed a lot between online and the default offline court. Per-thread CPU on the same court
  (court 1) was close: the main thread used about 300 ms per second online and about 270 ms offline, at 240 fps.
  Most of the gap was the court, not netplay.
- Online runs logged "fps cap 120" but ran at 240. Offline honoured `--fps 120`. Not investigated. Noted only.
- Per tick, in a release build, the state save cost about 150 µs on top of a tick of about 280 µs:
  - snapshot: about 72 µs
  - desync hash: about 17 µs amortised (the state text is written every 30 ticks)
  - the rest: cell and bookkeeping

## What costs the time

- A rollback of k ticks costs k × (tick + save) in one frame. On a phone CPU that becomes a frame spike.
- The harness `online_tick_costs` showed that saving into ggrs' cell costs nothing extra over the snapshot.
- The snapshot's time was cloning read-only data that is loaded once at match start:
  - each effect's skeleton (bone names as Strings) and animation clip
  - each effect channel's key arrays
  - the camera-shot tables held by the cut-away director and the replay camera

## Changes

- The read-only parts are now shared (`Arc`) instead of copied:
  - `crates/hst-sim/src/effect.rs`: the Effect skeleton and clip, and the Track ticks and values. The serde `rc`
    feature is on, so the resync bytes do not change.
  - `crates/hst-play/src/play/cutaway.rs`: the Director shots.
  - `crates/hst-play/src/play/replay_camera.rs`: the shots.
- Nothing that changes during a match is shared, so results stay the same.
- `crates/hst-base/src/stall.rs`: a new diagnostic, only with `HST_FPS` or the fps log. Every 5 s it writes a line
  "match ticks X ms/frame (most Y ms)". This is the CPU time of Bevy's fixed loop per frame. Offline it counts ticks.
  Online it also counts rollback saves and re-runs. A phone log can now be compared with an offline one.
- Tests that pass: rollback (9), netplay (49), snapshot (11), resync, replay, effect, cutaway and replay_camera.
- Harness: `cargo test --release -p hst-play online_tick_costs -- --ignored --nocapture` (an ignored test in
  `crates/hst-play/src/play/netplay.rs`).

## After

Numbers, before → after:

- Harness, µs:
  - save: 36 → 9
  - restore: 27 → 8
  - tick: 85–86 (unchanged)
  - hash: 126–130 every 30 ticks (unchanged, about 4 per tick)
- Whole rollback session, per tick: 430 → 361 µs. This is 3502 ticks plus 2538 re-runs over 2 machines, with mashed
  pads and a 150 ms round trip.
- Real online match, 240 fps uncapped, "match ticks" ms per frame:
  - before 0.12–0.15 (`context/b958/thr-online`)
  - after 0.09–0.12 (`context/b958/after-online2`)
  - offline on the same court 0.07–0.09 (`context/b958/off240c`)
- Each instance pinned to one core, "match ticks" ms per frame:
  - before 0.27–0.34 (`context/b958/core1-lag`). `HST_NET_LAG` did not reach this run, so there were 0 re-runs.
  - after 0.22–0.29 (`context/b958/after-core1`)
- fps was 240 both before and after.

## Logs

- Phones (iOS and Android) kept only `hst-log.txt` and `hst-log-previous.txt`. A phone's online-match log was gone two
  launches later. This is likely why the report's log was pruned.
- Now phones also use the desktop's per-launch `logs/` folder. `logfile::launch_log` hard-links `hst-log.txt` to it.
- A launch that starts an online match renames its log to `…-online.txt`. That kind is pruned on its own, keeping the
  newest 20 per kind (players', `--shot` runs', online). So ordinary launches never push an online log out.
- Unit tests cover the pruning and the rename.

## Not verified / not 1:1

- The phone was not tested, and the drop was not reproduced.
- The iOS change was not compiled here. There is no Apple toolchain. Android was type-checked with the NDK.
- The 60 fps hidden-window stretches are unexplained.
- Online runs that ignored `--fps 120` were not looked into.
- The desync hash still costs a spike. It writes the full state text every 30 ticks: about 130 µs here, more on a
  phone.
- Rollback re-runs still cost a whole tick each.
- On storage without hard links (Android), the per-launch log falls back to `hst-log.txt` only.

## Follow-ups (not opened as tasks)

- A cheaper desync hash.
- Check the phone's "match ticks" line in the next online report.
