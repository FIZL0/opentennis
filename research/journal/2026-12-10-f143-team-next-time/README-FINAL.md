# F143 Challenge online team-up: Next time on the loss screen

## What was built

- F142 asked "Next time" after a counted loss of a Challenge match, but left out team-ups (`!c.team` in `challenge_record`, crates/hst/src/play/main_menu/challenge_screen.rs).
- Now the question also applies to a team-up's host: `!(c.team && c.guest)`. A guest's loss never counts on its own save, so a guest is never asked.
- The host's ✕ on row 0 of the result page (Play again) is skipped while the question is up (`team_challenge_step` in crates/hst/src/play/main_menu/online/team.rs). The shared `challenge_next_time_step` answers it instead.
- The end-of-match menu's held pick (Try Again / Back to Lobby) then runs through `team_after_menu` as before.
  - Try Again lines the same match up for the whole team at the chosen help level. The team's setup is built from the host's save, which the guests receive over the wire.
- Backing out of the question does the held pick and leaves the choice as it was.
- Tests: new crates/hst/src/play/main_menu/challenge_screen/team_next_time_tests.rs.
  - Host asked; Make it easier and Keep it as set change the team's next setup.
  - Held Try Again and Back to Lobby.
  - Guest not asked.
- `tools/check.sh -p hst challenge` (105) and `tools/check.sh -p hst team` (48) pass.

## Not verified / not 1:1

- The question is our own front-end addition (the front-end needn't match the original), so there is nothing to verify against the original.
- Not tried live in a real two-machine online match. The unit tests drive the host and guest menus only.
