# V13: release 2.5.1

Version 2.5.1, a patch bump: the only change since v2.5.0 (released an hour earlier the same day) is B1156. On touch
screens, tapping a computer player's card, or your own card again after picking it, brings up Confirm and the costume
buttons again.

- No CHANGELOG.md in this project: release.sh writes the "New in" list from the commit subjects, so the brief's
  CHANGELOG step does not apply.
- Screenshots not retaken: V12 retook docs/screenshots with the current build about an hour before. The only change
  since is touch-only, and the desktop screenshots don't show touch buttons, so the shots would be identical.
- Notes: a dry run (`tools/release.sh 2.5.1 dry`) gave one line with no mod mentions, used as is.
- Command: `CARGO_BUILD_JOBS=4 env -u HST_BG -u HST_PCSX2 tools/release.sh 2.5.1 publish` from this worktree, as V10 and
  V12 did. The full comparison against the original ran (HST_FULL_TESTS) and passed. The first try succeeded. The
  release commits are "Release v2.5.1" (c29d85a6, Cargo version bump) and "Dev stats for v2.5.1" (f60d6469, the tag
  target).
- Result: `gh release view v2.5.1` shows it published as Latest (not draft, not pre-release) with 16 assets at
  2026-12-13 21:16 UTC. Release-triggered pages run 49164935400 passed; push ci run 49164900954 passed. The
  FIZL0/apps source rebuild was triggered (run 49164934323).

## Not verified / not 1:1

none (release only; no gameplay change).
