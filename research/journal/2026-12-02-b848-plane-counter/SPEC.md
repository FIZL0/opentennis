# B848 spec: the Aloha Beach plane after a game won on a counter (the scoreboard's fourth point kind)

This is the clean-room spec. It describes the original's behaviour in words. The port session works from this and the
recordings.

## Summary

- The scoreboard gives every decided point a *point kind*:
  - 0: none
  - 1: service ace
  - 2: return winner
  - 3: smash
  - 4: counter
- Court 2's plane (trigger type 6) and court 1's landing mark (trigger type 2) act on message 7 (the scoreboard's
  pause end). They act only when all three hold:
  - a game or set was won, and the match did not end on that point;
  - the point kind is not 0;
  - the umpire's call is plain (no call shown).
- So "named" in our `npc::Near::named` should mean "point kind is not 0".
- Today hst-play `npcs.rs`, `match_news`, approximates it as "the last hitter's team won, and the point had 1 or 2
  shots, or a smash". That misses kind 4 entirely. It also misses the error cases for kinds 1 to 3.

## The counter flag

- A counter is exactly what our `Finish::strike` (hst-play `popups.rs`) already computes. It is the same rule as the
  Counter banner.
- Each player has its own counter flag.
  - It is cleared at the start of each of that player's swings.
  - It is set at contact when the stroke is a counter.

## The shot record

- Each time a new shot is counted in the rally phase, the scoreboard records:
  - that shot's branch: serve, ground stroke, volley, dive or smash;
  - the hitter's counter flag.
- The serve counts as a shot.
- The record keeps the last two shots: the latest one and the one before it. It keeps who hit each.
- At each point's set-up, both records are cleared (branch "none", flag off).
- The record sees the shot's own flag. In the capture, the flag shows on for the shot it belongs to.

## Classification when the point is decided

Terms:
- **N**: the number of shots played in the point.
- **Error**: no ball struck a player, and the last hitter's own shot lost the point for their side.
- **Winner**: not an error. That is, the last hitter's side won, or a ball struck a player.
- **Credit(p)**: false when a ball struck a player and that player is on p's team. Otherwise true.
- **Net cord**: the ball landed in after touching the net. Every check below fails, so the kind is 0.

Steps:
- The kind is set to 0 at the start of each classification.
- Then, in this order:
  - N = 1: kind 1 if credit(server).
  - N = 2, winner: kind 2 if credit(last hitter, the receiver).
  - N = 2, error: kind 1 if credit(server).
  - N = 3, error: kind 2 if credit(last hitter). Note that this is the last hitter, the one who erred.
  - N = 3 or more, winner: read the latest record.
    - A smash gives kind 3.
    - A counter flag gives kind 4.
    - Kind 4 wins over kind 3.
    - Each needs credit(last hitter).
  - N = 4 or more, error: read the record before, the winning side's last shot.
    - A smash gives kind 3.
    - A counter flag gives kind 4. Kind 4 wins over kind 3.
    - Each needs credit(that shot's hitter).
  - Anything else: kind 0.

Notes:
- With N = 1, the kind is set whatever the call. A fault or a double fault also gets kind 1.
- Only plain calls matter to the plane and the mark.

## Evidence

Captured over PINE from the original. The scripts are in this journal's `scripts/` folder. The outputs are in
`context/b848/`, which is not in git.

- Bot-only save (slot 5), watched for 9 minutes with no forcing. At each point's end the capture logged:
  - the kind, the result, and the call shown;
  - the shot count;
  - the two recorded branches and their counter flags.
- Kinds seen at point ends:
  - 0: most points.
  - 2: two shots with a return winner. Once, three shots with an out call.
  - 3: a smash as the latest shot, with 5 to 13 shots.
  - 4: once.
- The kind-4 point: 4 shots, a game won, an out call. The latest shot was a volley with no counter. The shot before
  it was a ground stroke with the counter flag. So the error case reads the shot before.
- Court 2, P1 serves then stands, bot opponent (`watch four`): the point kind held at 4 while the scoreboard was up.
  - On plain points that won no game, the plane did not fly.
  - On the game-won point (point 3), it flew.
  - So kind 4 counts for the plane.
- Not captured: a natural kind 4 on a plain-call game win on court 2. This is rare, because it needs a counter as the
  winning shot.

## Port notes (hints, not rules)

- `Finish` already keeps the latest shot's branch and counter flag (`last`), and the last two branches (`branches`).
- `finish_kind` is the winner case of this rule, with no credit check.
- The port needs:
  - the counter flag of the shot before, and its hitter;
  - the error/winner split;
  - the credit check with body hits;
  - then `match_news` sets `named` from the kind.
- Test with a unit table built from the capture rows above, plus the named check.

## Open questions

none
