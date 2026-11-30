# F19 Challenge fixed camera ("Camera - same side")

## What landed

- New match flag `--fixed-camera`. Challenge's launch (`challenge_rules` in crates/hst/src/play/main_menu/challenge_match.rs) adds it when the match's Setup has fixed_camera (rows 15, 19, 26, 31, 32, 37 until the match is lost once) and drops a stale one otherwise.
- New module crates/hst-play/src/play/challenge_setup.rs: `Flags` resource (a Challenge match's own rules), `Flags::from_args` reads it from the match's command line. main.rs inserts it for both the first app and every menu match (`match_mode`), always, so a following non-Challenge match has it off. The match's setup copies it into `Game` (serde default, off).
- With it, the solo match camera keeps the end it took at the first serve: the placement that turns the camera to the human's end is skipped once a game of the match is over (the first change of ends comes after game 1; a later set counts too, as the set's game count starts again). The change-ends glide then ends on that camera, behind the opponent's end.
- Why a resource and not a global static: hst-play's tests run matches in parallel in one process; a global would leak into other tests' matches.

## Checked against the original (PINE, own PCSX2 copy 4)

- Memory card with the ladder cleared; Challenge mode, class 3 (Semi-pro), match "Temple of Olympia Court" (match 15, vs Momoko). Its info card lists Conditions "Camera - same side"; the confirm screen says "Overhead Camera Always on Same Side".
- Played game 1 (Ashley, 1P near end). After the change of ends 1P plays from the far end at the top of the picture and the camera stays on the same side of the court (same scenery, the score panel of 1P moves to the top). Our flag does the same.
- Screenshots in context/f19/run1/ (q3, q5 before; q10, q13 after).

## Tests

- `challenge_fixed_camera_keeps_its_end` (change_ends.rs): a bot singles match with the camera on player 0, to its first change of ends: with the flag the camera stays unturned while player 0 is at the far end, and the glide ends at that end; without it, it turns.
- `challenge_setup_launch_every_row` and `challenge_setup_rules_and_open_costume` (challenge_match.rs): every table row's flags carry `--fixed-camera` exactly when the row's rule is set, read back by `Flags::from_args`; a player's stale flag is dropped.

- `challenge_setup_fixed_camera_through_sets`, `challenge_setup_flags_from_args` (challenge_setup.rs): the camera stays put at a later set's first serve (spec review caught the set's game count starting again); the flag parses.

## Not verified / not 1:1

1. The change-ends glide itself with the fixed camera was not captured frame by frame in the original; only the picture before and after the change was compared (presentation: by eye is enough).
2. Where the HUD's score panels sit when the human plays from the far end was seen in the original (1P's panel at the top) but not compared with ours.
3. Challenge screens (F13) don't launch matches yet, so no player sees this until they land; no release note.
