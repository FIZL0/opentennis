# B1065: emote end spins the player round

User report bug-report-20261209-191042 (build fbf4f94): "starting an emote while holding the stick back snaps the
player instantly into the emote pose (and back out), no blend".

## Reproduction

- Reproduced: yes.
- The report's match recording (newest .hstrec, 51223 frames, one match; P1 a mod character) replayed with
  `HST_REPLAY=<file> hst <iso> --match 1` and `HST_POSE_LOG=1`. The human's emotes (won-point clip, flick left) were
  found. At the end of the emote that ran into the back-run (stick held back), the drawn body mirrored in x and z
  (head, racket and pelvis signs flipped) in one frame: a 180° turn, one tick before the emote motion handed over.
- A scripted match (`HST_KEYS` holding S then pressing Digit3, and neutral Digit3s; keyboard 2P is the mod character,
  `--pads -,k`) showed the same. Per-frame drawn head, racket and pelvis jumped 1.137 m at the last tick of every
  emote (frames 5977, 10798 and 13716 of that log), back-held or neutral.
- Holding back makes it stand out: the back-run turns the player to face away from the net, the emote plays facing
  away, and the snap then swings it round. The next run eases out of the spun pose.
- Before the fix, the new test `a_mods_emote_keeps_its_facing_to_the_end` failed on main: "back false: the emote clip
  drawn without its own facing at tick 78".

## Cause

- `emote::own_facing` (draw side) gives an emoting rig `OwnFacing` only while the match's emote counter is above zero.
- For a mod's own clip the counter runs out one tick before the next motion takes over. For that tick the clip was
  drawn without own facing, so `CharacterData::reaction_turn` (meant for the post-point shots) turned the root 180°
  at once.

## Fix

- `own_facing` remembers the motion set the emote started and keeps `OwnFacing` until that set is replaced.
  Draw-only: sim, RNG and match timing are untouched.
- Test `a_mods_emote_keeps_its_facing_to_the_end` (crates/hst-play/src/play/emote.rs). With the stick held back and
  neutral, it checks that the emote clip has own facing on every tick it is drawn, and loses it on the next motion.

## Verified

- Test `a_mods_emote_keeps_its_facing_to_the_end` passes after the fix.
- The scripted run's pose log shows no jump at any emote end. The biggest remaining jumps are point set-up placements
  and a game cut outside emotes.
- hst-play emote tests: 20 passed.

## Not verified / not 1:1

- No side-by-side `--shot` screenshots of the emote frames. The snap lasted one 60 Hz tick, and `HST_KEYS` timing is
  in real-time seconds, so shots could not be pinned to that tick. The per-frame pose log (before and after) stands in
  for them.
- Emote start: no snap at the emote's start was found in the replay or the scripted runs (the start already eases
  in). The report's "into" is taken to be the same end-of-emote spin, plus the next motion easing out of it.
- Stock (disc) characters are not affected (no own clip, no reaction turn). Only mod characters' own clips were
  checked.
- Emotes are ours (not in the original), so there is nothing to compare against the original game.
