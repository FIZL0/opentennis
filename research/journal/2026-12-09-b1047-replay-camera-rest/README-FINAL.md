# B1047 — filing the rest of the replay camera probe

## What happened

B1047 (part 1) probed the original's replay cameras and fitted rules (journal 2026-12-09-b1029-replay-camera-choice). Nothing was filed for what it left undone, so the person was asked what to do. They answered "File the rest as a task".

## Reproduced

- The plan index (`agent-runner plan`) showed no open replay task at all.
- B1047's "Left for B1029a" list had already landed as B1029b:
  - the director follows the rules;
  - the fixed tracking camera never blocks the close;
  - minimum hold;
  - test `replay_shots_hold_and_end_on_the_close` un-ignored and passing;
  - side-by-side sheet at `context/b1029b/sheet_orig_vs_ours.png`.
- What was still open were the unverified items in both journals' "Not verified" lists.

## Filed

B1057 (Presentation, normal priority, after B1029b), with those items:

- analyse the slot-4 □ capture (`context/b1029/orig_ask4.txt`, never analysed);
- re-check asked (□/△) replays against the original after B1029b, using the serve-to-close rule;
- confirm the inferred 0x5b→0x5c first-shot hand-over on the original;
- check whether the original's fast-forward advances the shot pick counters, as our instant skip does;
- spot-check lets, double faults and a doubles point;
- fit any difference into the director and add a test for asked replays.

## No code changed

Only the plan entry and this note were written.

## Not verified / not 1:1

Everything listed in B1057 stays unverified until it runs: the slot-4 □ capture, asked replays after B1029b, the 0x5b→0x5c hand-over, the pick counters during the fast-forward, and the rare points. No PCSX2 run in this session, because the task was only to file the rest.
