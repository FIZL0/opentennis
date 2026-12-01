# F22 Clubhouse main menu

Task F22: build the approved option from concept K3 (Clubhouse round 2) as the main menu.

## What landed

- Main screen is now the Clubhouse (`crates/hst/src/play/main_menu/clubhouse.rs`):
  - Sky follows the local hour (chrono natively, JS Date on the web). `HST_CLUB_HOUR` overrides it for shots.
  - The disc's court photo is softened and pans behind the screen.
  - Main rows are colour tiles in two columns, with a mascot peeking over each.
  - The chosen tile is gold-rimmed with a rocking mascot. A greeting bubble and a hopping ball arc between tiles when the choice moves.
  - A press squashes the tile for 0.14 s before the row opens (live runs only).
  - Left/right jump columns. Quit is a pill on the foot. A tip ticker runs.
  - The "Main Menu" tab is Back for the pointer, as on the other title tabs.
  - `HST_MAIN_STYLE=list` brings the old list back.
- Player card:
  - Saved names in turn, and the first favourite character (else last played), live in 3D.
  - Real Challenge class, cleared count and tier; Gauntlet best and run numbers.
  - The original's Data > Stats rows are shown, marked "not tracked yet".
- Layout follows the view (any aspect ratio, Menu Size up to 1.5, phones held upright):
  - Two columns where they fit. The card sits beside the tiles on wide views, or under them on tall ones, and is hidden when neither has room.
  - A short view drops the mascots' headroom first, then the ticker, then the taglines. Words keep their size.
  - The tall view centres the tiles and card vertically.
- Challenge and Gauntlet pick on the normal roster (`main_menu/contest.rs`):
  - Challenge singles and doubles: 1P picks, then the computer partner in doubles. Opponents are locked and ready, with headers "Opponent / Set by the match".
  - Gauntlet allows Random, and its opponent is a locked Random card ("Drawn at each rung").
  - Characters the match doesn't allow are greyed and refused (Challenge: not owned yet, or past the grade limit; mods in both). L1/R1 cycle owned costumes only.
  - The strip under the cards shows the match's conditions. Long values wrap onto two lines instead of being cut.
  - The legend no longer offers Singles/Doubles there.
  - Gauntlet's setup page loses its Character row; its last row is "Choose your player".
- Shots: `HST_MENU=challenge-roster`, `challenge-roster-doubles` and `gauntlet-roster`.

## Checked

- `tools/check.sh -p hst` passes (423 tests). This includes the new layout test over five aspects × Menu Sizes, the old pointer, legend, splash and Menu Size tests, and the Challenge/Gauntlet flow tests updated to the roster flow.
- Shots at 16:9, 4:3 and a tall 400×860 window, and of the three roster screens at 16:9 and 4:3, were looked over by eye. They are in `context/F22/run2/` (git-ignored).

## Not verified / not 1:1

- Menus are ours by design (PLAN.md). There is no comparison against the original's main menu, and the Clubhouse look is the approved concept, not the original's.
- The original's Data > Stats rows (matches played, fastest serve, and so on) aren't counted by us yet. The card labels them "not tracked yet".
- The press squash only plays in the live game; tests open rows at once. The ball's arc and the squash were checked in code and tests, not by watching a recording.
- On very short wide views (21:9 at Menu Size 1.5) the player card is hidden for lack of room.
- The partner's card in a doubles Challenge shows its character's name and "COM - Lv N" (full card), not a "Partner" header.
- Phone/touch and the web build weren't run. Local time on the web uses the browser's clock, untested here.
