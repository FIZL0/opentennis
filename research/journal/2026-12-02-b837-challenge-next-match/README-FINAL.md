# B837 — Challenge: Next Match and Try Again replace Rematch and Play again

## What changed

- At Game, Set and Match in an offline Challenge match, the end menu now shows Next Match and Return to the Menu after a win. After a loss it shows Try Again and Return to the Menu.
  - Next Match plays the next match on the list with the same picks. Its note reads "The next match on the list, same picks".
  - Try Again plays the same match with the same picks. Its note reads "Same match, same picks".
  - Return to the Menu goes home on the Challenge tile, with the result counted and saved.
- The Challenge result page (You won! / You lost) shows Next Match and Match list after a win, and Try Again and Match list after a loss.
- Other modes keep their own menus. Online matches keep their own pills, and the online team guest's Lobby button is unchanged.
- Code:
  - `crates/hst-play/src/play/match_stats/next.rs`: new choice `Next::TryAgain` (label "Try Again"). `set_challenge(bool)` marks the match as an offline Challenge match. `challenge_pills(won)` picks the pills, with `won` read from the match's result. `HST_RESULT_CHALLENGE=won|lost` forces the menu for a `--shot`.
  - `crates/hst-play/src/play/save_game.rs`: `peek_result()` reads the match's result without taking it.
  - `crates/hst/src/play/main_menu/challenge_screen.rs`: `challenge_flags` sets the Challenge flag at every launch (on for an offline Challenge match, off for a team-up and other matches). `challenge_frame` clears it, records the result as before, then hands the end menu's pick to `challenge_after_menu`. The result page's buttons come from `result_rows(won)`. ✕ on the first button calls `challenge_go_on`. A team-up host's first button after a win moves the team to the next match before the team's own start.
  - `crates/hst/src/play/main_menu/challenge_screen/next.rs` (new): `challenge_next_id` finds the match Next Match plays. It is the first open, not-yet-cleared match of the class the list shows (after a class up, the new class). Failing that, it is the next open uncleared match after it in the table, then the next open one, then the same match. `challenge_go_on` launches that match or the same one with the same picks, and shows the list if it cannot start. `challenge_after_menu` launches Next Match or Try Again straight from the end menu, and goes home for Return to the Menu.
  - Tests: `challenge_buttons_after_a_win_and_a_loss`, `challenge_end_menu_next_try_again_home` and `challenge_result_page_next_match_and_try_again` (in `challenge_screen/next.rs`). `challenge_pills_after_a_win_and_a_loss` (in `next.rs`).
- Checks: `tools/check.sh -p hst challenge` (386 tests) and `tools/check.sh -p hst-play match_stats` (646 tests) pass.

## Not verified / not 1:1

- The menus are our own front-end. Per the rule, they need not match the original, and there was no PCSX2 comparison.
- No shot shows a match actually launched from Challenge and played to its end. The end menu's handoff to the next match is covered by unit tests only. Playing a real run from a `--shot` would write a Challenge save beside the disc.
- "The one the list would put the cursor on next" is read as the list's opening rule: the first open match not yet cleared in the class. When everything there is cleared, choosing the next uncleared open match after it in table order is ours.
- From the end menu, Next Match and Try Again skip the result page, so its class-up and unlock message is not shown then. Return to the Menu also skips it.
- Shots are in `context/b837/run1/` (git-ignored):
  - `end-won.png`: Next Match chosen, note "The next match on the list, same picks".
  - `end-lost.png`: Try Again chosen, note "Same match, same picks".
  - `challenge-win.png`: You won! with Next Match / Match list.
  - `challenge-loss.png`: You lost with Try Again / Match list.
  - The end-menu shots force the menu with `HST_RESULT_CHALLENGE` on a plain all-computer match (`HST_STATS=4 HST_STATS_PAGE=1`). The result-page shots are `HST_MENU=challenge-win` and `HST_MENU=challenge-loss`.
