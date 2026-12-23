# B1178 — set-winning instant replays: sound burst and banner at their start

## Report

User report, 2026-12-23 (video in `context/notes/uploads/`): set-winning and game-winning instant replays glitch
and play a burst of overlapping voices and SFX right as they start. Ordinary point replays are fine.

The video is a desktop monitor on a clay court, not iOS as the task guessed. From about 1.08 s the "Replay"
marker, the score panel and the serve-speed readout ("100 km") sit over a held court picture for about 0.6 s,
until the replay's first close-up at about 1.75 s. The burst (about 1.3 to 1.7 s) falls inside that held stretch.

## Cause

1. **Sounds during the run-up.** The replay restores the point's serve and runs the ticks up to the highlighted
   shot unseen. B1159a holds the 3D picture during this run-up, and the ticks are meant to be unheard:
   `replay_pace::hush` drops the tick's queued sounds, crowd and umpire words while `Pace::skipping`.
   But hush was a system ordered only `.before(play_sounds)`, not after `simulate`. In the app it therefore
   ran ahead of the tick's simulate and dropped nothing. A real app run (court 1, `HST_REPLAY_EVERY=1`,
   temporary sound log) logged 9186 hushed unseen ticks and 0 sounds ever dropped. Every own replay's run-up
   played its point's shots, bounces, voices and crowd (9 to 28 plays per replay in the first 1.5 s, all
   through `play_sounds`), squeezed into the fast run-up. That is the overlapping burst.
   Swing whooshes due on skipped ticks were also queued inside `play_sounds`, after hush.

2. **Visuals.** The HUD is not part of B1159a's held picture. The serve-speed readout, and on a set point the
   Set Point banner that the serve raised, drew over the held picture. The serve snapshot restores that banner
   state; in the test it was up for 70 of the run-up's ticks.

Why only set-winning replays: the game's own replays (not asked ones) fire, with the default replay option,
mainly for points that win a game or set (the decision's event > 0 branch). Only a set point adds the banner.
Asked and ordinary replays start differently. This "why" is inference from the replay decision and was not
checked on the user's build.

## Why B1025's check missed it

B1025 (journal `2026-12-09-b1025-asked-replay-pacing`) fixed asked-replay pacing and the cut-back frame. Its
checks were the `feel.rs` pacing tests (a long frame mid-replay, the serve pick) and by-eye checks against
PCSX2 slot 5 on ordinary points. None counted sounds during a run-up. None ran the real system order with a
court that has a sound bank (court 0 has none, so `play_sounds` plays nothing there). None replayed a
set-winning point. The double celebration voice it was told about was split off to B1034.

Hush's order relative to `simulate` was never pinned, so Bevy was free to run it first, and nothing noticed.

## Fix

- `play_sounds` (`crates/hst-play/src/play.rs`) now calls `replay_pace::hush` itself, after every system has
  queued the tick's sounds. The separate hush system is gone. Hush also drops swing whooshes due on a skipped
  tick, and returns whether it hushed. `play_sounds` holds the flight whistle off during the skip; it starts at
  the first shown tick if the ball is in the air.
- Umpire words while hushed: hush no longer clears the umpire's queued word. While hushed, `play_sounds` does not
  play her word, but still times it as if it had been heard: it sets the umpire-voice flag and her voice ticks as
  a played word would. Her "voice playing" flag feeds her step in the sim, so dropping the word would make her
  step differently in the replay than she did live. This way the replay's ticks run as they did on main.
- `crates/hst-play/src/play/popups.rs`: `unseen()` and `shown_banners()`. While a replay runs unseen, no
  banners, no serve-speed readout and no Set/Match Point jingle are shown.

Presentation only: no sim RNG and no match timing change. The umpire's word is timed but not played while
skipping (see Fix).

## Check

New test `play::popups::replay_jingle_tests::a_set_winning_replay_starts_clean` (needs the ISO). It plays a
singles bot match on court 1 with two one-game sets, forces a replay at every point that allows one, and runs
the full sound path into a test mixer. For each own replay it counts the sounds played, and the ticks the Set
Point banner would draw during the unseen run-up (and its first 2 ticks).

- main's code, fix reverted: **FAILS**. 12 replays. Sounds per replay: 55, 18, 7, 21, 34, 10, 14, 27, 11
  (set-winning, banner 70), 18, 12, 35. (`context/b1178/before.txt`)
- With the fix: **passes**, all 12 replays including the set-winning one, sounds 0, banner 0.
  (`context/b1178/after.txt`)
- Real app, same run before and after the fix (`context/b1178/run3` before, `run4` after; all-CPU, court 1,
  `--sets 2 --games 1`, `HST_REPLAY_EVERY=1`, temporary sound log, not committed). Plays in each replay's
  run-up went from 9 to 28 down to 1 to 9. The rest were the rain loop's four voices restarting after the
  replay's sound cut (once per replay, steady ambience), and the flight whistle (now held off by the whistle
  change, covered by the test).
- `tools/check.sh -p hst-play`: 509 passed (replay and snapshot tests bit-exact). Clippy clean.
- After the umpire change: `tools/check.sh -p hst-play` passed again (509 tests, the new test included).

## Not verified / not 1:1

- Not seen or heard by the user on their own setup. The app run was a `--shot` run with no audio output
  (plays counted in the mixer), not a keyed human run as the task asked. The forced-replay bot match reaches
  set-winning replays within seconds; a keyed run would need a human to win a set.
- The real app run was not repeated after the whistle change. Only the test covers it.
- Rain voices restart once per replay after the replay's sound cut (B1052). Left as is.
- The "Replay" marker and score panel still show over the held picture during the run-up. This is the same
  for every replay and was left alone.
- Whether the original shows the Set Point banner in its own replay was not checked against PCSX2. We hide it
  only during the unseen run-up.
