# T72: `hashes_compare_whichever_comes_first` doesn't grow; it was blamed, not guilty

The run's memory watch (2026-12-06, same event family as T48-T59, T65, T66 and T69, see T58's journal) ended the
hst-play test binary in slot s3 at about 8 GB and listed `play::netplay::tests::hashes_compare_whichever_comes_first`
(crates/hst-play/src/play/netplay.rs) as running. It was filed as T72.

## Findings

- Code read: the test builds one `Lockstep` with 4 seats and delay 3 (the constructor fills 3 pending tick slots with
  idle pads). It makes four hash calls: two of its own hashes and two of the peer's. Each call inserts one entry and
  runs one `retain` pass over the peer hashes waiting for a match, which removes any it can compare. So at most two
  hashes are stored, and nothing loops more than a few times. No World, disc, network, or clock. Nothing to bound, so
  no code was changed.
- In a real match the own-hash map keeps one entry per 30 ticks for the whole match. That is a known, intended cost
  of about 16 bytes each and is unrelated to this test.
- Measured (debug test binary built at main 9944d03c, peak RSS of the child via getrusage):
  - this test alone, 3 runs: peak 40 MB, each finished in 0.00 s.
  - `tools/check.sh -p hst-play hashes_compare_whichever_comes_first` passes.
- Conclusion: the 8 GB was the whole hst-play binary with its heavy tests overlapping while other slots built (the
  per-test peaks T58 measured). This test was only the one running when the watch fired. The fix is T123 (still open:
  a shared lock so at most one or two heavy hst-play tests run at once). No new task filed.

## Not verified / not 1:1

I did not reproduce the 8 GB of the s3 run, which ran the full binary alongside other slots' builds. I measured only
this test alone, repeated. No gameplay or test behaviour changed, so there is nothing to check against the original.
