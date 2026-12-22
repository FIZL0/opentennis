# F150 merge human-like computer players

F150 brings the human-like computer players from concept/human-bot (F112 to F112c) into main. The user kept that branch on 2026-12-22.

## What merged

- concept/human-bot (tip 1458114d) merged into task/F150, which was branched from main 9785f69d. No conflicts.
- Merge commit 9bcfdae5: 42 files, +5616/-7.
- New: crates/hst-sim/src/bot/ (pad bots: dials, doubles, eyes, hands, head, lob, memory, pad, partner, style, switch), crates/hst-play/src/play/bot_pad.rs, crates/hst/src/play/main_menu/brain.rs, and the tests bot_* and human_cpu in hst-sim and hst-play.
- Small edits to hst-sim lib.rs, hst-play play.rs and legend.rs, hst main.rs and the main-menu files.

## Not merged

concept/human-bot-f149 (F149, the lob-run fix for partners) is not in this merge. F149 is still blocked on a decision: two chaotic count checks miss by one. Until that is settled it stays a separate task, to merge later.

## Tests

All passing after the merge:

- tools/check.sh -p hst-sim: 424 passed.
- tools/check.sh -p hst-play: 508 passed.
- tools/check.sh -p hst: 1048 passed.
- Named ones: bot_doubles_rally 1, bot_doubles 3, bot_doubles_switch 1, human_cpu 4, hst-play replay-filtered 93, hst-sim replay 13.

The replay tests are the proof that with the mode off, matches stay exact.

## Not verified / not 1:1

The human-like computer players are an addition, not a port, so there is nothing in the original game to compare them against. With them off, the replay tests are bit-exact. No PCSX2 run was needed.
