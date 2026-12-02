# B849: Challenge team-up end menu (online)

The host's end-of-match menu in an online Challenge team-up showed the online Rematch and Back to Lobby. Now it
offers what an offline Challenge match offers: Next Match after a win, or Try Again after a loss, plus Back to
Lobby. Guests get Back to Lobby only. A guest's Rematch did nothing anyway: the Challenge return path took the pick
and dropped it.

## What changed

- `crates/hst-play/src/play/match_stats/next.rs`: `set_team_challenge(Option<bool>)` (Some(true) host, Some(false)
  guest, None not a team-up match) and `team_challenge_pills(host, won)`. Online `pills()` uses them. Win = side 0
  won the match (the host's side is side 0). `HST_RESULT_CHALLENGE=won|lost` overrides it for a `--shot`. Next
  Match's note online reads "The next match on the list, same picks".
- `crates/hst/src/play/main_menu/online/team.rs`: `team_kept` (every online launch) clears the flag and sets it for a
  team-up Challenge match, host or guest. New `team_after_menu`: the host's Next Match moves to the list's next match
  (`challenge_next_id`) and lines it up for the team via `team_challenge_pick`, or shows the list if it can't be
  played. Try Again lines the same match up. The host's Back to Lobby is the same as ○ on the team list
  (`team_to_lobby`: lobby, the run's pages closed, Start reopens the list). The guest's Back to Lobby goes to the
  lobby with the pages kept.
- `crates/hst/src/play/main_menu/challenge_screen.rs` and `challenge_screen/next.rs`: offline launches and the return
  clear the flag. `challenge_after_menu` hands a team-up's pick to `team_after_menu`.
- Tests: hst-play `challenge_team_pills_host_and_guest`; hst `challenge_screen/team_next_tests.rs`
  (`challenge_team_host_next_try_again_lobby`, `challenge_team_guest_back_to_lobby`).
- `tools/check.sh -p hst challenge`, `-p hst team` and `-p hst-play next` pass.

## Not verified / not 1:1

- Front-end/menu only (ours by PLAN.md, no original to match): nothing to verify against the game.
- Not tried in a live two-machine online match or in a screenshot. The team-up flow needs two networked clients, so it
  is covered only by unit tests of the menu state and pill lists. The one-pill box (guest) uses the same layout code
  as the two- and three-pill boxes.
- The host's Back to Lobby closes the run's pages (as ○ on the list does) rather than leaving them open. This is a
  design choice, not from the task text.
