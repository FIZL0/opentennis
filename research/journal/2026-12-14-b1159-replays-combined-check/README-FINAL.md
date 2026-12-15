# B1159: instant replays play wrong — combined check after B1159a and B1159b

## The report

Player report 2026-12-14 (3 times in 2 games of one match):
1. replays sometimes run very fast;
2. most open with the players twitching for about a second;
3. it feels like the whole rally is replayed.

Also asked: does the original play a serve/ace winner replay in slow motion?

## Split

B1159 was split in two:

- **B1159a**: the skip and catch-up are never drawn; the first drawn frame is the replay's own start pose. Journal `2026-12-14-b1159a-replay-skip-unseen`.
- **B1159b**: where replays start, and which play slow, as the original does on PCSX2. Ace replays now start 13 ticks before the serve and play it at half speed. Journal `2026-12-14-b1159b-replay-start-slow`.

Both landed on main. This entry is the parent's combined check.

## Reproduced on main (before)

- The live run on main before B1159a (log `context/b1159a/before2/log.txt`): all 13 replays drew their skip, 16 to 87 frames of fast-forward each ("frames of unseen ticks, K of them drawn" with K = all).
- `replay_pace::unseen::tests::replays_never_draw_their_unseen_ticks` failed on main: "221 replay frames, 63 ran unseen ticks, 63 of them drawn".
- `an_ace_replays_its_serve_in_slow_motion` failed on main: "serve at 252: left 336, right 239".
- Point (3): the original also starts a won-rally replay just before the last shot's swing (B1159b's PCSX2 capture). So the "whole rally" feeling was the drawn skip, i.e. point (1).

## After (combined, current main with both parts)

Release build, `--play --pads -,-,-,- --replays on --sets 1 --games 3`, `HST_REPLAY_EVERY=1`, `HST_WEATHER_SEED=1234`, hidden shot window, 300 s real time. Log: `context/b1159/combined/log.txt`.

- 14 replays. Every one: "0 of them drawn" (9 to 74 held frames each, the picture held still).
- Each replay's first drawn tick is 4 to 21 ticks before its last shot (e.g. shots ending 920 → first drawn 916; 676 → 668; 673 → 652). Never the whole rally.
- Replay 2 is an ace (one shot at 205): first drawn tick 191, 14 ticks before the serve's tick, so the serve is shown (in the slow row, per B1159b).
- No fast stretch, no twitch at start.

## Not verified / not 1:1

- The held still picture during the skip is not 1:1: the original shows a fast-forward there. It is held still at the player's request (B1159a).
- No ✕/○ skip was pressed in this CPU run, so the catch-up after a skip was checked only by B1159a's unit test, not in this live run.
- Not checked by eye on a phone, split screen, or iOS/Android (none reachable unattended). The hold lasts as long as the catch-up, and longer on a slow device.
- B1159b's open items stand (human-serve aces, double faults, smash, the ace held 71 ticks): see its journal.
