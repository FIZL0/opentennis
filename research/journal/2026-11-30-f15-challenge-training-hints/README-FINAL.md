# F15: loading hints for Challenge and Training

Loading-screen hints for the Challenge and Training modes, from section 11 of
research/journal/2026-11-29-r15-challenge-mode/SPEC.md. Done in crates/hst/src/loading.rs.

- `HintMode` enum: FunTime, Challenge { doubles, third_loss, rank }, Training. Each mode has its own two
  lists and seen bit (Fun Time uses bit 4; Challenge and Training share bit 2).
- `pick` takes the mode. Challenge overrides apply in spec order: doubles (court sizes 28 before teamwork 29
  while unseen), third-loss flag (hint 33 "don't give up"), rank above 5 with hint 32 unseen (announcers 32).
  The welcome hint 0 is applied over everything.
- `cover` still picks for Fun Time. `cover_in(…, mode)` picks for a given mode right away and returns
  (hint shown, cover).
- `DONT_GIVE_UP` (33) is public: the caller clears its third-loss flag when that is the hint shown.
- Tests (`tools/check.sh -p hst loading`, pass): hint_order (Fun Time unchanged), challenge_and_training_lists,
  challenge_doubles, challenge_third_loss, challenge_announcers.
- Not wired yet: no Challenge or Training mode exists in the game. The Challenge screens task (F13) must call
  `cover_in` with the mode and clear the third-loss flag when hint 33 is shown.
- No release note: nothing a player sees yet.

## Not verified / not 1:1

- The picker and overrides were not checked against the running original over PINE (no Challenge or Training
  mode in the port to drive). Written from the spec, which was read from code.
- "Unseen" in the overrides is taken as unseen in the mode's own bit (2), as the spec's picking rule says.
- The random source is the front end's own, not the original's generator, as Fun Time already does. Only the
  bits and modulo rule are kept.
