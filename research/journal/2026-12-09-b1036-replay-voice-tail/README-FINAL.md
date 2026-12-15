# B1036: instant replay cuts the post-point's voice lines off

Report: `context/bug-reports/20261209-043613/hst-log.txt` (lines 4703-4725), iOS build 10f5ccf with mods, including
an umpire mod. The replay ended about 1.9 s after its cut-away, and a line still sounding was cut off by the next
serve's set-up.

## What happened

- On 10f5ccf the replay's post-point ended early. The replay re-ran only to the end of its pads, then the next
  serve came, and whatever was still sounding was cut by the serve set-up.
- Since B1028 (live state is restored when the replay's pads are spent) and B1035 (the replay starts 7 ticks after
  the board's pause, as the original does), the replay's post-point plays on into the restored live post-point,
  up to the next serve.
- Headless measure: the post-point is 149 frames both live and in its replay, for line-ups [6,1] and [8,0]
  (umpire 4).

## Desktop check

- Release runs, all CPU, `HST_REPLAY_EVERY=1`, singles stage 7, court 7, characters 8,0, umpire 2 (matching the
  report). Temporary logging on `Sound::stop` showed nothing stops a sounding voice at the replay's end. The only
  stops are the umpire's whistle or a new word mid-rally.
- The umpire's second word lands 0.83 s and the serve 1.95 s after the replay's cut-away. That matches the
  report's 1.9 s.

## Change

- No code change beyond a regression test:
  `crates/hst-play/src/play/instant_replay/tail_tests.rs`, `a_replays_post_point_lasts_as_long_as_the_live_one`.
  It passes.

## Open

- A mod umpire's or character's wav lines longer than the disc timing that paces the post-point can still be cut
  by the next serve. This is the same as in a live point without a replay, so it is not a replay issue.

## Not verified / not 1:1

- Not compared with the original over PCSX2 (whether it holds the replay's end until the voices finish).
  Presentation only.
- Not reproduced on desktop with the reporter's mods (iOS, mod umpire).
- Reaction lines: in one desktop replay the replayed post-point played no reaction lines while the live one did.
  They had already played live just before the replay started. Not chased.
