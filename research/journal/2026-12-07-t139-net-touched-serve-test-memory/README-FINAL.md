# T139: play::snapshot::tests::receiver_gives_up_a_net_touched_serve memory report

## Question

The runner filed T139: "make the test play::snapshot::tests::receiver_gives_up_a_net_touched_serve stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound and bound it."

Does this test grow without bound, and does it need a code change?

## What the log shows

`context/notes/run.log` (2026-12-07T12:02:35):

- The memory watch ended the whole `hst_play` test binary in merge2 (`hst_play-055d154ee0e6062f --skip play::netplay::`) at 1.2 GB resident.
- It was picked as "the run's biggest process" while 3.7 GB was free, under `min_free_mem_gb` 4 GB.
- At 12:02:36 it filed every `play::snapshot::` test, this one among them. Thread names are cut to 15 characters, so every thread shows the same prefix. The named test is a guess.
- Same kind of kill as T134 and T136.

## Measurements

On this branch, debug test binary, run from `crates/hst-play` with the ISO present:

- The test alone passes in 3.6 s. Peak RSS (VmHWM) 156 MB.
- It finds its net-touched serve early and returns.
- To check the longest path, a temporary probe ran the same xorshift pad walk (seed 6) for the full 40000 ticks without the early return, printing RSS every 2000 ticks. RSS stayed flat at 156.4 to 156.7 MB the whole way, in 10 s. The match kept playing points, with shots and phases changing. The probe was removed afterwards.
- The one list that grows in this test app is `Game::sounds`. The test app adds no `play_sounds` system to drain it, so it holds about 600 small entries over 40000 ticks (tens of KB). Not a memory problem; left as is.

## Conclusion (no change)

Nothing in this test is unbounded: RSS is flat over the full 40000-tick walk, and the only growing list is tens of KB. No code change is made.

The real cause is agent-runner's `memory_watch`, outside this repo. It picks the biggest process under low free memory, even a normal test binary, and names every test that shares the 15-character thread prefix.

## Not verified / not 1:1

None. No gameplay or rendering was touched, and nothing was compared against the original.
