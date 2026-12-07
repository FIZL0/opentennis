# T126: the netplay match tests keep to a turn cap

T126 asked for a cap on how many netplay match tests build their peers' worlds at once, so a run of
`play::netplay::` stays well under 8 GB at any thread count (16 threads had peaked at 7.4 GB, see T64).

## Findings

- The cap was already in place. T62/T64 added the "match turns" counter in the `matches` test module of
  `crates/hst-play/src/play/netplay.rs` (`take_match_turn`). Its default is 3 at once, and `HST_NETPLAY_MATCHES`
  overrides it. T64 measured 7.3 GB down to 3.4 GB on 16 threads. T126 needed no code of its own.
- T123 (commit 6b90eea4 on this branch) added a second, shared budget in
  `crates/hst-play/src/play/heavy_tests.rs`: 1200 MB of heavy turns at once. Netplay match tests count 600 MB each,
  the six biggest 1000 MB. The test binary also keeps two glibc heaps and trims freed memory when a heavy turn ends.
  A match test takes its heavy turn before its match turn.
- Measured now, debug `hst-play` test binary run from `crates/hst-play`, RSS sampled every 0.2 s, `play::netplay::`
  only, all passing:

| Threads | Heavy budget | Peak RSS | Wall time |
|---|---|---|---|
| 16 | on (T123) | 1.07 GB | 131 s |
| 5 (the gate's: `nproc/3` here) | on (T123) | 1.01 GB | 134 s |
| 5 | off (`HST_HEAVY_MB=100000`, two heaps on) | 1.75 GB | 80 s |

## Wall time

The brief asked for about the same wall time at the gate's thread count. With T123's budget, netplay alone goes from
80 s to 134 s at 5 threads. That cost is T123's: it asks for at most one or two heavy tests at once. T126's own
counter adds nothing on top.

## Not verified / not 1:1

- No gameplay changed, so there was nothing to check against the original.
- Measured on this 16-core machine only. Peaks scale with the number of turns, not with cores.
