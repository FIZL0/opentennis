# B848 — Aloha Beach plane: the fourth named-point kind (spec and port done)

This session read the decompile and wrote `SPEC.md` (clean-room spec phase). A later session ported it from the spec,
with the decompile locked. The port phase is done (see *Port phase* below).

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
- No test replays a PINE recording: the capture log has no winner or hitter per point, so the table is built from its rows by hand.
- Our app was not run to a natural kind-4 game win on court 2 (rare: needs a counter as the winning shot); the wiring was checked by reading and by the tests.
- The spec says a one-shot point gets kind 1 whatever the call, but the capture shows kind 0 on 8 first-serve faults (no winner). Those never reach the plane (it acts only on a decided game win with a plain call), so ours was left following the spec.

## Port phase

- New module `crates/hst-play/src/play/npcs/point_kind.rs`: the scoreboard's point kind (0 none, 1 service ace, 2 return winner, 3 smash, 4 counter) from the shot count, net-cord call, server, winning team, the player a ball struck, and the last two recorded shots (hitter, branch, counter flag). Counter wins over smash; a side whose player was struck earns nothing.
- `Finish` (hst-play `popups.rs`) now also keeps the shot before's hitter and counter flag, and exposes `record()`; `new_point` clears the counter flags, as the scoreboard clears its record at each point's set-up.
- `match_news` (hst-play `npcs.rs`) sets `Near::named` to "point kind is not 0", replacing the old approximation (last hitter's team won with 1–2 shots or a smash). So the court 2 plane and court 1 landing mark now also act after a game won on a counter (kind 4), and on the error cases of kinds 1–3.
- Tests: unit table in `point_kind.rs` built from the capture rows in context/b848/run1 (the kind-4 point: 4 shots, out call, latest a plain volley, the shot before a ground counter; the 3-shot out call giving kind 2; smashes at 5–13 shots), plus body-hit credit and net cord. The plane's named check itself was already pinned by hst-sim `tests/npc.rs` `beach_plane_flies_over` (an unnamed point leaves it home).
- Checked by hand: every point-end row of context/b848/run1/kinds.txt is consistent with the rule (rows lack winner/hitter, so it is not a replay).
