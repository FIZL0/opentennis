# B865 Challenge: Next Match and Try Again open the character pick for the match.

## What changed

After a Challenge match, Next Match (after a win) and Try Again (after a loss) used to launch the match at once with the same picks, from both the result page and the end-of-match menu. User 2026-12-02: both should open the character pick (the roster that the match list's Choose opens) for that match instead.

`challenge_go_on` in `crates/hst/src/play/main_menu/challenge_screen/next.rs` now picks the match (the list's next match for a win, the same match for a loss), puts the Challenge match list behind it, and opens the roster on the last picks (`contest_challenge`), as Choose does. Ready on the roster launches the match. Back on the roster returns to the match list. A match that can't be played leaves the list showing, with the refusal sound.

Online team-ups go through `team_after_menu` / `team_challenge_step` and never reach this path, so they are unchanged.

Tests: `challenge_end_menu_next_try_again_home` and `challenge_result_page_next_match_and_try_again` (in `next.rs`) now check that the roster opens with `challenge.at` on the right match, that nothing launches yet, that Ready launches it, and that Back from the roster shows the list. `challenge_screen_results` (in `challenge_screen.rs`) and `challenge_co_op_seats_player_2` (in `clubhouse/tests_co_op.rs`) assumed Try Again launched at once; they are updated, and the co-op one now checks that player 2 keeps the partner seat on the roster. `tools/check.sh -p hst main_menu`: 568 passed.

## Not verified / not 1:1

- The Challenge front-end is our own design (PLAN.md), so there is no original flow to match.
- Not checked live in the game window; the menu flow is covered by the unit tests above.
