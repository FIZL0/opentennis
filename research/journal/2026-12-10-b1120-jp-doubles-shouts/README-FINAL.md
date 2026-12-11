# B1120 — Japanese players' shouts checked against a Japanese doubles match

## Reproduced

- Before (main's code, `HST_FULL_TESTS=1 tools/check.sh -p hst-sim --test sound shouts_match_the_game`): US and Europe ran; the test skipped Japan with "skipped on SCPS-15113 Japan 1.00: its players' voice banks are its own, and no doubles match of it is recorded". Capture: context/b1120/before.txt.
- After: Japan runs and passes: 12 certain shouts, 9 by chance, 3 dives, 7 quiet strokes; all four players on their own character's bank; 1 whiff (shouted); call-outs at frames 724 and 1825.
- All 18 sound tests pass on US, Europe and Japan with `HST_FULL_TESTS=1`. Capture: context/b1120/after.txt.

## The run

- Booted the Japanese disc on PCSX2 copy 1 (v2.9.52, `HST_ISO=fixtures/discs/SCPS-15113.iso`). A fresh boot, so the system pcsx2-qt isn't needed; the block note's version problem only applies to loading the old v2.9.179 states.
- Menu path: Start through the logos, Push START, play data 1 (○), main menu → Right to みんなでテニス → ○, ゲームセレクト → Right to ダブルス → ○.
- Entry screen: each of the four slots Down to COM (the list is 1-A..1-D then COM) → ○; then ○ again.
- Characters: ○ for each. Only three characters are unlocked on that save, so player 4 got Eleanor again in costume 2.
- Final confirm: Aloha Beach clay court (court 2), umpire Suzuki, 1 set of 4 games → 試合開始 → ○; ○ skips the court intro.
- vpad gotcha: `tools/vpad.py send` returns before its own `sleep` commands finish. Wait for real between presses before taking a screenshot; queued presses had taken the menu into Challenge mode.
- Saved slot 8 as the first point started, kept as fixtures/m163a1a/jp-dbl-match.p2s.
- Banks: research/tools/fixture_spu.py on that state with `--shift 2140 --xb context/b1120/xb-jp` (an xbdump of the Japanese disc, made with `cargo run -p hst-data --bin xbdump`) → fixtures/m163a1a/spu_jp_dbl.csv. It holds four doubles voice banks: character 0's voices a and b, and characters 1 and 2's voice a; plus court 2's sound and the doubles gallery (galdv02a) banks.
- Recorded with PCSX2 at HST_SPEED=0.5: `tools/record_sound.py 8 9000 fixtures/m163a1a/jp-dbl-hits.bin hits` → 9000 samples, 9 dropped frames. record_sound.py needed no change.

## What changed

- crates/hst-sim/tests/sound.rs:
  - Japan added to VOICES.
  - New JAPAN_SHOUTS recording constant.
  - shouts_match_the_game has a Japan branch asserting sure >= 12, 4 banks, 3 dives, 1 whiff shout, 2 calls.
- The shout rules (stroke_shout, dive, whiff, call_out, own-bank, no repeat of last key) hold on the Japanese disc unchanged.

## Not verified / not 1:1

- The Japanese match's three reaction voices (sequence starts at vsync 37766, 39652, 46393) are unchecked: there is no view recording of that run, as with the European and slot-4 runs.
- Only three characters were unlocked on the save, so the match has character 0 twice (voices a and b). Other characters' Japanese voice banks are not exercised.
- 9 dropped frames in the recording; the test's frame windows cover them.
