# B1155 — merge gate links the shared data into a folder missing it

Follow-up of R25 (journal `2026-12-13-r25-gate-disc-link`). A runner merge folder had no
`Hot Shots Tennis (USA).iso` link (the link is git-ignored), so the disc tests failed in the gate and the merge was
evicted.

## Before (main's code, failing)

- Fresh `git worktree add --detach <scratch>/gmain main`, then `tools/gate.sh --since HEAD`.
- Output: only `gate: no crate changed since HEAD: nothing to run`, rc=0.
- Afterwards `ls -la | grep -c -- '->'` = 0, and `ls "Hot Shots Tennis (USA).iso"` gives "No such file or directory".
- So the gate on main leaves the folder without the disc, fixtures, context and mods links. Any disc test run there
  fails, as R24/R25 saw.

## Fix

`tools/gate.sh`: new `gate_links` function, called right after the `cd`.

- When the gate runs in a worktree other than the main checkout (the first `git worktree list --porcelain` entry),
  each of the disc iso, fixtures, context, mods and replacements that is missing (or a dangling link) gets a symlink
  to the main checkout's copy (`ln -sfn`). It prints `gate: linked X from MAIN`.
- If the main checkout has no disc either, it prints
  `gate: no disc link and none in the main checkout (<path>): put the disc there to run the gate` and exits 1 before
  any test runs.
- Names other than the disc that the main checkout also lacks (here: replacements) are skipped silently.
- In the main checkout itself nothing changes.

## After (same check, passing)

- Same scratch worktree switched to `task/B1155`: `tools/gate.sh --since HEAD` printed
  `gate: linked Hot Shots Tennis (USA).iso / fixtures / context / mods from /home/ryha/repos/opentennis`, rc=0. The four
  links exist.
- A second run links nothing.
- A dangling `fixtures -> /nonexistent` was relinked to the main checkout's copy.
- No-disc case: a `git clone --shared` with no iso, plus a worktree of it. The gate printed the "no disc link..." line
  and rc=1.

## Not verified / not 1:1

- Not run through a real runner merge (the gate's runner.toml call path). Checked by running `tools/gate.sh` in fresh
  worktrees by hand.
- No automated test: `tools/` has no shell-test harness, so the checks above are by hand.
