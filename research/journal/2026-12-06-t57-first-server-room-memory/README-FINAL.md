# T57: `offbeat_first_server_comes_from_the_hosts_room` doesn't grow; it was blamed, not guilty

The merge's memory watch (2026-12-06, same event as T48-T55) ended the hst-play test binary at about 3 GB and listed
`play::first_server::tests::offbeat_first_server_comes_from_the_hosts_room` (crates/hst-play/src/play/first_server.rs)
as running. It was filed as T57.

## Findings

- Code read: the test builds one Room (doubles, 4 open seats, first server 2) and calls `play::netplay::flags` three
  times (host, guest, and first server 0), then parses the result with `FirstServer::from_args`. `flags` walks the
  room's fixed seat list (4) and match order (4 slots) once and returns about 20 strings; `from_args` is one pass over
  them. There is no data-dependent loop, no disc, no recording and no Bevy app. Nothing here can grow.
- Measured standalone (debug build, run from crates/hst-play:
  `hst_play-… --exact play::first_server::tests::offbeat_first_server_comes_from_the_hosts_room`, peak RSS from
  getrusage of the child): passes in 0.01 s, peak RSS 40 MB.
- The whole first_server module (3 tests, including the disc-reading `offbeat_first_server_reaches_the_match`, which
  builds a Bevy match app and steps at most 12 000 ticks): 1.4 s, 144 MB peak.
- The full hst-play lib suite passed (353 tests via tools/check.sh).
- Conclusion: the 3 GB belongs to the whole hst-play binary running about 400 tests in parallel. The recording-heavy
  fifty_hz and match tests hold hundreds of MB each (see T55). It is not this test. No code changed.

## Not verified / not 1:1

none. No gameplay or test behaviour changed.
