# T133: `play::snapshot::hash::tests::values_hash_apart` is not a runaway

Task: the runner's memory watch filed it as holding 1 GB in merge2 and asked to bound what it allocates.

## Findings

- The test hashes a few small tuples through the serde state hasher (`crates/hst-play/src/play/snapshot/hash.rs`). There is no loop, no recursion over shared data, and no list that grows per case.
- Measured alone: the `hst_play` test binary run with `--exact` on this test, child peak RSS via getrusage: 40 MB peak, finishes in 0.00 s.
- How it came to be blamed: agent-runner's `memory_watch` (`agent_runner/watch.py`, `thread_names` / `test_names`) names the tests a killed process was running from its thread names. The kernel cuts thread names to 15 characters, so the test thread shows as `play::snapshot:`. `test_names` then matches every test whose name starts with that prefix. The `hst_play` binary has exactly 13 such tests, and those are the 13 tasks T132–T144 filed from B975's merge.
- The watch's other rule (when free memory is under `min_free_mem_gb`, kill the biggest runner process if it holds at least 1 GB) fits a whole `hst_play` test binary running several Bevy-app snapshot tests at once on a loaded machine. So the 1 GB belongs to the whole process, and this test is at most an innocent bystander.

## Change

None to the code. Nothing here was unbounded, so there is nothing to bound.

## Fix outside this repo

agent-runner should not prefix-match a 15-character cut name against many tests. For example, it could attribute only when the cut name matches exactly one test, or report "one of N tests". The same false attribution probably applies to T132 and T134–T144. Each of those should be measured alone before anyone looks for a leak.

## Not verified / not 1:1

None (test infrastructure; nothing to compare with the original game). The merge2 process's own memory at kill time could not be reconstructed: it is gone, and the runner log only records its total RSS.
