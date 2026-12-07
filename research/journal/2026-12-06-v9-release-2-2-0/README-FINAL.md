# V9: release 2.2.0

Version 2.2.0, a minor bump (not patch): new features landed since v2.1.0 (published 2026-12-06 20:27 UTC). They are
the Gauntlet strength ramp past King up to Superstar with all S grades, also in team-up (F91, F94), Gauntlet and Daily
always shot markers off (F93), Daily keeps the tier-1 pick (F92), and Daily/Gauntlet doubles with no two baseliners or
two net players (F95). On top of those come the fixes B962, B963, B964 and T124.

- The project keeps its version in the workspace Cargo.toml and versions with `tools/release.sh`. It has no
  CHANGELOG.md: release.sh writes the "New in" list from the commit subjects, so the brief's CHANGELOG step does not
  apply.
- Worktree HEAD equalled main and origin/main (6d335627, "plan: unhold V9") before the release, so everything on main
  is included.
- `HST_RELEASE_NOTES=<list> tools/release.sh 2.2.0 publish` from this worktree, as V5, V7 and V8 did. The 8-line list
  below was written by hand from the commit subjects; the test-infra (T48–T128 memory and test-turn work), wip, plan
  and journal commits are dropped.
- First attempt: the Windows cross build of hst was killed by signal 9 (out of memory, with other slots building and
  about 5 GB free of 30). It had already made the "Release v2.2.0" (86ecb475) and dev stats (e0d11570) commits, but
  nothing was published. The rerun with `CARGO_BUILD_JOBS=4` succeeded and added another dev stats commit (0113f1f0).
- Result: `gh release view v2.2.0` shows it published as Latest (not draft, not pre-release) with 16 assets at
  2026-12-07 03:31 UTC; the release-triggered pages run (47743011067) passed; Cargo version 2.1.0 → 2.2.0; the
  FIZL0/apps source rebuild was triggered (run 47743010851).

## Notes as published

- Gauntlet: past King the computer players keep getting stronger step by step, up to Superstar with all S grades, on every machine and in team-up runs too. The Ladder card shows how strong they are.
- Gauntlet and Daily challenge matches always play with shot markers off, and their match conditions say so.
- Daily challenge keeps the character, costume and hand you picked for the first tier for the whole run, so later tiers start straight away.
- Daily challenge and Gauntlet doubles: computer teams never pair two baseliners or two net players.
- Between points the close-up holds still while the next point is set up, and the score panel's player labels fade in with the court instead of popping up over the close-up.
- Save Bug Report saves a fresh report on every press, shows how many you've saved, and opens its folder only the first time.
- A click that opens another window no longer leaves your next click in the menus doing nothing.
- Two Quickplay lobbies that find each other now always join the right one.

## Not verified / not 1:1

none (release only; no gameplay change)
