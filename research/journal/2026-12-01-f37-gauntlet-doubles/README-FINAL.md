# F37 Gauntlet doubles

Gauntlet can now run as doubles, not only singles.

## What was built

- The Gauntlet Setup page has a new first row, Format: Singles / Doubles (‹ › or □ toggles). A team-up (online)
  run's Setup has no Format row.
- In doubles, "Choose your player" opens the usual 4-card select, like a doubles Challenge. 1P picks; the 2P card is
  your partner. The partner is a computer picked by 1P's device, or a second local human who presses ✕ on their own
  pad to take that seat (their ○ hands it back before picking). Cards 3P and 4P are locked "Opponent - Drawn at each
  rung".
- Each rung draws a pair of computer opponents from that rung's picks in the disc's doubles rank table. Never your or
  your partner's character, where the rung allows it.
- Singles and doubles each keep their own run in progress, best run and Run over page. The save file gets
  `doubles_run` / `doubles_best` fields; old saves load unchanged. Tab or □ on the Ladder switches format.
- Ladder header reads "MATCH n - YOU & <PARTNER> AGAINST", with both opponent cards. Last beat / Lost to / Given up
  name both opponents.
- Code: `crates/hst/src/play/main_menu/gauntlet.rs`, `gauntlet/step.rs`, `gauntlet/draw.rs`, new `gauntlet/partner.rs`.
  Small hooks in `contest.rs` and `clubhouse.rs` (the Ladder's 3D cards show the opponent pair) and `setup.rs`
  (shot screens).

## Tests

`gauntlet/tests_doubles.rs`: a doubles run draws two opponents of the rung's rank, never your side; costumes don't
clash; full main-menu flow to a doubles launch, saved as the doubles run and read back with singles untouched; a win
ranks up, a loss records the doubles best; a second human partner on its own pad; format rows.

`tools/check.sh -p hst gauntlet`: 22 passed. `main_menu`: 417 passed. Clippy clean.

## Shots

In `context/F37/` (not committed): `HST_MENU=gauntlet-setup`, `gauntlet-setup-doubles`, `gauntlet-ladder-doubles`,
`gauntlet-roster-doubles`, `gauntlet-over-doubles`. The doubles ladder is also at 600x900 and the setup at 1600x600,
to show it lays out at any aspect. 3D card models need `--shot-at` ~8 s to load (singles too).

## Not verified / not 1:1

- The disc's doubles rungs are thin: Lv 1 lists only Kaito, Elite only one, King only one. When a rung can't give two
  characters other than yours and your partner's, it falls back to the rung's characters in another costume, as
  singles does. So you can meet "Kaito & Kaito" or your own character.
- A second human partner was tested in unit tests with a fake pad only, not on real pads.
- The front-end is ours by rule (PLAN.md), not 1:1 with the original.
