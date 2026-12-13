# R25 — gate folder without the disc link

Finding: a worktree/gate folder gets git-ignored symlinks to the main checkout's shared data
(`Hot Shots Tennis (USA).iso`, `fixtures`, `context`, `mods`, `replacements`). `*.iso` is git-ignored, so a fresh
merge folder has none, and disc tests then fail in the gate, which evicts the merge (R24).

Change called for (code, so queued, not made here: R25 is a research task): at the top of `tools/gate.sh`, after the
`cd`, for each of those names missing in the gate folder, `ln -s` it from the main checkout (`agent-runner home`'s
repo / the `git worktree list` first entry). If the main checkout lacks the iso, stop with
`gate: no disc link and none in the main checkout` (exit 1, a reason, not a test failure).

## Not verified / not 1:1
none (nothing implemented; the link set was read from a worktree listing only).
