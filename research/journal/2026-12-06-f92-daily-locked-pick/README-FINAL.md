# F92 — Daily challenge locks the run's pick

The Daily challenge now keeps tier 1's pick for the whole run, as a Gauntlet run does.

- The run saves your hand, and on the Doubles daily the partner's costume and hand too. These are new run fields
  (`swap`, `partner_costume`, `partner_swap`, serde default) beside the characters and costume it already kept.
- `daily_pick` (Play on the page, Next Match, a finished store download) checks whether the shown run exists. If it
  does, `daily_locked_pick` reads the saved picks and `daily_play_locked` seats them ready and calls `daily_launch`
  with no roster. With no run yet, the roster opens as before: a new run picks again.
- On the Doubles daily the second human's device still takes the partner seat (co-op mate or `mate_dev`).
- If a locked character can't be seated (a mod character uninstalled, or barred), the roster opens so the run can go
  on.
- Tests: `tests_pick::daily_tier_two_plays_tier_one_pick` and `daily_doubles_tier_two_plays_both_picks`.
  `tests_next` and `daily_pick_plays_a_mod_character` were updated: tier 2 now launches instead of opening the roster.

## Not verified / not 1:1

- No check against the original: the Daily challenge is our own mode (front-end, no original to match).
- Runs saved before F92 have no hand or partner costume. They carry on right-handed, with the partner in costume 0.
- Team up (online) daily runs are unchanged: their picks happen in the lobby, which is outside this task's files.
- The run's saved costume stays locked. On screen, `daily_launch` still moves a human to their next costume when it
  matches a computer player's look in that tier, so the two can be told apart. This rule already applied to tier 1.
- With Online on, Play on the page still opens the Team up lobby (F87). That starts a Team up run, which is a
  different run from the locked one, so it is left as it was.
- The fallback when a locked mod character is gone (the roster opens) is a free pick. It is the only way to carry on
  the run without that character.
