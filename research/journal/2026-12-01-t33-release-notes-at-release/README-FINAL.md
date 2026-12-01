# T33: release notes written at release time

User, 2026-12-01: release notes are written at release time, not per task.

## What changed

- `tools/release.sh`: the "New in" list now always comes from commit subjects since the last full release tag
  (`git describe --exclude 'v*-*'`). Pre-release tags such as `v1.11.0-beta.1` are skipped, so the next release
  covers everything since v1.10.0. `claude -p` simplifies the raw list into player lines unless
  `HST_RELEASE_RAW_NOTES=1` is set. The `notes.md` argument, the `RELEASE_NOTES.md` path and the commit that
  emptied it after a release are gone. Each raw line appears once (repeated subjects and re-added note lines are dropped).
- New `dry` argument: `tools/release.sh 1.11.0 dry` prints the list and exits before the signing key, builds or
  any commit.
- Bridge for the first release: lines ever added to `RELEASE_NOTES.md` within the range (found with `git log -p`)
  are appended to the raw input. Subjects from that time (e.g. "D4 Release notes for Challenge camera, hints and
  opponent setup") don't say what changed. Later ranges never touch the deleted file, so it adds nothing there.
- `RELEASE_NOTES.md` deleted. The `!/RELEASE_NOTES.md` line in `.gitignore` removed. Comment in `tools/ios-source.sh`
  updated.
- `runner.toml`: the `joinable` entry for `RELEASE_NOTES.md` removed.
- `AGENT.md` "Release notes" section rewritten: no per-task line. Commit subjects say plainly what changed (for
  player-visible changes, what the player sees) and never name a mod or the mod store.
- Open tasks: `RELEASE_NOTES.md` removed from their files via `agent-runner plan edit <ID> --files` for F39, F37,
  B802, B801, B801b, B800, F33, B799, F32, F32b, F30, F29, F28, F27. B801 and F33 also had an empty entry, dropped.
  No open task names the file now.

## Checks

- `HST_RELEASE_RAW_NOTES=1 tools/release.sh 1.11.0 dry`: "commits since v1.10.0", no repeated lines,
  includes the Challenge camera and loading-hint lines.
- Simplified dry run: 37 player lines, including the Challenge "Camera - same side" line, the Challenge and Training
  loading hints, and computer opponents playing with the strength and style their match sets.
- Only the dry path was run. The full release path (builds, publish) was not run.

## Not verified / not 1:1

None. Tooling only; no gameplay change.
