# B1021 — main menu home: arrows reach the pills on wide windows

On the main menu home, the arrows couldn't reach Set your name, Settings, Donate and Quit on wide windows (21:9, 19.5:9)
at Menu Size 1.25, nor at 16:9 and 1.25 with a Continue tile. → from the Online toggle went to a tile, not along to
the pills.

Reproduced: the test `arrows_reach_every_row_on_home` in `crates/hst/src/play/main_menu/clubhouse/tests_reach.rs` was
widened to Menu Size 1.25 and 1.75 and aspect 19.5:9. On main's code it failed with: "1.7777778 at 1.25, saved true,
Solo: Profile never reached ([Local, Switch, Challenge, Tournament, Daily, Gauntlet, FindLobby, Continue, Mods])".

Fix, cherry-picked from the parked `wip/B1021`: a new `header_step` in `crates/hst/src/play/main_menu/clubhouse/reach.rs`,
called from `club_step` in `crates/hst/src/play/main_menu/clubhouse.rs`, replacing the inline B1018 logic.
Rules:
- ←/→ from the toggle or a pill stay on the toggle + pills line.
- When the pills sit on their own line under the toggle, they are a stop between the toggle and the top tiles: ↓ toggle
  goes to the nearest pill, ↓ pill to the nearest top tile, ↑ top tile to the nearest pill, ↑ pill to the toggle.
- When the pills sit beside the toggle, ↑ from the top tiles goes to the toggle, and ↓ from the toggle goes to the top
  tile under its middle.

Checked: `tools/check.sh -p hst clubhouse` passed 57 tests.

## Not verified / not 1:1

The front-end is ours to design (PLAN.md), so there is no comparison to the original. Not checked live in the game
window; only by the layout test across aspects and menu sizes.
