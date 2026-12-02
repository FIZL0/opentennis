# B853 spec: the court's figures tick through the court intro

Clean-room spec for the port session. Behaviour only: inputs, outputs, rules, the order things happen in, and the
quirks the game shows. Everything below was recorded on the real game (US disc, doubles, the slot-2 route).

## Setup before the intro

- The match-start message runs before the intro's first tick. With more than one player on court (every normal
  match: 2 singles, 4 doubles), each walker starts its cheer animation (animation 5, looping) at a random frame
  inside its own sixth of the cheer's length. Each walker takes one draw from the court generator for this. Its
  stagger counter is off. Each walker registers a cheer mark at its home.
- The gallery manager then sets the walkers' mark count to 0, straight after the registration.
- On court 5 the gallery manager sets court 5's own 93 stadium marks instead.
- Court 5's creature crowd stands up when there is more than one player.

## Through every intro tick

The intro lasts 394 ticks on court 4 and 446 on court 5. On every one of those ticks the original runs the court's
figures through their normal per-tick update, the same as during play. The ticks are not held for them.

Order within one tick, as in the match:
1. the creature crowd's step,
2. each walker's tick (its moves, then its animation),
3. the gallery manager (cheer sound, the marks' step, then its tick counter).

### Walkers

- Each walker runs its ordinary tick. Its cheer is looping and its stagger is not running, so each walker advances
  its cheer by one frame per tick and wraps around at the cheer's length. The loop never ends, so the walker draws
  nothing random.
- Recorded on court 4 with 4 walkers, cheer lengths 12, 9, 11 and 11 frames. At intro manager tick 3 the shown
  frames were 3.441, 4.899, 5.667 and 7.735, which is each walker's starting frame plus 2. Walkers advance once per
  intro tick; the shown frame trails the next one by one, as in the match.
- Walkers stay in the cheer, in idle mode, for all 394 ticks. They do not react to anything.
- Walkers show no cheer marks during the intro on court 4: their mark count stays 0 the whole time.

### Gallery manager

- It ticks on every intro tick. Its tick counter counts from the intro's start: it reaches 394 on court 4 and 446 on
  court 5 at the end of the intro.
- It steps the cheer marks each tick (see the next section for court 5).
- The gallery's cheer sound plays through the intro. It is the existing intro cheer, already ported in the intro
  code on its own copy of the court generator.

### Court 5's marks

- The 93 stadium marks stay set for the whole intro.
- Every 5th tick they jump to a random offset from their base. The base stays fixed; only the offsets move. Seen live
  at ticks 12 to 44: positions change between samples while the base does not.
- Each jump draws the same way the match's marks step does.

### Court 5's creature crowd

- Its tick runs every frame. It stood up at the intro's enter message (more than one player).
- On even ticks its level ping-pongs between 1 and 3, so it waves through the intro.

### Rain

- With rain (weather 2 or 3) the walkers' tick does nothing and the gallery manager is silent, as in the match.

## End of the intro

- The intro's last tick is followed by the first point's new-point message. It is seen in the next sample: the
  stagger counters are set to 0 and the cheer is still on, at the frames the intro left.
- That message restarts each walker's idle loop on its k-th tick, from a random frame. This is the existing
  behaviour.
- The gallery manager's tick counter restarts at 0.
- The walkers' mark count goes to 0. On court 5 the 93 marks go away at this point.

## Clapping sound and cheer marks

- The walkers' clapping does not start from the intro's applause sound. Both start together because the match-start
  message set the cheer and the gallery's cheers run from the intro's first tick.
- Clapping starts before intro tick 1 and stops at the first point's stagger after the intro.

## Random draws

- In every normal match (more than one player) the walkers draw nothing during the intro. Court 5's mark jumps do
  draw.
- In the original those draws come from the court generator, which the first new point reseeds. So draws made during
  the intro affect nothing after that point, except the figures' own state.
- The port may draw from the intro's own court-generator copy (the one the intro's gallery sound uses). It must keep
  the original's order: the gallery cheer, then the marks' step, on each tick.
- The sim's own generators and match timing stay untouched.
- Solo mode only: with one player on court the walkers start in their idle loop with the stagger running, and they do
  draw during the intro. The same tick rule applies, drawn from the same intro copy.

## Drawing

- Each walker shows its cheer at its current frame on every intro tick. Today the intro's generic motion tick plays
  their idle clip freely, so they look like they are standing still.
- Trigger creatures stay held during the intro, as they are now (B180).

## Port pointers (naming only)

- An intro tick hook called from the intro's per-tick pose code, as one call next to the existing trigger hold.
  It is implemented in the NPC play code (`play/npcs.rs` or a new module under `play/npcs/`). The existing walker
  start, step and step-around, the cheer and crowd steps, and the court 5 cheer step are the pieces to reuse.
- Test to add: `walkers_cheer_through_the_intro`, in `crates/hst-sim/tests/npc_intro.rs`, on
  `fixtures/b853/intro_c4.bin`. From the first sample's walker state, step each walker once per sample and compare
  animation, frame, next frame, speed, mode and counter bit for bit through the intro. Compare only the samples before
  the phase changes from the intro value. The sample layout is documented in `tools/record_npc.py` (run with
  `HST_GM=1`); the existing `walkers_animate_like_the_game` test in `crates/hst-sim/tests/npc.rs` shows the parsing.
- Visual check: a side-by-side against `tools/screenshot.sh` during the intro, on a court with walkers (court 4).

## Open questions

- Court 5's creature crowd waving through the intro follows from its tick running every frame and the gallery
  manager's tick counter running through the intro. It was not recorded on its own. The port should confirm this by
  eye.
- Otherwise: none.
