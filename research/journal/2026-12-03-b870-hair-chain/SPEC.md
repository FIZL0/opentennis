# B870 spec: back hair kept outside the body (the hair-chain body constraint)

This is the clean-room spec. It describes the original's behaviour in words. The port session works from this, the
RAM snapshots and screenshots.

## Summary

- Some stock characters have a chain of hair bones down their back. The original does not leave these bones at rest.
  Every frame, after the skeleton is posed, it resets the chain to rest and then bends it so the hair stays outside a
  rounded shape along the player's back.
- It is a pure geometric push-out, recomputed from scratch each frame. It keeps no velocity and no state between
  frames, and has no gravity or spring. The constant small wobble seen at idle is just the idle body motion passing
  through the constraint.
- We draw the chain rigidly at rest. Character 2's rest chain bends forward into the collar, so in ours her hair stops
  at the collar and the strands flick out. On the PS2 the constraint swings it back out, so it hangs straight down past
  the shoulders.
- The costume noise deformer (.NOI) is not involved. Its amplitude is tiny, and the hair looks the same with it off.
- Our mods-only spring chains (`spring.rs`) are a different thing. Its note "stock characters have no spring joints"
  stays true. This constraint is a separate, stock-only step.

## Which characters, which bones

- The chain is found by bone name: `Bone` + the character number (two digits) + the index (two digits, 01 to 05),
  for example `Bone0201` to `Bone0205` for character 2.
- Look up 01, 02, … in order and stop at the first missing name or after 05. Let *found* be the number of bones found.
  - If *found* is 2 or more, the chain uses its first *found* − 1 bones; the last bone found (the tip) is never
    looked at and just follows its parent.
  - If *found* is 0 or 1, use that many.
- Call the bones used `b0 … b(n−1)`, with `n` their count. `b0`'s parent is the head bone.
- Only characters 0, 2, 10 and 11 have constants (below). Every other disc character has no `BoneCCnn` chain, so
  nothing happens for them.
  - Disc check (our models):
    - character 0: `Bone0001` to `0005`
    - character 2: `Bone0201` to `0205`
    - character 10: `Bone1001` to `1004`
    - character 11: `Bone1101` to `1105`
  - So n is 4 for characters 0, 2 and 11, and 3 for character 10.

## Per-character constants

| character | E: back offset | R0: radius at the first tested joint | R1: radius at the last tested joint |
|---|---|---|---|
| 0  | 0.10 | 0.11 | 0.11 |
| 2  | 0.08 | 0.11 | 0.11 |
| 10 | 0.10 | 0.12 | 0.00 |
| 11 | 0.18 | 0.10 | 0.10 |

Fixed for all characters:

- Upper back point: 0.04 back from the Spine2 bone (see below).
- Lower back point: 0 back from the Pelvis bone.
- Side clamp: ±0.05.

Units are the skeleton's own (the same units as our joint translations). The original adds a second per-character
offset to E. That offset is 0 for every character, so only E matters.

### Radius per joint

Joint `k` is tested for k = 2 … n−1. Its radius is `r_k = R0 + t·(R1 − R0)`, where:

- if n < 4, then t = 0;
- otherwise t = (k − 2)/(n − 3), clamped to at least 0.

(Joints 0 and 1 also get a radius of 0.005. It is never used.)

## When it runs, and when it is skipped

The constraint runs once per frame for each player, after that player's skeleton has been posed for the frame (clips
applied) and before drawing. It reads world transforms from that pose.

Skip rule. Characters 0 and 2 have flags in two tables, A and B. Every other character never skips.

- Table A skips characters 0 and 2.
- Table B skips character 0 only.

Which table applies:

1. In the post-match result phase (see Open questions), use table A.
2. Otherwise, if the player's current motion (clip) number is below 44, nothing is skipped.
3. Otherwise (motion 44 or higher, the reaction clips), if the player's second motion number is 48 or higher, use
   table B. If not, use table A.

When skipped, the chain is left exactly as the animation posed it: no reset to rest and no push. This matters because
characters 0 and 2 have reaction clips that key the hair bones themselves (the `re_pcNN_gu`, `re_pcNN_di` clips and
their `_set` variants key `Bone??02` to `Bone??04`). In a snapshot with character 0 in reaction clip 51 (skipped), its
`Bone0002` to `0004` sit off rest as that clip has them.

## The step

Everything is in game space: Y down, row vectors, a point times a matrix. Our Bevy space is (x, −y, −z). That is a
proper rotation, so cross products and the rules below carry over unchanged if the port works in Bevy space.

### 1. Reset and rest positions

- Set each chain bone's local transform to its rest local (the model's own rest local for that bone, as in
  `node_local`).
- Recompute the chain's world transforms from the head's current world transform down.
- Let `p_i` be the world position of joint `b_i` for i = 0 … n−1.

### 2. Body frame (once per step)

- `H` = head world position.
- `A` = Spine2 world position minus 0.04 × Spine2's world z axis. (Its z axis is its matrix's third row.)
- `B` = Pelvis world position (offset 0 along the Pelvis's z axis).
- Build the body frame from these:
  - Down axis: `Yb = normalize(B − A)`.
  - Side axis: `Xb = normalize(Yb × (−Spine2 z axis))`.
  - Back axis: `Zb = normalize(Xb × Yb)`.
  - Origin: `A`.

### 3. For each tested joint `k = 2 … n−1`, in order

Each joint uses the current points, including any changes the earlier joints made.

1. **Side offset.** Take `s` = the side coordinate of `p_k` in the body frame, `(p_k − A)·Xb`, clamped to ±0.05.
2. **Spine line.** Its top is `T = H + s·Xb + E·Yb` and its bottom is `Bot = B + s·Xb`.
3. **Line frame.**
   - y axis: `y = normalize(Bot − T)`.
   - x axis: `x = normalize(y × (p_k − T))`.
   - z axis: `z = normalize(x × y)`. It points from the line straight out toward `p_k`.
   - Local coordinates of a point v: `(x·(v−T), y·(v−T), z·(v−T) − E)`. Note the "− E": local z is the distance out
     from the line, less E.
4. **Above the top.** If `p_k`'s local y is 0 or less (it is level with or above `T` along the line), rebuild the
   frame:
   - z axis: `z = normalize(p_k − T)`.
   - x axis: `x = normalize((Bot − T) × z)`.
   - y axis: `y = normalize(z × x)`.
   - The same "− E" applies to local z.

   Now `p_k`'s local coordinates are (0, 0, |p_k − T| − E): in effect a sphere around `T`.
5. **Test.** If `p_k`'s local z is less than `r_k`, the joint is inside, so push it out:
   - `q` = local coordinates of `p_(k−1)` (the joint above), and `d = local(p_k) − q`.
   - `θ0 = atan2(−d.y, d.z)`. This is the segment's angle in the frame's y–z plane.
   - `a = q.z − r_k` and `L = sqrt(d.y² + d.z²)`.
   - `β = asin(a / L)` if `|a| < L`; otherwise `β = +90°`. (Quirk: +90° even when `a` is negative.)
   - Target angle `θ = −90° − β`. Rotation `φ = θ − θ0`, wrapped to the nearest equivalent in (−180°, 180°].
   - Rotate about the frame's x axis through `q` by `φ`. Each offset from `q` keeps its x and has its y–z angle
     `atan2(−y, z)` increased by `φ` (its length is kept). With this, `p_k` lands exactly at local z = `r_k`, hanging
     below `q` along the line.
   - Apply the rotation to every point `p_j` with j ≥ k.
   - Apply the same rotation to bone `b(k−1)`'s world orientation. Its world position stays where it is. Its new local
     transform is the new world relative to its parent's world, and its local translation stays the rest one.
   - Recompute the world transforms of `b(k−1)`'s descendants from their (rest) locals.
6. If the joint is not inside, nothing changes for it.

So `b0` is never bent. Only the bones above tested joints bend: `b1` when joint 2 is pushed and `b2` when joint 3 is.
The tip follows rigidly.

## What it looks like (character 2)

- Rest: `Bone0202` bends about 4.7° forward. At rest, joints 2 and 3 sit just behind or at head height, inside the
  sphere around `T`. The step bends `Bone0202` back by about 5° to 25° (it varies with the pose), so the strands hang
  down the back past the shoulders.
- In every snapshot only `Bone0202` (b1) bent for character 2. For character 0, `Bone0002` and/or `Bone0003` bent,
  depending on the pose (for example while running).

## Evidence

- A Python model of exactly these rules, run on 5 RAM snapshots (save-state RAM, slot 9 scratch; files in
  `context/b870/`, git-ignored), reproduced the game's own computed chain points for every non-skipped player.
  - That is 9 player-frames of characters 0 and 2, idle and rally, with bends on b1, b2 or both.
  - Points matched within 6e-6, and the bent bones' local orientation within 3e-4.
- The small orientation residue is the original's approximate sine and cosine. That is well inside "looks right".
- The one skipped case (character 0 in reaction clip 51) showed stale or clip-driven points, as the skip rule says.

## For the port

- Rendering and presentation only: it must look right (PLAN.md) and must not touch the sim or the RNG.
- Run it on our posed skeleton each frame, after clips and before skinning.
- Stock characters only. With mods off, nothing else changes.

## Open questions

none

Settled while reviewing (kept here so the port session doesn't re-ask):

- Mode 5 is set by the end-of-match flow, right after the winner and loser results are decided: the post-match result
  phase. If our post-match presentation poses players, skip the constraint there for characters 0 and 2.
- The second motion number is the reaction the player was last asked to play. The point-reaction picker sets it to 43
  to 47, depending on the reaction kind; other reactions set it to 48 or more. It is reset to 0 when a new point
  starts. Our reaction clip choice already knows which reaction was asked for, so use that number.
- Characters 10 and 11 use the same rules with the constants in the table. Only the by-eye check after the port
  remains (see the README).
- Ribbons and other head parts (character 2's bow and the like) are not chain bones. They are rigid on the head and
  this step does not touch them.
