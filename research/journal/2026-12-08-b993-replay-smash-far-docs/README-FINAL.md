# B993 — replay smash burst "far" doc comments

Follow-up to B990 (`research/journal/2026-12-08-b990-replay-smash-cameras/README-FINAL.md`). B990 measured which replay
shots give the smaller smash burst. The comments in `crates/hst-sim/src/effect.rs` still described the old rule.

## Bug

- The `Replayed::far` field doc said the replay camera is on a far shot (not a close-up), and the smash burst's clods
  are smaller.
- The scale comment in `throw_smash` said "a replay's far shots smaller still".
- Both were wrong: the smaller clods apply under every replay shot except the wide tracking shots 6..=10. Close-ups
  count as "not wide", and no replay shot at all also gets the smaller burst.
- Reproduced before the change: `grep -n "far shot" crates/hst-sim/src/effect.rs` printed both lines on main.

## Fix

- `Replayed::far` doc now reads: the replay camera is on any shot but the wide tracking shots 6..=10 (close-ups
  included, and no shot at all): the smash burst's clods are smaller.
- The `throw_smash` scale comment now reads: ...and every replay shot but the wide tracking ones smaller still.
- The field name `far` and the test name `a_far_replay_shot_throws_smaller_smash_clods` are unchanged. Renaming would
  touch hst-base callers outside this task's files.
- After the change the same grep prints nothing.

## Behaviour

No code changed, so no behaviour changed. The behaviour itself was verified in B990.

## Not verified / not 1:1

none (comment-only change; the behaviour was verified in B990)
