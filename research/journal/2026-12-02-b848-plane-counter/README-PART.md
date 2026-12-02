# B848 — Aloha Beach plane: the fourth named-point kind (spec phase, PART)

This session read the decompile and wrote `SPEC.md` (clean-room spec phase). The next session ports it from the spec,
with the decompile locked. Whose move it is: the agent continues with the port phase.

## Found

- The point kind is the counter. Our `Finish::strike` (hst-play `popups.rs`) already computes it, the same rule as the
  Counter banner.
- Our named check misses kind 4 entirely. `match_news` (hst-play `npcs.rs`) uses "last hitter's team won, and 1 or 2
  shots, or a smash". It also misses the error cases for kinds 1 to 3.
- The error case reads the shot before the last one. The kind-4 capture point had a volley as the last shot and a
  ground stroke with the counter flag before it.
- PINE, bot-only save (slot 5), 9 minutes: kinds 0 (most), 2, 3 and 4 seen at point ends. The kind-4 point had an out
  call and a game won.
- PINE, court 2 (`watch four`): kind 4 held while the scoreboard was up. The plane flew on the game-won point and did
  not fly on plain points that won no game. So kind 4 counts for the plane.

## Scripts

- `scripts/b848_kinds.py`: logs the bot match's point kinds, results, calls, shot counts, and the last two recorded
  branches with their counter flags.
- `scripts/b848_plane.py`: from B847's `b847_plane.py`. Adds `watch four`, which forces a kind-4 point on court 2.

Captured outputs are in `context/b848/` (git-ignored, not in this journal).

## Not verified / not 1:1

- A natural kind 4 on a plain-call game win on court 2 was not seen. Kind 4 was forced to show that the plane accepts
  it. A natural kind 4 was seen in the bot match, on an out call, on court 10.
- The rule's credit check with body hits was read in the code, not captured.
- The N = 3 error case gives the kind to the player who erred. That is the original's own behaviour. It was seen once.
