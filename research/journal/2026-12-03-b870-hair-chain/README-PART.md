# B870: stock back hair sits wrong (hair-chain body constraint) — spec phase

## What was wrong

- User report 2026-12-03: character 2 (girl with blue bow headband, white outfit). In ours her back hair stops at the collar and its strands flick up/out. On the PS2 it hangs straight down past the shoulders.
- Cause: the original bends the hair-chain bones (`BoneCCnn`) every frame with a geometric push-out that keeps the hair outside the player's back (see SPEC.md). We draw the chain rigidly at rest, and character 2's rest chain folds forward into the collar.
- Not the costume noise deformer (.NOI): its amplitude is tiny, and a shot with court life off looks the same.
- Not the skin weights or mesh: every skin entry of a character-2 vertex agrees on one bind position, and our rest equals bind for her.

## How it was found

- Compared our shots with PCSX2 screenshots (in `context/b870/`, git-ignored).
- Read the chain bones' local matrices from the running game over PINE:
  - character 2's Bone0202 bends about 5–25° more than rest, varying all the time, even at idle;
  - character 0's Bone0003 swings when running.
  - No gameplay clip keys these bones (only characters 0 and 2's reaction clips gu/di and their _set variants do).
- Found the per-frame constraint in the original and wrote SPEC.md (clean-room: this session writes no Rust).
- Checked it with a Python model on 5 save-state RAM snapshots (scratch slot 9, files in `context/b870/`):
  - it reproduced the game's own chain points within 6e-6;
  - the bent bones' orientation within 3e-4;
  - for all 9 non-skipped player-frames (characters 0 and 2, idle and rally).

## Result

- Disc check of every character's hair: only characters 0, 2, 10 and 11 have a hair chain and constants. All four are drawn at rest in ours today, so all four have the same fault (character 2 shows it most). Other characters have no chain.

## Not verified / not 1:1

- Characters 10 and 11: not in any captured state. Their constants come from the original's tables and they use the same rules, but the model was not checked against them.
- The skip in the post-match result phase was read from the original but not seen in a capture.
- The skip rule's reaction number (the reaction last asked for) was checked only in two reaction snapshots (49, 51).
- The asin quirk (+90° when the joint above is far inside) was read from the original; no snapshot hit it.
- Ribbons (character 2's bow) and the hair of characters without a chain were checked only from the model data (rigid on the head, no chain bones), not by side-by-side shots.
- Bent bones' orientation matches within 3e-4, not bit for bit (the original's approximate sine/cosine). Rendering only has to look right.
- No side-by-side screenshot after a fix yet: that is the port phase's job.

## Next

- Port phase (same task, decompile locked): implement SPEC.md on our posed skeleton for stock characters, before skinning.
- Compare `--shot` with `tools/screenshot.sh` at idle and in the serve stance for characters 0, 2, 10, 11.
