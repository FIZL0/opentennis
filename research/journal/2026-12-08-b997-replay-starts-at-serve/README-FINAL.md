# B997: an asked instant replay starts at the serve

Bug (user, 2026-12-08): the instant replay started partway into the point. It should start where the original's does.

## Reproduced (before)

New test `replay_pace::an_asked_replay_starts_at_the_serve` runs a bot match through the app's frame loop and presses □ on the first point. On main's code it failed:

- The toss began at tick 186.
- The replay's first drawn tick was 346. That is in the rally, just before the second-to-last shot (shots at 282, 350, 428). The replay then slowed down.

## Reference (original, PCSX2 over PINE)

Run on slot 3, P1 driven with the virtual pad. Scripts: `context/b997/probe.py` and `probe2.py`. Logs: `context/b997/run1.txt`, `tri_rally.txt`, `tri_post.txt`.

- The game's own replay of a decided point is unchanged here (P0b4d3's capture). It skips to just before the highlighted (second-to-last) shot and slows down around it.
- A replay asked with □: the game notes the tick each time the server begins a toss. A toss that falls and is tossed again counts the new one. The replay skips unseen to 13 ticks after that toss start, then plays every tick at full speed. Seen: toss in the game's tick 3, picture back at tick 16; another run, toss in tick 4, picture back at 17. No highlighted shot is set, so no slow motion.
- △ during a replay (asking again in its post-point, or starting it over in its serve or rally): skips to 14 ticks before the first shot (the serve's contact). No slow motion. Seen both ways: the serve recorded in the game's tick 66, the picture back at tick 52, held two vsyncs.
- A point with more than 21 recorded shots: an asked replay starts 20 ticks before the 21st shot from the end. This is read from the game's logic, not captured.
- Tick counts differ by one step. Our tick counter goes up before the serve runs, the game's goes up after. So in our ticks the □ replay's first drawn tick is toss + 12, the △ one's serve − 15, and the long rally's 21st shot from the end − 21.

## What changed

- `crates/hst-play/src/play/instant_replay.rs`: the replay state remembers what started it (`Start`: the game's own Highlight, □ Toss, △ Serve).
- `crates/hst-play/src/play/replay_pace.rs`: logs the tick the server began the toss each point, filed with the point's shots. `plan` picks the first shown tick and whether to slow down by the start. A replay started over is planned afresh.
- Tests: `an_asked_replay_starts_at_the_serve` (frame loop) and `replays_start_where_the_original_shows_them` (the captured numbers). All 30 replay tests pass.

## After

The same frame-loop test now passes. The first drawn tick is 198: toss + 12, the skip's last tick, which is still the serve. After that it draws one tick per frame.

Reproduced: yes.

## Not verified / not 1:1

- The rule for rallies of more than 21 shots was read from the game's logic. It was not captured in PCSX2, because such a rally is hard to drive with the virtual pad.
- We count from our shot ticks (the tick where the rally's shot count goes up), not from the game's own shot records. Those can sit a tick or so off, so the △ start may be a tick early or late.
- For □, the game picks between the toss start and the first shot using a setting bit we have not identified. In every □ seen it was the toss start, so □ always uses the toss start.
- Compared by tick numbers over PINE, not side-by-side screenshots. Rendering is not the point here.
- The highlight's held picture is unchanged from P0b4d3. The original holds 3 vsyncs; we hold 1.
