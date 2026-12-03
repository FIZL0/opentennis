# B888: bug report replay diverges from the recording

## What happened

The user's Save Bug Report from 2026-12-03 (recording 1796330914-2040133.hstrec, build 775fbad) is a Challenge singles match on Alpine Heights: Jun (human, Steam Controller) vs Cody. In the recording Jun won 2-0. Played back with HST_REPLAY, the match ran differently. All four replay runs were alike: Cody won two points, about 11 s and 18 s after the loading screen dropped.

## Ruled out

- Mods: the recorded mod list matches what is installed. The only differences are two mods with no version, which read as 1.
- Pad delivery: the replayed pad reaches seat 0, and the human serves and returns in the replay.
- Menu path: same menu steps, same `starting the match` arguments (`--chars 2,1 --pads 0,-`).

## Cause 1: presses under the loading screen (replay.rs)

When the replay's loading screen ends sooner than the recording's, the recorded frames still under cover are skipped. Their pad events were then applied live on the replay's first uncovered frame. The recording's loading screen had dropped those presses (`mode::hush`), so they should not have arrived at all.

The user's ✕ under the match's loading screen therefore skipped the intro at once in the replay, about 0.5 s earlier than in the recording (there, the first live ✕ came 0.49 s after the cover went). Every input after that landed on other ticks.

Fix: buttons pressed or released in skipped frames are still applied as held or not held. Their just-pressed and just-released flags are cleared after the input systems, except where the frame the replay plays as made that press or release itself (GamepadSettings thresholds).

## Cause 2: intro clock under the loading screen (play/intro.rs)

The intro's 60 Hz clock ran on real time while the loading screen was up: about 1.2 s in the recording, 0.26 s in the replay. So the intro and the first match tick fell on a frame that depended on how long that machine's load took.

Fix: the intro's clock and its skip wait now pause while the loading screen is up, as they already did for the pause screen. A player now sees the whole flyover rather than one partly eaten by the load.

## Also fixed: replay saves went to the player's folder

The replay's scratch data folder linked `bug-reports/` from the real data folder, so a Save Bug Report made during a replay landed in the player's own folder. The link is gone. Two such files from my test runs were deleted.

## Test

`bug_record/tests.rs`, `recorded_pad_match_plays_back_the_same`: a stand-in match (a pad press brings up a loading screen; after it, each frame's ✕ press or hold and stick input go into a trace) is recorded with a 20-frame loading screen and a ✕ under it. It is replayed with an 8-frame loading screen. The two traces must match.

`tools/check.sh -p hst-base bug_record` and `tools/check.sh -p hst-play intro` pass.

## Follow-ups

- B891: check that a fresh pad-played recording replays with the same points. The user's report cannot prove this, because it was recorded with the old intro timing.
- B892: HST_REPLAY writes hst-log.txt into the player's real data folder. My runs rotated the user's own hst-log.txt and hst-log-previous.txt away.

## Not verified / not 1:1

- The user's recording does not replay to 2-0 for Jun, or to the fastest serve of 76 mph, even with these fixes. It was recorded before them, with about 1.2 s of intro under the cover, and the intro's phase at the first match tick cannot be recovered from the file. Proof waits on a fresh recording (B891).
- The intro now starting when the loading screen drops is presentation only. The intro draws no sim RNG and its tick count is unchanged. It has not been checked against the original.

## Review notes

- First frame where the replay leaves the recording: recorded frame 5478, the user's ✕ under the match's loading screen. The recording dropped it; the replay applied it on its own first uncovered frame and skipped the intro. Every input after that landed on different match ticks.
- The intro change (in play/intro.rs, outside the task's file list) affects live play too: the flyover no longer runs hidden under the loading screen. It takes no sim RNG and its tick count is unchanged.
- The new test is the only one that sets the `LOADED` / covered globals, so it can't race with the other bug_record tests.
