# B858 Gauntlet Setup: d-pad focus follows the layout; no handicaps.

## What changed

The Gauntlet Setup page's strip had Sets, Games, Your/Your team handicap, COM handicap, Offbeat Rules and (with mod characters installed) Mod opponents. With a controller the strip's second line (COM handicap, Offbeat Rules, Mod opponents) couldn't be reached: ↑↓ treated the whole strip as one line.

Both handicap cells are gone from the strip, from the Ladder page's rules line and from the summary rows. The run rules no longer keep a handicap. A saved run that has one still loads (the field is ignored), and its matches play with no handicap for anyone. A handicap picked on the character select is set back to none when the rung's match launches.

The page's layout (list rows, strip cells on one or two lines, Play beside the strip's last line or under it) is now computed in one place, `setup_geo` in `gauntlet/draw.rs`, and used both for drawing and for the d-pad. ←→ move along a line as drawn (Play is at the end of the strip's last line when it stands beside it) and stop at the ends. ↑↓ move between lines (the list rows, each strip line, Play), onto the nearest cell across. ↓ from Start rank enters on the strip's first cell. ↓ from a cell on Play's line goes to Play. ↑ from Format wraps to Play, and ↓ from the last line wraps to Format. ←→ on Format and Start rank still change them.

Test `gauntlet/tests_focus.rs` walks the page with d-pad presses from Sets at a wide (16:9, one strip line) and a narrow (9:16, two strip lines) view, with Mod opponents present. Every cell and Play is reached, each can be left, and Sets is reached again from each. ←→ keep to a line. Existing gauntlet tests are updated: the rules test runs on a wide view, and → from Mod opponents now reaches Play. New test: a run saved with handicaps plays with none.

## Not verified / not 1:1

- The Gauntlet Setup page is our own front-end screen (no original counterpart), so there is nothing to check against the original.
- Not looked at on screen. The drawing code only moved into the shared layout function and is unchanged in result. The tests check Play's tap area at every aspect and the focus walk.
