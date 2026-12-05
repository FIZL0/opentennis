# V7: release 2.0.1

Version 2.0.1, a patch bump: the 40 non-merge commits since v2.0.0 (published 2026-12-05 03:45 UTC) are menu and
online-lobby fixes and small UI changes (B925, B927, B929–B935, B896). No new modes.

- The project keeps its version in the workspace Cargo.toml and versions with `tools/release.sh`. It has no
  CHANGELOG.md: release.sh writes the "New in" list from the commit subjects, so the brief's CHANGELOG step does not
  apply.
- Worktree HEAD equalled main and origin/main (123d8664, B932 merged) before the release, so everything on main is
  included.
- `HST_RELEASE_NOTES=<list> tools/release.sh 2.0.1 publish` from this worktree, as V5 did. The 7-line list below was
  written by hand from the commit subjects; the plan: lines and wip commits are dropped.
- Result: `gh release view v2.0.1` shows it published as Latest (not draft, not pre-release) with 16 assets at 2026-12-05 07:39 UTC; the release-triggered pages run (47495147753) passed; Cargo version 2.0.0 → 2.0.1 ("Release v2.0.1", d40d7386; 67baf856 dev stats); the FIZL0/apps source rebuild was triggered.

## Notes as published

- Online lobbies stay open when you back out (no more Keep open question), and any online tile takes you back to
  yours. This works for Match, Tournament, Challenge, Gauntlet and Daily lobbies.
- Resuming a saved online match opens its lobby with the saved players. Your controller takes 1P back with X, and the
  match picks up at the saved score.
- Continue always opens your list of saved matches, even when there is only one.
- Online Tournament from the Clubhouse asks Singles or Doubles just once.
- Character select: a computer player's card shows the character your cursor is on while you pick for it.
- Character select: the controller's Start hint now says Rename, so it no longer looks like it starts the match.
- Clubhouse: the controller can reach tiles that span both columns, and Back from Continue zooms back into its tile.

## Not verified / not 1:1

none (release only; no gameplay change)
