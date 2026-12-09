# B898 — the faded human's eyes show through the back of their head

## Cause

- At full fade (close/alternate camera) the human draws at 0.5 alpha, blended.
- Blended draws are sorted back to front per draw. Seen from behind, the eye draws (on the far side of the head) draw
  before the head, so the head's half-transparent back blends over them and they show through.
- The task's guess "no depth write" is not quite it: faded draws keep their Z test/write. The sort order puts the eyes
  first, so the head's depth arrives too late.
- B860 (re-fading late materials) could not fix this.
- Stock characters' eyes are separate small parts (20–32 vertices), skinned only to the eye node that the face's
  texture scroll (.UVA) moves: "eye", "s_me", "oki_eye", "mai_me", "eyes", "eye1", "c_me".
- Probed all 12 disc characters, costume 0: each has exactly one such part, except character 7, which has no
  texture-scrolled eye part (so no eye draw to hide).

## Fix

- New system `hide_eyes` in `crates/hst-play/src/play/alt_camera.rs`. While the human's fade alpha is below 1, every
  draw under their figure that shows an eye part is set `Visibility::Hidden`.
- Each hidden eye keeps what it had and gets it back when the fade ends, or when it stops being an eye draw.
- Body, face, hair and racket still draw faded as before.
- Eye parts (`eye_parts`): parts whose skinning nodes include a node bound by any of the character's face
  texture-scroll tracks, or the mod eye node (`character::EYES`, a mod's `eyes` materials).
- CPU-morphed copies are matched through `cpu_morph::shared`.
- Only the one human the close camera follows is ever faded, so split view and doubles teams (which never fade) are
  untouched.
- The left-hander mirror (B693) is untouched: the fade's material key code is unchanged and hiding does not touch
  materials.

## Check

- `tools/check.sh -p hst-play alt_camera`: 10 passed.
- `the_fade_hides_the_eyes_and_gives_them_back`: eyes hidden while faded, body and head drawn, at the end each eye back
  as it was, and one already hidden stays hidden.
- `the_eyes_are_the_parts_the_face_scrolls`: the rule, plus disc character 1 from the ISO fixture: exactly one eye part,
  skinned to "eye".
- Before/after `--shot` (`tools/shot.sh`, `HST_DATA` with `camera.txt` = close, `--play --chars 6,1 --pads -,k,-,-`,
  `HST_WEATHER=0`). A temporary local switch forced the fade to 0.5 (removed, not committed). The "before" run also
  switched the new system off.
- Images in `context/b898/run1/` (`compare12.png`: left before, right after). Before: the two eyes show as dark dots
  through the back of the see-through head. After: none.

## Not verified / not 1:1

- The shots force the fade on with a temporary switch instead of catching a natural full fade mid-rally. B860 could not
  get a rally going in a `--shot` run.
- The match was doubles on a test setup whose court did not load (grey ground). The draw path is the same.
- Other body parts can still overlap one another through the half-transparent figure (an arm behind the torso). The
  task asked only about the eyes. A depth-only prepass of the faded figure would fix those too.
- Not compared against the original in PCSX2. This is presentation only (PLAN: it has to feel right), and the user asked
  for no eyes at all while faded.
- Mod characters' eye hiding is covered by the rule (mod eye node) but not shot-tested.
- The eyes hide as soon as the fade starts (alpha below 1) and come back at exactly 1, with no fade of their own. The fade takes 5 ticks, and a partly faded head already lets them show through, so there is no in-between step to hold them for.
- Only the eye parts are hidden, not other parts inside the head (a mouth, if a character has one as its own part; not checked). The user's screenshot and the before shot showed only the eyes.
