# C56 gate runs tests, clippy and web check at once

tools/gate.sh now starts the three as background jobs, each taking its own test slot and memory admission (no job
holds a slot while waiting for another, so no deadlock between gates), then waits on all and prints every failure's
lines. Clippy uses its own target dir (`target-clippy/`, git-ignored, covered by check.sh's size cap) because cargo's
build lock on `target/` would serialize it with the tests. The first gate per slot rebuilds clippy's deps there.

## Not verified / not 1:1
- Not timed or failure-tested end to end (a full hst gate takes ~10 min); only `bash -n` and the no-change path ran.
  The timing check is in context/notes/run.log on the next merge touching crates/hst.
