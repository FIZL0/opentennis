# T64: the netplay tests share a memory gate

The runner's memory watch ended the hst-play test binary in slot s3 at 8 GB. It filed a task to bound
`play::netplay::tests::a_state_text_goes_in_pieces_that_join_back`.

## Findings

- That test is not the cause. Alone it peaks at 40 MB and finishes in 0.00 s. Its piece-cutting function is bounded:
  every piece is at least one character.
- The watch named the test from the binary's thread names. Linux cuts those to 15 characters, and `play::netplay::`
  is exactly 15, so it matched every netplay test. The one kill filed **61 tasks** (T62–T122), all `play::netplay`
  tests.
- Each of the 61 measured alone from `crates/hst-play` (RSS sampled every 50 ms): all pass and none grows.
- The match tests (`play::netplay::tests::matches`, 43 of them) each hold a steady 0.5–1 GB of Apps for their run.
  The peak was 952 MB (`a_japanese_disc_plays_a_us_hosts_match`). The serial total is 258 s.
- The whole netplay set at once on 16 threads, before the change: **peak 7.3 GB, 70 s**. That matches the 8 GB the
  watch saw.

## Change

`crates/hst-play/src/play/netplay.rs`, test module `matches`:

- Before a test's first App, `app_in` waits for a "match turn" (`wait for a match turn`).
- At most `HST_NETPLAY_MATCHES` match tests (default 4) hold turns at once.
- A turn belongs to the test's thread and is given back when the thread ends. libtest runs each test on its own
  thread, so that is when the test ends, and also when it panics.
- Later Apps in the same test reuse the turn.

After the change: **peak 3.4 GB, 76 s**, 49 passed, 12 ignored (as before).

Plan: the 58 duplicate tasks were dropped as duplicates of T64. T63 and T68 were left open because other slots were
working on them.

Follow-up for agent-runner (a different repo, not filed here): naming a test from a 15-character thread name prefix
can match many tests. The watch should say the name is ambiguous, or file one task for the prefix, instead of one
task per test.

## Not verified / not 1:1

- No gameplay changed, so there was nothing to check against the original.
- The peak was measured on this 16-core machine. The gate's peak scales with the number of match turns, not with the
  number of cores.
