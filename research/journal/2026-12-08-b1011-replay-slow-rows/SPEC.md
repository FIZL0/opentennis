# B1011 spec: the instant replay's slow-motion row per highlighted shot

Behaviour of the original's replay director when it slows a replay down, written from the game program and checked
against B996's nine-replay recording (`context/b996/run1/orig.txt`, slot 5, replays forced after every point; the
game's own automatic highlight replay). Presentation only (PLAN.md: in-match presentation has to feel right): it
changes the frame clock, never the ticks the replay runs.

## Words

- **Slowed tick**: after a replay tick runs, *p* in-between frames are drawn before the next tick (p = 0: full
  speed). The recording's "held for n vsyncs" is p + 1 (its first slowed tick often reads one vsync short).
- **Ramp** from ×a to ×b over n ticks with curve (c1, c2): tick k (0 … n−1) of the ramp gets
  p = int(lo + (hi − lo) · f(k/n)), where
  - lo = max(a − 1, 1) and hi = max(b − 1, 0) (both clamps are the game's: the slow end never drops below one
    in-between frame while a ramp runs, the far end never below zero);
  - when a < b (speeding the slow-down up), 0.999999 is added to hi; otherwise (slowing back to normal, or a flat
    ramp a = b) 0.999999 is added to both lo and hi. The comparison is on a and b as given, before the clamps;
  - f(t) = t when c1 ≤ 0 or c2 < 0, else f(t) = (t ^ ((1 − t) ^ c2)) ^ c1 (with c2 = 0 this is t ^ c1). f is computed
    in single precision with the game's powf (`hst_sim::musl::powf` is what the port already uses).
  - After the ramp's last tick the clock is back to full speed unless the next half starts on the next tick.
- **Row**: a slow-motion recipe, two halves run one after the other, each a ramp:
  - first half: from ×2 to ×X1 over n1 ticks, curve (c1, c2) — skipped when n1 = 0;
  - second half: from ×X2 to ×1 over n2 ticks, curve (c1', c2');
  - when a row's n2 is 0, the second half is the **default lead-in**: n2 = the highlighted shot's lead (ticks from the
    hitter's swing start to the shot, as the replay camera's recorder keeps it) and X2 = budget / lead in whole
    numbers (integer division), with the row's own curve;
  - a **start delay** d: the first half starts d − 1 ticks after the row arms. Every row below has d = 1 (its first
    slowed tick is the arming tick itself), except row 9 (d = 12);
  - a **cut offset** (ticks after the recorded shot's tick at which the replay camera cuts on and the slow-down, if
    still running, stops: that tick and the ones after play at full speed).
- **Marked shot**: the point's last shot when its hitter won the point (recorder kind 3, or 6 when the shot is a
  smash, ball class 3) — exactly the replay camera's existing marking (`replay_camera.rs`, B990–B996). An ace is
  never marked (the camera needs two shots), nor is a last shot that lost the point.

## The rows

Values by meaning; the budgets are frames spread over the lead-in. Rows 1, 2, 3, 6 and 9 are
numbered by the recorder kind that arms them; rows 4, 5, 7 and 8 are armed by the situations in their "Used for"
column (there is no row 0).

| Row | Used for | First half (X1, n1, curve) | Second half (X2, n2, curve) | Cut offset |
| --- | --- | --- | --- | --- |
| 1 | a recorded strong shot (kind 1) | none | default lead-in, budget 31, curve (2, 0) | 10 |
| 2 | kind 2 (never seen set) | none | default lead-in, budget 62, curve (2, 0) | 20 |
| 3 | marked shot, not a smash (kind 3): the lead-in | none | default lead-in, budget 62, curve (2, 0) | 15 |
| 4 | the marked shot's hit, follow-on close-up | ×6, 3 ticks, (1, 0) | ×6, 13 ticks, (1, 0) | 30 |
| 5 | the marked shot's hit | ×6, 3 ticks, (1, 0) | ×6, 13 ticks, (1, 0) | 15 |
| 6 | marked smash (kind 6) | none | default lead-in, budget 120, curve (30, 7) | 15 |
| 7 | marked smash while the replay camera is already on its smash close-up | none | default lead-in, budget 120, curve (30, 7) | none (no cut) |
| 8 | replay with no marked shot | ×2, 1 tick, (1, 0) | ×2, 100 ticks, (10, 0) | none (no cut) |
| 9 | a recorded dive (kind 9) | ×2, 8 ticks, (1, 8) | ×12, 15 ticks, (1, 0) | 26; start delay 12 |

Notes on the table:
- Rows 4 and 5 ramp the same; they differ only in the cut: row 5's cut at the shot + 15 lands on the 16th tick of
  its 16-tick ramp, so that last tick (which would be p = 1) plays at full speed; row 4 plays all 16.
- Row 8 gives one in-between frame on every one of its 101 ticks: its first half is flat (×2 → ×2, p = 1), and its
  second half (×2 → ×1, lo = 1.999999, hi = 0.999999) only drops p to 0 once t^10 passes 0.999999, which never
  happens within 100 ticks (t ≤ 0.99). A steady half-speed stretch.
- Row 9's first half is flat ×2 (p = 1) for 8 ticks; its start delay of 12 means it starts 11 ticks after its
  arming.
- Rows 6/7: the steep curve holds the slow end for most of the lead-in, then drops to ×2 for the rest: lead 2 gives
  p = 59, 9; lead 16 gives 6, 6, 6, 6, 6, 6, 4, 3, 1, 1, 1, 1, 1, 1, 1, 0.
- Rows 6 and 7 pace the same; 7 only differs for the cameras (no cut). The port can treat them as one.

## When each row runs (the game's own highlight replay)

1. **Where the replay is first drawn.**
   - With a marked shot: the tick before its hitter's swing start (shot tick − lead − 1). This is B996's `shown`.
   - With no marked shot: max(last shot's tick − 20, the shot before it + 1). When the point had only the serve (an
     ace, or a fault-free serve that lost), the "last shot" here is the point's end (the tick the point was
     decided), clamped after the serve + 1.
2. **Marked shot, kind 3** (the common case, B996):
   - Row 3 arms on the swing start (shot tick − lead) and starts on that tick: the lead-in, budget 62 over the lead.
   - When the hitter hits (the shot's tick), the director switches to row 5 — or to row 4 when the replay's close-up
     of this hitter goes on to its follow-on close-up (a second camera on the hit; our replay cameras don't have
     it yet, so in practice always row 5). The switch restarts the clock from the row's first half on that tick:
     ×2 → ×6 over 3 ticks (p = 1, 2, 4), then ×6 → ×1 over 13 ticks (p = 5, 5, 5, 4, 4, 4, 3, 3, 2, 2, 2, 1, 1), cut
     at shot + 15 (row 5) or + 30 (row 4).
   - With no lead (no swing seen), row 3 would arm on the shot's own tick and the lead-in takes the last lead the
     director saw. Not seen on the original; keep B996's 2-tick fallback.
3. **Marked smash, kind 6**: row 6 arms on the swing start and runs the lead-in with budget 120 and curve (30, 7)
   over the lead. There is **no** switch at the hit: once the lead-in is over the replay plays at full speed through
   the smash and the rest of the point. (Recorded: replays 1 and 7.)
4. **No marked shot** (the last shot lost the point: an error, a ball out or in the net; or an ace): row 8 starts on
   the first drawn tick (step 1) and gives 101 ticks of p = 1, then full speed. Nothing else slows in that replay.
   (Recorded: replay 4.)
5. **Strong shots and dives earlier in the point** (kinds 1 and 9) arm rows 1 and 9 as their ticks come round:
   kind 1 with a lead on the swing start (else on the shot's tick), kind 9 20 ticks before its shot, row 9 then starting 11
   ticks later (its start delay). In the game's own replay these shots come before the first drawn tick (the replay starts at
   the marked shot), so they are passed while skipping and never slow anything: arming does nothing while the replay
   skips. Our recorder marks every non-final shot plain (kind 0) anyway. Nothing to port for this replay; listed so
   the rows are complete.
6. **One row at a time.** A row arming while another is running replaces it (the clock restarts from the new row).
   The cut of a row stops whatever ramp runs then.

## What the recording shows (vsyncs per tick, from the first slowed tick)

| Replay | Point | Original | Row(s) |
| --- | --- | --- | --- |
| 1 | smash winner, lead 2 | 59, 10 | 6 (p 59, 9) |
| 3, 5, 9 | winner, lead 2 / 2 / 4 | 31, 24, then 2, 3, 5, 6, 6, 6, 5, … | 3 then 5 (B996) |
| 4 | last shot lost the point | 2 × 101 | 8 |
| 7 | smash winner, lead 16 | 6, 7, 7, 7, 7, 7, 5, 4, 2 × 7 | 6 (lead 16) |
| 8 | winner, lead 8 | 7, 7, 7, 7, 6, 5, 4, 3, (1), 3, 5, 6, 6, 6, 5, 5, 5, 4, 4, 3, 3, 3, 2, 2 | 3 (lead 8) then 5 |

Replay 8 is the common rows: what B996 read as "slowed twice" is the lead-in (budget 62 over 8 ticks: 7, 7, 7, 7, 6,
5, 4, 3) and the hit's ramp. Two one-tick differences from the rows as written: the tick between them reads 1 vsync
(where the hit ramp's first tick, 2, is expected), and the hit ramp plays 13 second-half ticks where replays 3/5/9
play 12, i.e. its cut lands one tick later relative to the ramp. See the quirk below; not something to chase
(presentation rule).

`context/b1011/before.txt` has main's current pacing for the same points next to the original's: replays 1, 4, 7
differ (main gives every replay rows 3 + 5).

## The quirk to keep in mind

The switch from row 3 to row 4/5 is triggered by the replay close-up's subject reaching the hit in its scripted
motion, not by the sim's shot tick, and the switch re-anchors the cut to the switch tick + the row's offset. In
replays 3, 5, 9 everything lines up with the shot tick. Replay 8's two one-tick differences (above) mean its switch
and its cut were not where the shot tick predicts; which of the two moved was not settled from one recording.
Porting everything on the shot tick (as B996 does) is within the presentation rule.

## For the port (behaviour, not structure)

- Inputs the pacing needs per replay: whether there is a marked shot, its kind (3 or 6), its tick and lead, the tick
  of the shot before it, and, with no marked shot, the last shot's tick (or the point's end for a one-shot point).
  The replay camera already keeps the marking; the pacing has to see the same marking (same rule: last shot,
  hitter on the point winner's side, two or more shots; kind 6 when the ball class is the smash's).
- Check (the task's "extended with each row", cut deliberately to the rows a game replay can reach in our port):
  rows 1, 2 and 9 never run in the game's own replay (step 5), row 7 paces as row 6, and row 4 needs a camera our
  replays don't have, so they get no frame-loop case. The B996 frame-loop test (feel.rs) extended so each kind of
  replay appears — a won rally shot (rows 3+5), a
  won smash (row 6), a point lost by the last shot (row 8) — asserting the frames per tick above (± the existing
  clock-rounding tolerance), plus unit tests of the ramp for row 6 at leads 2 and 16 and row 8.

## Open questions

none
