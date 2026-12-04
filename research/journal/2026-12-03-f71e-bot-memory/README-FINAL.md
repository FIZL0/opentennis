# F71e: the bot's memory (human-like CPU part 5, concept K15 option A add-on)

## Where the code is

- Branch `concept/human-bot`, commits 35af0c36 and 62b94aac (the review fixes), on top of main merged into the concept branch.
- It is NOT pushed: this run forbids `git push`. Someone with push rights runs `git push -u origin concept/human-bot`.
- The task branch carries only this journal and the plan.
- New: `hst_sim::bot::memory` (crates/hst-sim/src/bot/memory.rs). `pub mod memory;` added to crates/hst-sim/src/bot/mod.rs.
- New test file crates/hst-sim/tests/bot_memory.rs.

## What it adds

- `Memory`: one per bot per match. It starts empty and forgets nothing within a match. It keeps plain counts and averages. Between points and new points do not wipe the tables.
- `watch(view, them)`: each tick it learns from the visible ball and the opponent's position, never their pad.
  - Hits: detected as the ball's direction along the court flipping. |vz| < 0.01 m/tick counts as no direction.
  - Bounces: on the bot's half (falling, then rising).
  - The opponent's serve: a Serve moment with the bot not serving, then the first ball toward the bot.
- Counts:
  - Where the opponent stands when each kind of the bot's shot reaches them. This fills the head's `Habits::set_after` with the running mean.
  - From each of the opponent's 3 lanes, where their rally ball lands on the bot's half. This fills `Habits::add_reply` and keeps the mean spot.
  - From each serve side, where the serve lands.
  - Net rushes: the share of the opponent's rally hits after a bot shot, played from inside their service line. Read with `net_rushes()`.
- A volleyed reply counts where it was headed (projected to the bot's baseline), not where the bot met it.
- `played(shot)`: tells the memory which shot the bot's next hit is (the head's pick).
- Everything is stored in the bot's frame, so changing ends keeps it.
- `habits()`: goes to the head's `Situation`.
- `lean(view, them, sight)`: while the bot's eyes show its ball going to the opponent, it projects the lane they will hit from (ball x at the opponent's current depth) and returns `Lean { at, sure }`.
  - x = usual reply x × sure.
  - sure = n / (n + TRUST), TRUST = 2, so half-trust after 2 seen.
  - depth = the bot's own.
- On the opponent's serve, the same from the serve-side stats.
- `None` with nothing seen.
- The seat hands it to the hands as `Spot::At(lean.at)`.

## Measured results

- Tests: crates/hst-sim/tests/bot_memory.rs, 7 tests, no disc:
  - starts empty;
  - after 6 cross-court returns from the opponent's right, it leans to x < −2 with sure > 0.7, and the hands push the stick that way;
  - the usual cross-court ball at 0.5 m/tick is reachable from the lean; a down-the-line ball is not, while an empty-memory bot in the middle reaches it (geometric check: run 0.1 m/tick, reach 1.2 m, 12-tick eye delay, via `hands::meet`);
  - the lean grows with balls seen; a habit broken half the time leans < 0.3 m;
  - kept across points and changing ends;
  - a serve-side habit leans wide;
  - after topspin, a net rush is learnt and the head aims a drive away from it;
  - a volleyed reply is counted where it was headed.
- Also on concept/human-bot, all hst-sim tests pass (376, including `replay` and `replay_camera`), and hst-play `bot_pad` (2) passes.
- Spec review (a fresh subagent, given the diff and the brief only), fixed in 62b94aac:
  - the explicit net-rush count and the volley placement.
- Noted, not changed:
  - Nothing calls `watch`, `lean` or `played` yet. Seating eyes, head, hands and memory in a match is F71f.
  - Serve habits feed only the lean, not the head. The head does not pick return-of-serve targets; serves are still the Chaser's.
  - The lean uses the opponent's current depth to pick their lane.
  - Test extras (the trust curve, change of ends) are kept, since they test "forgets nothing" and the frame.

## How to try it

- `git switch concept/human-bot`
- `tools/check.sh -p hst-sim --test bot_memory`

## Next

- F71f: seats it. It calls `watch` every tick, calls `played` when the head picks, and uses `lean` when no coming ball is seen.
- Balance pass: tunes TRUST.

## Not verified / not 1:1

- This is an addition, not a port, so there is no original to match against.
- Not verified in a real match: the memory is not seated yet (F71f), so how it plays against a person is untried.
- Hit and bounce detection is checked on synthetic flights only, not on recorded match views. Net cords, lets and out balls are not exercised.
- The catch-out is shown geometrically, not with the bot running.
