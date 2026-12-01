# F25 Main menu round 3 (concept K4, approved version 5)

## What
Built everything on the concept branch `concept/menu-r3` (round 3, the 3b fixes, and the 3c big 3D Challenge and
Gauntlet cards) onto the task branch.

- **Clubhouse main menu:** plain tiles. The mascots, the hopping ball, and the greetings and tip ticker are gone. The
  chosen tile grows inside a gold rim that follows its own rounded shape. Online sits at the top of the right column.
  The player card rests on player 1, and L1/R1 flip through the saved players. The legend shows "Player" only when
  there is more than one saved name.
- **Main Menu pill:** draws its back arrow inside the pill.
- **Online screen:** one centred column of Play's coloured bars.
  - Singles and Doubles quickplay a lobby of that kind.
  - Tournament hosts a lobby and sends the switch to Tournament right away.
  - Find a lobby. Join by Code lives on its list.
  - Name and Relay sit under those.
  - The Online card was removed.
- **No square (□) Singles/Doubles swap** on the local roster or the confirm screen. The online host's □ mode cycle stays.
- **Hints on the player card:** Costume, Hand and Leave moved from the select footer onto the player card's pills. This
  is the new `legend::card_pills`, so the legend test still checks every handled press.
- **Challenge and Gauntlet:**
  - The orbit stage is new in `arena.rs`: drawn shapes only, nothing from the disc.
  - Classes (Challenge) and the ladder (Gauntlet) are medals up the right edge, under a trophy.
  - Match cards show the characters big in 3D with their five grades.
- **Extras:** one big "Support my work" button.

## Beyond the concept (needed to land it)
- Fixed 13 tests that the rough build broke.
- On a narrow view the Online bars narrow, so the hand cursor stays on screen (Menu Size 1.4 at 4:3).
- Back from a lobby returns to the Online row it came from, under the new row order.
- Removed dead code: the Online card art and the ticker layout.

## Checked
- `tools/check.sh -p hst`: all 430 tests pass.
- Screenshots with `HST_MENU=main`, `online`, `challenge-list`, `gauntlet-ladder` and `extras` look as on the concept
  page. They are kept in `context/f25/` and are not in git.

## Not verified / not 1:1
- The front-end menus are ours to design (PLAN.md), so no comparison with the original was needed.
- Online Tournament, Singles and Doubles were tested by unit tests only, not with a real second machine over the
  network.
- `card_pills` mirrors the roster pills' conditions by reading the code. It was not checked against every pill on
  screen.
