# B1093a1: mid-match loads at the end of a match

## The task

Rest of B1093a. On a phone, the first point, the first smash and the first replay should show no stutter and the log should have no "mid-match load" lines. Play a human match with emotes to the result screen and fix what the guard names: emote voices, ceremony voice and music at match end, and hint chips after switching pad or keys.

## Reproduced (before)

Setup: desktop, release build, doubles, human on P2 driven by `HST_KEYS` (Space every 2 s, an emote key 1-4 every 6 s), `HST_TOUCH=1` (touch pad shown), `HST_REPLAY_EVERY=1`, `HST_FPS=1`, `--sets 1 --games 1 --replays on`, run in a hidden shot window until past the result screen.

- Base: main + F135.
- During play: 65 emotes, 18 replays, zero guard lines (emote voices, replays and touch pad words all clean).
- At match end the guard logged 18 loads ("mid-match loads: 18 in that match"):
  - disc read, 1597 kB
  - sound banks `SND/VOICE/PRIZE/PC_HV06.XB0` (ceremony voice) and `SND/BGM/BGMM_10.XB` (result music)
  - nine result-screen text images
  - the ceremony and result dissolve stills
  - the result screen's legend strip images and a touch pad glyph
  - the rematch snapshot

## What changed

- Picked up B1093a's unlanded work from `leftover/B1093a`. The guard is off once the match is decided. What follows match point (ceremony voice and music, the still held while the ceremony builds, the result screen) sits under the end screens' cover, and stalls under cover are fine (user decision 2026-11-18). Test: `mid_match_load_tests.rs`.
- Second run found a gap: the game starts a fresh score the moment match point is played, so "decided" from the score alone held only for a moment, and the guard came back on at the result screen (5 lines). "Decided" is now the score's match-over flag or the match's result table, which is kept from match point until the next match. A rematch starts a new match, so this cannot leak into it.
- Replay hint chips (Replay, Skip, Change Camera) are made under the loading screen for every device a player can switch to mid-match: keyboard, touch, and each connected pad, not only the one in use. Touch builds still show no chips. Test: `hints_devices_tests.rs` (`made_after_switch`: switching to touch, a pad or keys makes 0 new pictures).
- Conflict with B1096's touch-build check resolved, keeping B1096's check.

## After

- Run 2 (before the result-table fix): ceremony lines gone, 5 lines at the result screen.
- Run 3: zero mid-match load lines across the whole match (130 emotes, 20 replays), the ceremony, the result screen, Rematch, and the next match's first ~2 minutes.
- Found and filed as B1101, not this task's files: on this busy desktop (load average ~28) replays freeze for 90-720 ms when the skip button (✕/○) is pressed or a replay starts. The skipped ticks and the replay's unseen run-up run in one frame of the fixed-tick loop; the log's "match ticks … most N ms" equals the slow frame. This is not a load, so the guard is rightly silent.

## Not verified / not 1:1

- Not run on an iOS or Android device (none reachable unattended). Checked on desktop with the touch pad forced on (`HST_TOUCH=1`). Real touches cannot be scripted, so a keys-to-touch switch mid-match was not exercised live; the unit test covers it.
- No gamepad connected, so the pad-to-keys switch was checked by the unit test only.
- Smashes are not logged by shot type, so the runs cannot show that a smash happened.
- The replay-skip freezes above are B1101.
- The 38 ms frame right after the ceremony starts is under the still (cover). Left as is.
