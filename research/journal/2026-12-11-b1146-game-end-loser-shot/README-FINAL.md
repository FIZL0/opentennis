# B1146 — game-ending cut-away filmed a mod character from behind

## Report

iOS 2.5.0 bug report 20261211-222909. The user wrote: "right after that the game receiver camera is not right".
Singles, stage 9 / court 9. P1 is human, playing the mod Sophie (`oob_pc02_sophie`, donor character 6). CPU is
Bjorn (mod, donor 1). Bjorn, the receiver, won the first game 4-0. The post-point cut-away was logged as a cut-away
on player 0 (the other player 1). The user had asked for many instant replays (27), so the replay count was a
multiple of 3, which makes the game-ending shot show the loser. That is the original's rule and it is kept.

Recording and bundle: `context/notes/uploads/20261211-172920-bug-report-20261211-222909.zip`.

## Reproduction

Reproduced. Replayed the report's newest recording with `--match 1` and `HST_REC_SHOTS`. During "Game Receiver"
the cut-away (shot 0x65) filmed Sophie from behind, her back to the camera. Frames e01_f004110 to e01_f004290 are in
`context/b1146/before/`.

## Cause

Two parts.

1. The pick. On a lost game the game swaps the loser's shot (0x65) in for character 6, because that character's
   lost-game reaction falls and sits on the court. Shot 0x65 looks down from in front at a seated player. This was
   checked with stock Carol in an all-CPU `HST_REPLAY_EVERY=1` match (`context/b1146/cpu-stock/`, frames around
   e01_f031110). A mod plays its own reactions, and Sophie's stand. The donor's character-specific exceptions in the
   pick do not fit a mod, so the pick chose the donor's shot for a character that does not fall.
2. The facing. `CharacterData::reaction_turn` assumed a mod's own reaction holds its root, and turned it by the
   donor's whole root turn. Sophie's own lost-game reaction turns about 175 degrees at the hips by itself, so she
   ended facing away from the camera (head 171 degrees, against the donor's 66).

## Fix

- `crates/hst-play/src/play/cutaway.rs`, `pick`: a mod (own reactions) is picked for as a plain character
  (`PLAIN` = 1, which none of the pick's exceptions name). This extends B665's close-up skip. Repicks (B1066) go
  through the same function.
- `crates/hst-base/src/character.rs`, `reaction_turn`: the turn is now the difference between where the donor's last
  frame faces and where the mod clip's last frame faces. The facing is measured on the head's ground axis, or on the
  hips' when a head is bowed back past the hips. This uses a new `end_facing`. A clip that holds its root still gets
  the donor's turn, as before.

## Verified

- New test `mod_reactions_end_facing_like_the_donor`. It fails on main with the ends-facing values for
  `oob_pc02_sophie` against the donor's, and passes with the fix.
- New test `mods_skip_the_donors_own_shots`. It fails with the old pick.
- `hst-play` cut-away tests: 21 pass. Emote tests: 20 pass.
- `hst-base` character tests: 17 pass, including the B697 seat test and the B502 donor-turn test.
- Replay of the user's recording after the fix: the game-ending cut-away is now shot 0x61, showing Sophie from the
  front, full body, face visible. Frames are in `context/b1146/after2/` (same frames as before). The side-by-side is
  `context/b1146/before-after.png`.

## Not verified / not 1:1

- No PCSX2 side-by-side of the original at that moment. The original has no mod characters, so there is no original
  frame of Sophie. The reference is the stock donor (Carol) in our own port, whose post-point cameras were verified
  against the original earlier (P16).
- The replay of the recording diverges from the live match after the 3rd point (build differences). It still reaches
  the same game-ending shot, now on Sophie.
- Sophie's lost-point reaction (shot 0x2d) is left out of the facing test. The donor bows its head past straight
  down, so its head axis points back, and the hips are used there instead.
- A mod's own reaction that turns by itself now starts its clip pre-turned by the leftover amount. The cut hides
  this, as it did with the earlier root turn.
