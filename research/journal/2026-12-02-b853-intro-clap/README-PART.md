# B853 — spectators clap through the court intro (spec phase)

## What was recorded and how

Recorded on the real game over PINE (US disc, doubles, slot-2 route). The match is started by
`research/tools/b853_start.py`, which runs under `tools/pcsx2.sh`. It drives the slot-2 route to the confirm screen, applies
any court steps, starts the match, and saves the intro's first ticks to scratch slot 8. The confirm screen's default
court varies between runs, so the court is read back from the saved state.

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

Court 4's run is copied to `fixtures/b853/intro_c4.bin` for the port's test.

## Result

The original runs the walkers, court 5's creature crowd and the gallery manager on every intro tick. Ours holds them:
the intro holds the match's ticks, and only the players' motions, the trigger hold, the held ball and the carts keep
running. So the walkers play their idle clip freely, and court 5's marks and crowd freeze.

The clean-room spec is `SPEC.md` in this directory. It is written for the port session, which implements from the spec
and the recordings, with the decompile locked.

## Note on "clap marks"

On court 4 the walkers show no cheer marks during the intro (their mark count stays 0). The marks seen during the intro
are court 5's own 93 stadium marks, and those are the ones that jump.

## Not verified / not 1:1

- No side-by-side screenshot of the original intro. The `tools/screenshot.sh` copies came out truncated (copied while
  PCSX2 was still writing). The per-tick RAM recording is the evidence. The port session does the visual check.
- Court 5's creature crowd during the intro is inferred, not recorded. Its tick runs every frame, and the manager ticks
  through the intro.
- Courts other than 4 with walkers, singles, and the one-player case are not recorded. The walker tick is the same in
  all of them.
- Court 5's mark jumps were seen live (positions change between samples). They were not compared bit for bit.
