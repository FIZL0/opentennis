# T35: bug recorder, Save Bug Report, and replay

## What landed

A bug recorder that runs from launch, and a way to replay what it recorded.

- Code: `crates/hst-base/src/bug_record.rs` (session, recorder, dice and clocks), with `bug_record/file.rs` (the
  `.hstrec` format), `bug_record/replay.rs` (`HST_REPLAY`), `bug_record/report.rs` (the zip) and `bug_record/tests.rs`.
- Every session writes `<data>/bugrec/<unix secs>-<pid>.hstrec` (folder from `DIR = "bugrec"`). The newest
  `KEEP = 5` are kept; the oldest goes when a new session starts.
- File layout: the header `HSTREC 1\n`, then chunks of `[u32 LE length][raw deflate]`. The first line of the
  inflated text is a header JSON line. After it comes one JSON line per frame.
- Header fields: format, build, OS, session seed, unix time, UTC offset, launch args, `settings.txt`, the mods with
  their versions, and a snapshot of the data folder's small files.
- Snapshot rules: top-level `.txt`/`.json` files and `saves/` only, each up to 256 kB and 2 MB in all. It skips
  `hf-token.txt`, `mods-store.json`, `pipelines.json`, `hst-log*`, `desync-*` and caches.
- Frame fields:

  | key | meaning |
  |-----|---------|
  | `d` | real frame delta, in ns |
  | `c` | the frame was covered by a loading screen |
  | `k` / `jp` / `jr` | keys held / pressed / released |
  | `t` | typed text |
  | `p` | pad events |
  | `w` | window logical size |
  | `o` | fixed-timestep overstep, on the first live frame after a cover |

- Frames are written in chunks of 300, so a crash loses at most about 5 s. A panic hook flushes the rest.

### Pinned from the log

Menus that used unseeded randomness or the wall clock now draw from the session instead, so a replay can match them.
They go through `bug_record::dice`, `unix_micros`, `instant` and `local_hour`:

- main menu dice (Gauntlet rung picks)
- first-serve serve dice
- `menu_confirm_step` and `continue_rematch` rolls
- the loading hint
- the ceremony xorshift seed
- the clubhouse backdrop hour
- the daily date (`net/daily.rs` `today()`)
- `continue_screen` `now()`
- `Instant::now()` in `tour.rs`, `tour_screen.rs`, `online/cup.rs` and `online/team.rs`
- the match seed fallback in `main.rs`
- saved-match timestamps (`save_game.rs`), the character-pick voice roll (`previews.rs`) and the online host's
  random court roll (`online.rs`)

The bug report's own file name and "made" time use the real wall clock, because the session clock runs behind it
by every loading screen.

The session clock is the start time plus the frame time, counted only while no loading screen is up.

## Replay

`HST_REPLAY=FILE` plays a `.hstrec`. `HST_REPLAY=REPORT.zip#N` plays the N-th newest recording in a bug report
(`#0`, which is also the default when `#N` is left out, is the newest). A replay:

- forces the recorded keys through the scripted-key path, and ignores real pads;
- sets each frame's time delta to the recorded one (`ManualDuration`);
- applies the recorded window logical-size changes;
- runs on a scratch copy of the recorded data folder, in the system temp dir, with this machine's mods, voices
  and caches linked in.

Frames line up across loading screens. Loading-screen episodes are counted as covered rising edges. The frames
after the n-th loading screen line up with the recording's frames after its n-th. The replay waits up to 3600
frames for a loading screen to end, then warns and finishes. A replay that waits this long logs "this run went
its own way". A finished replay logs `HST_REPLAY: done`.

Other environment variables:

- `HST_NO_BUGREC=1` turns recording off. A replay records nothing.
- `HST_REC_SHOTS=DIR` (with `HST_REC_EVERY=N`, default 30): every N-th frame after each loading screen is saved
  as `DIR/eEE_fFFFFFF.png`, where E is the loading screens so far and F is the frame since the last one. The
  recording and its replay write the same names, so the two sets pair up.

## Settings → Save Bug Report

A new row in Settings → Gameplay, before Vibration.

- ✕ writes `<data>/bug-reports/bug-report-<UTC stamp>.zip`. It is a stored (uncompressed) zip with:
  - `about.txt`: the build, OS and arch, the time, the session seed, the mods with their versions, and
    `settings.txt`;
  - `recordings/*.hstrec`: the kept recordings. This session's is flushed first.
- On desktop the folder opens. The side panel says where the file went: the file name and the folder, with `~`
  for home.
- Phones save the file and show the path. They have no share sheet yet (see the follow-up tasks).
- The browser build has no recorder, so the row is hidden there.

## Verification

- Layout: the Settings page lays out at 1280×720, 900×900 and 1600×600.
- `unzip -t` accepts the saved zip.
- The folder opener was called (`xdg-open` stubbed).
- Tests: 8 in `bug_record/tests.rs`, covering the round trip (including a cut chunk), a short idle line, keeping
  the newest, the snapshot skipping secrets, the zip round trip, report save and replay load, forced keys, and
  dice. Plus `save_bug_report_row` in `options.rs`.
- `tools/webcheck.sh` passes. Replay is desktop-only on wasm.

### Replay of a Gauntlet run

Check: record a Gauntlet run that ends in a pause-quit into Run over, replay it, and compare the per-frame shots.

Record:

    HST_MENU=gauntlet-ladder HST_KEYS="3:Enter 40:Escape 42:ArrowDown 42.5:ArrowDown 43:ArrowDown 44:Enter 45.5:ArrowDown 46.5:Enter"

Replay with `HST_REPLAY`. 416 shots at 2048×1152 (2,359,296 px each):

| screen | shots | differing | max px differing | cause |
|--------|-------|-----------|------------------|-------|
| ladder | 20 | 20 | ~13k | 3D portraits load and pose asynchronously |
| match | 293 | 292 | ≤232 | HUD 1P face icon sharpness only |
| Run over | 103 | 103 | ~1130 | opponent face picture blank vs loaded |

The faces come from the previews baker cache, which fills in the background. Court, opponent, rung, scores and
the Run-over text match in both runs. A second replay against the first matches 410 of 415 shots, so replay is
deterministic. These are render-only differences, so per PLAN they get no follow-up task.

## Not verified / not 1:1

- Mouse, touch and window focus are not recorded.
- HashMap iteration order is not pinned.
- A replay uses the current command line and disc, not the recorded ones.
- Bevy's virtual elapsed time is not pinned across loading screens.
- Async asset and preview loading is not pinned (the shot diffs above).
- Phones have no share sheet yet. They only save the file. Follow-ups are filed.
- `pipelines.json` is not in the snapshot.
- Network play is not replayable, because the peers are live.
- Render and presentation clocks still read real time, so a recording and its replay may differ: the rain seed in
  `weather/rain.rs`, the match-stats dissolve settle, the tour bracket pulse and the roster card animation. These
  only affect presentation, so per PLAN no exact match is needed.
- Phones save the report but have no share sheet yet (B873 iOS, B874 Android).
- The row label is "Save Bug Report" in Title Case, to match the other Settings rows.

## Spec review

A fresh reviewer read the spec and flagged:

- the phone share sheet: missing, filed as B873 and B874;
- touch and mouse not recorded: listed above, not fixed;
- save times and two menu rolls not pinned: fixed (see "Pinned from the log");
- report timestamp read from the session clock: fixed, now the real wall clock;
- render clocks: noted above, not fixed.
