# B834 — Gauntlet: the result menu offers Next Match and Return to the Menu

## What changed

- At Game, Set and Match in a Gauntlet run, the result menu now shows only two choices: Next Match and Return to the Menu. Rematch and New Match are gone from that menu.
  - Next Match carries on with the run, as coming back did before: the Ladder, or the Run over page after a loss.
  - Return to the Menu goes to the main menu with the run left as it is. Its note reads "Back to the main menu, the run kept".
- Other modes keep their own menu (Rematch / New Match / Return to the Menu). Online matches keep Rematch / Back to Lobby.
- Code:
  - `crates/hst-play/src/play/match_stats/next.rs`: new choice `Next::NextMatch` (label "Next Match", note "On with the run"). `set_run(bool)` tells the result screen the match belongs to a Gauntlet run. `pills_for(online, run)` picks the pills. `HST_RESULT_RUN=1` forces the run's menu, so a `--shot` can show it.
  - `crates/hst/src/play/main_menu/gauntlet/step.rs`: `gauntlet_flags` sets the run flag at every launch (on for an offline run's match, off for a team-up run and other matches). `gauntlet_frame` clears it when the match comes back and hands the pick and the result to the new `gauntlet_back`. That records the result in the run and saves it as before. Return to the Menu then goes home with the Gauntlet tile chosen. Anything else goes to the Ladder or the Run over page.
  - Tests: `gauntlet/tests_next.rs` `gauntlet_result_menu_goes_on_or_home` (both choices after a win and after a loss; after Return to the Menu, opening Gauntlet again shows the Ladder with the win kept). `next.rs` `gauntlet_pills`.
- Checks: `tools/check.sh -p hst gauntlet` (131 tests) and `tools/check.sh -p hst-play next` (2 tests) pass.

## Not verified / not 1:1

- The result menu is our own front-end. The original game has no Gauntlet mode, so there was nothing in the original to compare against.
- The screenshots force the run's menu with `HST_RESULT_RUN=1` on a plain all-computer match. No shot was taken of a match started from the Gauntlet itself. The menu-to-match handoff is covered by the unit test only: playing a real run from a `--shot` would write a Gauntlet save into the user's data folder beside the disc.
- A team-up (online) Gauntlet run keeps the online pills (Rematch / Back to Lobby). The task did not say what Return to the Menu should do to an online lobby. As before, the run carries on from its pages whatever is picked.
- A saved match resumed from Continue launches without the Gauntlet's flags, so it gets the usual menu. The run flag is on only between a run's launch and its return, and is cleared then.
- Shots are in `context/b834/run1/` (git-ignored): `end-169.png` (1280×720) and `end-43.png` (960×720) show Next Match chosen with "On with the run". `end-menu.png` shows Return to the Menu chosen with its note.
