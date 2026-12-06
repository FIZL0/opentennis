# F93: Gauntlet and Daily matches play with shot markers off

Gauntlet and Daily challenge matches now always play with shot markers off, whatever the player's setting. Their
conditions lists show "Shot markers off", as Challenge's already does.

## What changed

- Daily: every tier's match setup (singles, and the doubles and team pairs built on it) sets markers off. Challenge's
  shared launch rules (`challenge_match::challenge_rules`) then add `--no-shot-markers`. The tier's condition rows
  (`daily_challenge/pick.rs` `tier_rows`, used by the Match conditions panel and the roster strip) gain a
  "RULES: Shot markers off" row.
- Gauntlet: `gauntlet_flags` (`gauntlet/step.rs`) ends with `gauntlet_markers_off` (`gauntlet/run_rules.rs`). It adds
  `--no-shot-markers` once, when an offline run's match is playing. The roster conditions strip
  (`gauntlet_strip_rows`) gains a "RULES: Shot markers off" cell. The Setup page's own editable strip is unchanged.
- Team up (online): a Gauntlet run's match launches from the lobby (`online/team.rs` `team_kept`), which now adds
  `--no-shot-markers` on the host's and guests' machines, and the team strip lists the rule too. A Daily team-up's
  tier already carries markers off in the room's match description.

## Tests

- `gauntlet/tests_rules.rs` `a_runs_match_plays_with_shot_markers_off`: with Play's setting on and off, the run's match
  has the flag exactly once, Play's own match keeps the setting, and the strip lists it.
- `daily_challenge/tests_run.rs` `daily_tiers_play_with_shot_markers_off`: every tier, singles and doubles. The
  page-launch test also checks the flag.
- `online/team.rs` `team_gauntlet_match_plays_with_shot_markers_off`, and the Daily team-up test checks the flag.
- `tools/check.sh -p hst main_menu`: 729 passed.
- Gauntlet's roster strip shows the rule as its own "Rules" cell beside "Offbeat rules" (Challenge folds all its rules
  into one cell; Gauntlet's offbeat cell is a separate run setting).

Build note (environment only, nothing committed): on this machine glibc 2.44's `spawn.h` declares only
`posix_spawn_file_actions_addchdir_np`, so SDL 3.4.20's build script failed when it reran. The tests ran with
`CFLAGS="-Dposix_spawn_file_actions_addchdir=posix_spawn_file_actions_addchdir_np"`.

## Not verified / not 1:1

- Not checked against the original game. Shot markers and these modes are our own additions, so there is no original
  to compare with.
- No live in-game run was made. The checks are menu unit tests only.
