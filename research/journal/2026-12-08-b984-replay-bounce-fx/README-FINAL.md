# B984 — replay-only bounce effects

Part of the "deferred to B72" items in `research/journal/2026-10-26-b680-bounce-court-fx/SPEC.md`: the bounce debris
that the original throws during an instant replay.

## What changed

- **First bounce in a replay throws the court's own debris.**
  - **Grass:** 30 blades. Each blade has a size, a cell from the blade texture, spins from the dive-blade rand copy
    (Feet's crand, which the bounce now shares and writes back), a push from the ball's velocity, wind drift, sinking
    and shrinking. Colour: blades past the halfway index take the second blade colour.
  - **Clay:** clods from the court's first clod row, through the same clod maker the smash uses (refactored into one
    shared function).
  - **Wet court:** grass blades come only with a smash.
- **Smash burst is 0.5 smaller** when a replay plays from a camera that isn't a close-up.
- **Marks are put back at replay start with no new code.** The replay's serve snapshot already clones the whole bounce
  resource, marks included (`snapshot.rs` lists `effects::BallBounce` among the saved resources). Only the mesh
  handles skip the copy, and the mesh is rebuilt from the saved state.
- **Live play is unchanged.** The new draws happen only while replaying, on the sound generator and the dive crand,
  never on the sim's rand().
- **Files:**
  - `hst-sim` `effect.rs`: `BounceBits.bits`, `Replayed`, `throw_clods`, `throw_blades`, `age_bits`.
  - `hst-sim` `foot.rs`: `euler` made `pub(crate)`.
  - `hst-base` `effects.rs`: blade mesh and draw.
  - `hst-play` `bounce_debris.rs`: replay flag, camera, wind, crand.
  - `hst-play` `foot_fx.rs`: crand accessor.
- **New tests:** `a_replay_bounce_throws_the_courts_clods_or_blades`, `a_far_replay_shot_throws_smaller_smash_clods`,
  `replay_blades_settle_on_the_court`. The bit-exact smash recording test still passes.

## Findings in the original

Captured in PCSX2 on slot 5, doubles on grass, with a replay forced when the first point ended. Script:
`research/b984_rand_replay.py`. Data: `context/b984/run1`, `context/b984/run2`.

- `rand()` takes 24 draws a frame (lens flare).
- At the replay's first bounce, `rand()` takes 114 draws (24 + 90, i.e. 30 blades × 3) and the sound generator takes
  150. This matches the spec.
- At replay start the sound generator jumps. A fast-forward phase follows (about 40 frames) with about 500 `rand()`
  draws a frame and several 150-draw sound bursts.
- `rand()` is never rewound by a replay: it steps on every frame. So the next point after a replay starts from a
  different `rand()` (and sound) state than a match without the replay.
- The port restores the whole RNG at replay start, so its later points match a no-replay match. That is a gameplay
  exactness gap, filed as B989. B984 must not touch the sim RNG, so it is left alone here.

## Reproduced

Yes. Before the change, a replay bounce threw nothing: on the parent of 2897ec09, `effect.rs` only had the comment "the clod and blade bursts only throw in an instant replay (B72)" where the bursts go, so the new unit tests can't even build there. After the change, `tools/check.sh -p hst-sim replay` passes (7 tests, the three new ones included). The original's capture
shows the 90 blade draws and the 150 sound draws.

## Not verified / not 1:1

- **Blade size formula:** `lo + (hi−lo)·draw`, read from the spec's "lerp". Not recorded from the original (B991).
- **Blade spins, motion and aging, and the clod pool:** ported from the spec. Checked only by draw counts, not
  bit-exact (B991).
- **Which replay cameras count as far** for the 0.5 smaller smash. The spec says camera modes 6..10 (five close-ups).
  The port uses "not one of `ReplayCamera`'s four close-up shots" (B990).
- **By eye:** the port's replay blades were seen in a `--shot` run (`context/b984/port-replay-blades.png`). There is no
  side-by-side with the original at the same moment.
- **`rand()` carrying on after a replay**, as above (B989).
- **Random bit within a replay:** the replay's draws on the sound generator can shift later replayed shots' random bit
  within that replay, as in the original. That bit only picks a stroke's sound key, so the replayed point plays the
  same. The generator is reseeded at the next point.

- **Brief vs spec wording:** the brief says the smaller smash burst is "in the replay close-up cameras". The spec
  (§3, cut = 0.5) says it applies when the camera is *not* one of the close-ups. The port follows the spec.

## Follow-ups

- B989: let `rand()` and the sound generator run on through a replay as the original does, with no restore at replay start (gameplay exactness).
- B990: pin down the far-camera set for the 0.5 smaller smash.
- B991: record and check the blade size, spins, motion, aging and clod pool against the original.
