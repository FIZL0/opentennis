# B853 — spectators clap through the court intro (spec phase)

## What was recorded and how

Recorded on the real game over PINE (US disc, doubles, slot-2 route). The match is started by
`research/tools/b853_start.py`, which runs under `tools/pcsx2.sh`. It drives the slot-2 route to the confirm screen, applies
any court steps, starts the match, and saves the intro's first ticks to scratch slot 8. The confirm screen's default
court varies between runs, so the court is read back from the saved state. From `b853_start.py`, `6` reaches court 5
when the confirm screen's default is court 8 (the default alternates between courts 8 and 4 between runs; `0` shows
which).

The per-tick recording is then made with:

    HST_GM=1 tools/pcsx2.sh python3 tools/record_npc.py 8 <frames> <out>

`research/tools/b853_show.py <recording>` prints a recording as one line per change: the vsync, the match phase, the gallery's
mark count and kind, the manager's tick counter, and each walker's animation, frame, mode and stagger counter.

Runs are kept in `context/b853/`:

- `c8_intro.bin` and `c7_intro.bin` (courts 8 and 7): saved too early, so no walkers were in that RAM. Court 7's
  intro still showed the manager counting 394 ticks.
- `c4_intro.bin` (court 4): 4 walkers, 600 samples. The cheer runs through the intro, the walkers' mark count stays 0,
  and the idle loop restarts after the first point.
- `c5_intro.bin` (court 5): no walkers. 93 marks are set for the whole intro and cleared at the first point.
- `c5_crowd.txt` (court 5, from `research/tools/b853_crowd.py`, which loads scratch slot 8 saved on court 5 by
  `research/tools/b853_start.py` and samples the 8 creature-crowd objects each tick): on all intro, level changing
  every 2nd tick, seated at the first point.

Court 4's run is copied to `fixtures/b853/intro_c4.bin` for the port's test.

## Result

The original runs the walkers, court 5's creature crowd and the gallery manager on every intro tick. Ours holds them:
the intro holds the match's ticks, and only the players' motions, the trigger hold, the held ball and the carts keep
running. So the walkers play their idle clip freely, and court 5's marks and crowd freeze.

The clean-room spec is `SPEC.md` in this directory. It is written for the port session, which implements from the spec and the recordings, with the decompile locked.

## Screenshot

One original screenshot is now taken: `context/b853/orig_intro_c.png` (intro tick 319, court 4, match camera, walkers
visible). The earlier copies were truncated because they were copied mid-write. The port session does the side-by-side.

## Note on "clap marks"

On court 4 the walkers show no cheer marks during the intro (their mark count stays 0). The marks seen during the intro
are court 5's own 93 stadium marks, and those are the ones that jump.

## Not verified / not 1:1

- A still screenshot can't show the clap motion itself. The motion is proven by the per-tick recording.
- Singles, one-player, and other walker courts are not recorded. They follow the same tick rule.
- Court 5's mark jumps were seen live (positions change between samples). They were not compared bit for bit.
- The walkers' moves (`Wander`) during the intro are not compared to the recording. The fixture test uses the plain step; the players stand far from the walkers, so they should not move.
- Court 5's crowd waving and mark jumps are not compared bit for bit in the port. They reuse the match's proven `Crowd::step` and `Cheers::step`.
- The solo (one-player) order of the walkers' draws relative to the gallery's intro start reaction (`Gallery::point` on tick 1) is a guess: the figures tick before it.
- The walkers' cheer marks don't follow their neck during the intro. Their count is 0, so nothing is drawn, and the first serve clears them.
- The side-by-side can't line up the exact frame. Ours shows the banner at 5.3 s; the original's capture is at intro tick 319. The pose was checked by eye only.

## Port (2026-12-02)

- `crates/hst-play/src/play/npcs/intro_figures.rs` (new): one intro tick of the court's figures, as during play. Court 5's
  creature crowd steps, and each walker runs its ordinary tick (`Walker::step_around`: moves, then animation; nothing in
  the rain). After the gallery's intro cheer, the cheer marks step (court 5's 93 jump) and the manager's tick count goes
  up. Both are skipped in the rain, with the gallery silent. `show_walkers` draws each walker at its tick's frame and
  spot after the intro's generic motion tick. It is called from `intro::pose_players`, next to the trigger hold.
- `crates/hst-play/src/play/intro.rs`: the `sounds` system's per-tick loop calls the figures' tick before the gallery's
  cheer, and the marks and manager after it. All of it runs on the intro's own court-generator copy (`Intro::rng`), so the
  match's generators and timing are untouched. The figures tick even with no sound output (the `Sound` resource became
  optional there).
- The first serve after the intro already restarts the tick count, seats the crowd, clears the marks and staggers the
  walkers' idle loops (existing `point_news`), so nothing changed there.
- Test `walkers_cheer_through_the_intro` (`crates/hst-sim/tests/npc_intro.rs`, `fixtures/b853/intro_c4.bin`): from the
  first sample, each of the 4 walkers is stepped and compared bit for bit (animation, frame, next, speed, mode, counter,
  advancing) through all 395 intro-phase samples. No draws. Two long frames in the recording (the game stood still a few
  vsyncs, then a sample read mid-frame) are handled by allowing 0–2 ticks only on the 12 samples next to a
  manager counter that didn't go up by one, the same for every walker; every other sample is exactly one tick, and the
  walkers carry their own stepped state through. The total ticks equal the manager's counter delta (390). Passes.
- Visual check: `tools/shot.sh` on court 4 at 5.3 s and 5.5 s into the intro (`context/b853/port1/`, side-by-side
  `side.png` beside `context/b853/orig_intro_c.png`). The walkers now hold the cheer/clap pose with hands raised instead of
  standing in their idle. The court 5 shot runs fine.
