# T171: by-hand checks from the agent-runner "Try these by hand" list

Done. Three checks were on the list. Two are dropped as passed, one is partly failing (filed as B1181), and the
list keeps one Android check that no device here can run.

## The list before
- B1078: "HST_TOUCH=1 live drag on roster and Settings".
- B1093: "no stutter and no mid-match load lines on iOS/Android".
- B1160: "Picking by taps on a real phone".

## Devices used
- iPhone (15 Pro) over go-ios/WDA (`~/repos/iFizBox/tools/ui-15.sh`), with the v2.5.2 release IPA (build 8588)
  installed through `ui-15.sh install`. A real phone was needed because the iOS Simulator shows a black screen
  here (B1153), and two checks are about real-phone touch and frame pacing. The phone was taken from the lock
  and given back (`unlock`) at the end. One setting was changed by accident (Show FPS) and was set back to off.
- Android emulator AVD hst34 (x86_64), in its own `-read-only -no-window -port` instance, swiftshader. It ran an
  x86_64 APK built from main at de11d38 (`HST_ABIS=x86_64 tools/apk.sh`), because the release APK is arm64-only
  and the image has no ARM translation. The game ran at 9-14 FPS. The emulator was killed (exit 137, no OOM
  record) three times: once during the build and twice mid-test. It was stopped after the third.
- Screens: emulator in `~/repos/opentennis/context/t171/run1/`, iPhone in `~/repos/opentennis/context/t171/run2/`.
  Both are git-ignored and not in this journal.

## B1078 touch drag: partly fails, B1181 filed
Emulator:
- Slow 1 s drag on Settings > Graphics: list moved 86 px for 100 px of finger, nothing selected. Pass.
- 400 ms swipe: scrolled, no press. Pass.
- 50 ms flick starting on Frame Limit: opened its dropdown and did not scroll. Fail.
- 100 ms flick on Original Mode: toggled it On. Fail.

iPhone:
- Slow drag: 92 px for 100 px, nothing pressed. Pass.
- 80 ms flick: scrolled, no press. Pass.
- 60 ms, 60 px flick: carried on about 225 px with momentum. Pass.
- Roster: slow drag on a face scrolled the grid to the end of its short range and back, nothing picked. Pass.
- 10 ms flick (inside one frame): toggled Character Shading Off to On, no scroll. Fail, same as the emulator.

Cause, from reading `crates/hst/src/play/main_menu/pointer/system.rs`: drag is only detected while the finger is
still down (moved at least SLOP_DRAG). When the press and the lift land in the same frame, or no frame sees the
moved finger while it is down, the lift never compares its position with the start, so it fires a tap at the
start. Filed **B1181** (high).

Side finding: the Settings side panel's choice chips look like buttons, but taps do nothing (both devices). Filed
**B1182** (normal). The translucent "A controller can join here" bar over a CPU card on touch is deliberate
(B481/F135b). No action.

## B1160 picking by taps on a real phone: passes
On the iPhone (2.5.2), the select header shows "1P - Touch".
- Tap a face (Cody), then Confirm: "Touch / This machine" is ready.
- Tap "Tap to add CPU", tap a CPU face (Jun), then Confirm: "Everyone ready".

Done twice. Android was already shown by B1160 itself. Dropped.

## B1093 stutter and mid-match loads: iPhone passes play, one load line, B1183 filed
Two singles matches on the iPhone with Show FPS on. Match 1 went to "Game, Set, Match!" and into a rematch start.
Match 2 ran about 4.5 minutes, with several games and instant replays. FPS readouts were 52-60.

Game log: `Documents/hst-log.txt` cannot be pulled over AFC ("afc error code 1"). The file has two hard links, the
second in `Documents/logs/`. What worked: in the Files app, long-press, Duplicate, pull the copy with
`ios fsync pull`, then delete the copy. Copies of both logs were read in the session scratchpad (match 1 as
`hst-log-previous`, match 2 as `hst-log`). They were not kept.

Results:
- During play, no frame was over 40 ms in either match.
- The slow frames (150-167 ms, plus one at 37 ms) all fall at match starts and ends, under the loading or result
  screen. That is allowed.
- Frame splits are about 16.7 ms.
- Match 1: no "mid-match load" line.
- Match 2: one line, `mid-match load: image 413x64 Rgba8UnormSrgb on a child of play::camera_hint::Root at 328.98 s`.
  It came when the alternate camera turned on, about 5 s into the rematch.

Why it happened: a game controller is connected to the phone (log: "Gamepad 3818v0 connected"). The loading-screen
warm-up in `crates/hst-play/src/play/camera_hint.rs` only makes the chip when the last device was not touch. So a
controller press after starting on touch makes it a mid-match load. No hitch was visible, but it breaks B1093's
rule. Filed **B1183** (normal).

"First smash" was not singled out. The log does not name shots, so no smash could be confirmed in it. The whole
matches were checked instead, and they were clean in play.

Android: not done. The emulator at 9-14 FPS cannot show a stutter, and it kept being killed. No Android phone is
reachable from here (ACCESS.md lists none).

## The list after
Only B1093's Android part stays: "On a real Android phone, play a match through: no stutter in play". Why: no
Android phone is reachable, the emulator is too slow and kept being killed, and the iPhone passed.

B1078 and B1160 were removed. B1078's remaining failure belongs to B1181, which will recheck it.

The list's JSON was edited directly, because agent-runner has no per-check drop command. The old copy is kept only
in the scratchpad.

## Tooling notes (outside this repo)
- iFizBox `ui-15.sh lock` writes the caller's AGENT_SLOT into the lock. Another project's slot 1 finished, ran
  `ui-release.sh`, and freed my lock mid-test, which closed the app. Slot ids collide across projects. Workaround:
  `env -u AGENT_SLOT bash tools/ui-15.sh lock T171`. Worth a fix in iFizBox or agent-runner.
- `ui-15.sh shot` writes into iFizBox's `ref/15/screens/`. For task captures, use `ios screenshot --output=`.

## Not verified / not 1:1
- Android real-phone stutter: no device reachable. Left on the by-hand list.
- Touches on the iPhone were synthesized by WDA, not a finger. Timing and paths are exact, but a real finger's
  noise is not there. Fling feel on a real hand is not judged here.
- The emulator ran a main build (de11d38), not the 2.5.2 release. Its results are for main. The iPhone ran 2.5.2.
- "First smash" was not confirmed in the log. Whole matches were checked instead.
- Nothing here compares with the original game. These are touch, front-end and performance checks, which do not
  need to match it.
