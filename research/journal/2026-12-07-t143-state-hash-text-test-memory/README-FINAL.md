# T143: play::snapshot::tests::state_hash_follows_the_text memory report

## Question

The runner filed T143: "make the test play::snapshot::tests::state_hash_follows_the_text stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound and bound it."

Does this test grow without bound, and does it need a code change?

## What the log shows

`context/notes/run.log` (2026-12-07T12:02:35):

- The memory watch ended the whole `hst_play` test binary in merge2 (`hst_play-055d154ee0e6062f --skip play::netplay::`) at 1.2 GB resident.
- It was picked as "the run's biggest process" while 3.7 GB was free, under `min_free_mem_gb` 4 GB.
- At 12:02:36 it named all 13 `play::snapshot::` tests then running or sharing the cut 15-character thread-name prefix, this one among them. The named test is a guess.
- The same kill filed T139 and T140, and both found no growth.

## Measurements

On this branch, debug test binary, ISO present:

- The test alone passes in 1.2 s. Peak RSS (VmHWM) 157 MB.
- A temporary probe printed VmRSS every 100 ticks over its 600 ticks. RSS stayed flat at 156.8 to 157.0 MB. All 600 ticks changed the hash (changed 600, same 0).
- A second probe ran 6000 ticks (10x), printing every 1000. RSS stayed flat at 157.0 to 158.6 MB. It passed in 5.3 s.
- Both probes were removed afterwards.
- The test keeps only two values (the last hash and the state text) and one snapshot per tick. Each is dropped on the next iteration, so nothing accumulates.

## Conclusion (no change)

Nothing in this test is unbounded: RSS is flat over 6000 ticks, 10 times the test's own length, and the test holds no growing list. No code change is made.

The real cause is agent-runner's `memory_watch`, outside this repo. It picks the biggest process under low free memory, even a normal test binary, and names every test that shares the 15-character thread prefix.

## Not verified / not 1:1

None. No gameplay or rendering was touched, and nothing was compared against the original.
