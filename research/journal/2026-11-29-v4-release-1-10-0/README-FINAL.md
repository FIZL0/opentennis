# V4: release 1.10.0

Version 1.10.0, a minor bump rather than 1.9.3: the unreleased RELEASE_NOTES.md lines add features (Steam Controller
support, a new way of reading controllers on Windows/Mac/Linux, Steam Input layout on Wayland) beside one muOS fix.
The project has no written versioning rule; this is semver-style judgement, as 1.9.0 was a minor for new features.

- Worktree HEAD equalled origin/main (28b05846) when released, so everything on main is included.
- `tools/release.sh 1.10.0 publish` from this worktree (as V1 and V2 did): Cargo version 1.9.2 → 1.10.0
  ("Release v1.10.0"), dev stats, all builds, signed SHA256SUMS, GitHub release v1.10.0 published as Latest with
  16 assets, RELEASE_NOTES.md emptied after. release.sh pushed the task/V4 branch, which is how it publishes.
- Check: `gh release view v1.10.0` shows it published (not draft, 16 assets); the release-triggered pages run
  (site deploy, run 46246378131) passed. This project has no CHANGELOG.md or separate release workflow:
  RELEASE_NOTES.md and tools/release.sh take those roles.

## Not verified / not 1:1

none (release only; no gameplay change)
