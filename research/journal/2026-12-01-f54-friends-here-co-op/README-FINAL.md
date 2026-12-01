# F54 Friends here co-op on Challenge, Gauntlet and Daily

Concept K10 option 1. Friends here on the Clubhouse's who's-playing switch makes Challenge, Gauntlet and Daily co-op: player 2 on this machine plays the partner seat (doubles) against the computer, as the online team-up does.

## What changed

- New `crates/hst/src/play/main_menu/clubhouse/co_op.rs` (Menu::co_op, co_op_mate, co_op_joins, co_op_seat_step, co_op_reseat, co_op_set_mate; `Club.mate` holds player 2's device), tests in `clubhouse/tests_co_op.rs` (challenge_co_op_seats_player_2, challenge_solo_stays_singles, gauntlet_co_op_opens_doubles, daily_co_op_team_run).
- Challenge: in co-op every match is doubles. A singles match's computer player is played twice, the second time in its next costume (reuses `online/open.rs` as_doubles, now re-exported from `online.rs`; `challenge_screen::co_op_match` shows the same on the select). On the character select, player 2's ✕ takes the partner's card, ○ before their pick leaves it to a computer partner. The launch puts player 2's device on seat 2; Play again keeps it. The strip's FORMAT row says Doubles.
- Gauntlet: opens on the doubles run in co-op; F37's second-human seat on the select does the join.
- Daily: co-op plays the day's team run (same saved run slot and board entry as Team up's Daily, F43) with `Daily::duo`. Player 2 joins on the page with ✕ on their pad (a hook in `menu_impl.rs`, step before the B516 other-pad drop, `Menu::daily_duo_press`). Their ←/→ pick their character before the run starts (default: the character after player 1's). ○ leaves. If nobody joined, a computer partner plays. Board team name is "<player 1 name> & Player 2".
- Taglines with Friends here: Challenge "Team up with player 2 against the computer's classes", Gauntlet "Team up with player 2 on the doubles ladder", Daily "Today's tiers as a team with player 2".
- Tests: `tools/check.sh -p hst` passes (534 tests).

## Not verified / not 1:1

- The front-end is ours to design (PLAN.md), so there is nothing to match against the original. The original has no Friends-here co-op in these modes.
- No screenshots yet of the new taglines or the Daily page's "<  X  >  &  Y" row and status lines. They reuse existing fitted labels, unchecked by eye.
- Not driven live with two real pads; covered by menu unit tests only.
- Player 2's board name is the fixed "Player 2", since the menu has no per-pad name on that page.
- Co-op Daily shares the one team run a day with online Team up's Daily.
- The keyboard's first ✕ on a co-op page joins it as player 2 when player 1 plays on a pad.
