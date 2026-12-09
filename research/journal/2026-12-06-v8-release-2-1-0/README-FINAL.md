# V8: release 2.1.0

Version 2.1.0, a minor bump (not patch): new features landed since v2.0.1 (published 2026-12-05 07:39 UTC). They are
the Daily challenge celebration (F84), Daily leaderboard (F86), Daily name prompt (F85), home name chip and Profile
pop-up (F88), tournament player select like a normal roster (F90), Online mode tiles opening their own page first
(F87), one Mode menu with L3 opening it (B938, F81, F82), and online chat removed (C52a, C52b). On top of those come
online performance and frame-limit fixes (B958–B961) and many smaller fixes.

- The project keeps its version in the workspace Cargo.toml and versions with `tools/release.sh`. It has no
  CHANGELOG.md: release.sh writes the "New in" list from the commit subjects, so the brief's CHANGELOG step does not
  apply.
- Worktree HEAD equalled main and origin/main (9414a8e6, "plan: unhold V8") before the release, so everything on main
  is included.
- `HST_RELEASE_NOTES=<list> tools/release.sh 2.1.0 publish` from this worktree, as V5 and V7 did. The 14-line list
  below was written by hand from the commit subjects; the plan:, wip, test-infra (T38–T47) and journal commits are
  dropped.
- Result: `gh release view v2.1.0` shows it published as Latest (not draft, not pre-release) with 16 assets at
  2026-12-06 20:27 UTC; the release-triggered pages run (47697766407) passed; Cargo version 2.0.1 → 2.1.0 ("Release
  v2.1.0", b31dc843; 483e5be9 dev stats); the FIZL0/apps source rebuild was triggered (run 47697766208).

## Notes as published

- Daily challenge: win every tier and a celebration plays, with a trophy, confetti and your results.
- Daily leaderboard: medals for the top three, character faces, tier bars, your place, the player count and the time until it resets.
- Daily challenge asks for your name before your run goes on the leaderboard. Start on the Daily page changes it.
- Home shows your name on a chip next to Settings. It opens a Profile pop-up where you change your name or open the online settings.
- Tournament player select works like a normal match's: move your card, pick a computer player's character, and switch who plays each entrant per match.
- With Online on, Challenge, Gauntlet and Daily open their own page first. The lobby opens when you go on to pick players.
- Online lobby: one Mode menu shows every mode at once, and L3 (M on a keyboard) opens it. On phones and small windows the room code, top bar and Start button no longer sit under the touch controls.
- Online matches use less CPU, keep to your frame limit, and say once when the relay can't be reached, then keep trying quietly. On iPhone the game reconnects when you come back to it.
- Find a lobby works while your own lobby is kept open.
- Between points the court view dissolves into the player close-up and back.
- Pause menu Controllers: switching a player to or from the computer takes effect as soon as the match resumes.
- Fixes: cup matches end on Next Match, not Rematch; the umpire's chair no longer vanishes in close-ups; a lob after a fault no longer whistles into the next serve; Sakuragaoka's soccer ball casts one shadow; the Love Tennis Training Court has no light-blue bars; big mod packs install without freezing on slow disks; character cards show the grades a Daily opponent really plays at; emotes no longer cut each other off.
- Online chat is removed. Nothing in the menus used it.
- Cleaner trophy icon on the Challenge, Gauntlet and tournament screens.

## Not verified / not 1:1

none (release only; no gameplay change)
