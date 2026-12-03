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

- Port done (see "Port phase" below). Left open: the post-match result phase skip (B875); a side-by-side PCSX2 shot of characters 0, 10, 11 at the same moment.

## Port phase (2026-12-03)

- New module `crates/hst-base/src/hair_chain.rs` implements SPEC.md with the decompile locked.
  - Finds the `BoneCCnn` chain by name for characters 0, 2, 10, 11 (tip excluded).
  - Resets it to rest each drawn frame, then pushes tested joints out of the line-plus-sphere shape along the back, in the skeleton's own space.
  - Runs in Update after the poses (`character::animate`, `spring::swing`) and before the costume noise draw; registered in `crates/hst/src/main.rs`.
  - Mod characters with spring hair are left to `spring.rs`.
  - A disc-body mod drawn bigger scales the constants by its size.
  - `HST_NO_HAIR_CHAIN=1` turns it off, to compare.
- Tests (hst-base `hair_chain`):
  - a chain folded into the collar is pushed out onto the shape's radius, with the first bone untouched;
  - a chain already outside stays at rest (a clip's leftover reset);
  - the skip rule.
- Shots in `context/b870port/` (git-ignored; taken with a temporary local camera-follow tweak, not committed):
  - character 2 from behind, serve bounce: off = hair stops at the collar with a flicked strand (the user's report); on = hair hangs down past the shoulders to a point, as the user's PS2 picture shows.
  - From the side while she bends forward, the hair stands out behind her back, following the shape.
  - Characters 0 (ponytail) and 10 (curls): small change.
  - Character 11: no visible change at the moment shot.

### Not verified / not 1:1

- No PCSX2 screenshot at the same moment and camera: compared by eye against the user's PS2 picture of character 2 (same serve stance, similar back view). Characters 0, 10, 11 were only checked for nothing breaking, not against PS2.
- The "reaction asked for" in the skip rule is worked out from the clip playing, not a separately stored number: a doubles team clip counts as the point reaction it stands in for (so characters 0 and 2 keep the clip's hair there), any other clip as itself. A reaction the original asks for under one number but draws as an unrelated clip would differ.
- The post-match result phase skip (characters 0 and 2 keep the clip's hair in any motion) is not wired: hst-base can't see the match phase, and its poses are mostly reactions, which skip alike. Filed as B875.
- Orientation precision: host sine/cosine, not the original's approximations (rendering only has to look right).
- The asin +90° quirk is ported but no shot hit it.
