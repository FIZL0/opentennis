# F71d: the bot's head (human-like CPU part 4, concept K15 option A)

## Where the code is

- Branch `concept/human-bot`, commits 310a84e4 and 7c69ddd8 (the review fixes), on top of main merged into the concept branch (merge commit just before 310a84e4).
- It is NOT pushed: this run forbids `git push`. Someone with push rights runs `git push -u origin concept/human-bot`.
- The task branch carries only this journal and the plan.
- `hst_sim::bot::head` (crates/hst-sim/src/bot/head.rs). `pub mod head;` added to crates/hst-sim/src/bot/mod.rs.
- Small edit to crates/hst-sim/src/bot/hands.rs: `Plan` gained `aim: Option<[f32; 2]>`. When it is set, the press goes out with the stick pointing at the aim instead of the run. Default `None`, so F71c's behaviour and tests are unchanged. This file was not in the task's list; the aim needed it.
- New test file crates/hst-sim/tests/bot_head.rs.

## What it adds

- `Shot`: Topspin (✕), Slice (○), Lob (△), Drop (○, short), Smash (✕, on a high ball out of the air).
- `TacticsDepth` dial: `OpenCourt` (this ball only) or `NextBall` (default: also sets up the next ball).
- `Score { points: [mine, theirs], games, serving }` with `pressure()` from 0 to 1:
  - break point against on own serve = 1;
  - opponent game point = 0.6;
  - own game point = 0.4;
  - deuce = 0.3;
  - multiplied by 0.8 unless games ≥ 5.
- `Score::caution()` = (1 + pressure) × (1 − 0.15 × games lead), lead clamped to ±2: a lead swings freer, a deficit plays safer.
- `Habits` table, in the bot's own frame (court turned so the bot looks toward +z):
  - where the opponent goes after each kind of the bot's shot (`set_after`);
  - reply counts from lane to lane (`add_reply`, `reply`).
  - Empty by default; F71e's memory fills it.
- `Situation { me, them, sight, delay, score, habits }`.
- `Head::choose` returns `Choice { shot, target, aim, value }`. `Head::weigh` lists every candidate with its value. `Choice::plan()` gives the hands `Plan { to: Read, shot button, aim }`.
- `contact()`: where and how high the bot reads it will meet the ball.
  - If the bot reads a bounce on its own side first, it is a ground stroke at 0.9 m.
  - Otherwise it is the ballistic height at the bot's contact line, a volley.
- Candidates: each playable shot × 5 across (−0.8, −0.4, 0, +0.4, +0.8 on the singles sideline) × the shot's depths:
  - drives and smash: 10.4, 6.9, 4.4 m from the net;
  - lob: 10.4, 8.9 m;
  - drop: 2.0, 3.5 m.
- Smash only when out of the air at ≥ 2.0 m. Topspin is not picked on a low volley (< 0.6 m) or above 2 m.
- Value of a candidate:
  - Open court: how many ticks the opponent is late to the nearest point of the ball's path (net onward; for a lob, only near the bounce). It is tanh over 40 ticks. The opponent runs 0.1 m/tick, reaches 1.2 m, and runs back toward their baseline at 0.6×.
  - Minus 1.2 × (1 + pressure) × line risk: exp(−margin / spread). The spread is per shot, widened by incoming pace, low volleys and distance.
  - Plus shot fit:
    - smash gets +0.5, less with depth beyond the service line;
    - lob gets +0.3 against a net player, else −0.6; lob and drop fit use where habits say the opponent will be, not only where they stand;
    - drop is good for an opponent far back, played from inside the court;
    - drives favour depth, and −0.6 inside the service line.
  - With `NextBall`, plus 0.35 × (width 0.7 + depth 0.3 − usual reply to a lane away from the bot).
- No randomness: the pick is deterministic. Nothing seats the head in a match yet.

## Measured results

- Tests: crates/hst-sim/tests/bot_head.rs, 8 tests, no disc:
  - opponent stuck on one side (x ±3.5) → target on the other side, beyond 1 m off centre, at both depth settings, for 3 ball lines; mirrored from the other end gives the mirrored pick;
  - short high ball near the net (bot at 3 m, ball about 2.5 m up at contact) → Smash for 3 opponent spots; the same ball at waist height is not a smash;
  - opponent at the net → deep lob; opponent far behind the baseline with the bot inside → drop;
  - hand-made habit table (opponent goes to x −3 / +3 after every shot) with the opponent standing in the middle → aims to the other side; same from the other end;
  - `NextBall` vs `OpenCourt`: `NextBall` goes at least as wide; a hand-made reply table (from the left lane they always reply to the bot's far lane) makes `NextBall` stop aiming left; `OpenCourt` ignores reply habits;
  - big point (break point against at 5-5) picks a target with more margin than the calm pick;
  - hands fed the head's plan press the head's button with the stick leaning toward the target;
  - no ball coming → no choice.
- Also run on concept/human-bot, all passing: hst-sim `replay`, `replay_camera`, `bot_hands` (5), `bot_eyes` (5), bot unit tests, hst-play `bot_pad` (2).
- Spec review (a fresh subagent, given the diff and the brief only), fixed in 7c69ddd8:
  - lob and drop fit now use where habits say the opponent will be, not only where they stand;
  - `Score` does more than scale big-point caution: `Score::caution()` as above, tested;
  - contact timing is commented (the eyes' bounce ticks already count from now; the out-of-the-air path subtracts the delay);
  - the hands test now also runs from the +z end with the camera flipped, checking the stick's screen direction on both axes.
  - Noted, not changed: the hands.rs and bot/mod.rs edits are outside the task's file list (needed to feed the aim). Drop and slice share ○, smash and topspin share ✕; whether the game plays a drop from a short stick on ○ is not verified (see below).
- Review line: `review: fixed habit-aware shot fit, score lead term, +z-end aim test`.

## How to try it

- `git switch concept/human-bot`
- `tools/check.sh -p hst-sim --test bot_head`

## Next

- F71e: memory fills the `Habits` table.
- F71f: seats eyes, head and hands in a match with skill dials (the head's depth dial is set there). Its playable round should check how a human's stick at the press turns into where the ball lands.
- Serves are still the Chaser's.
- Balance pass tunes the weights.

## Not verified / not 1:1

- New behaviour, no original to match, so no oracle or PINE check.
- How a human's stick at the press turns into where the ball lands was not checked. `aim` maps the target to the stick as: across = x over the singles sideline, along = depth from the middle of their half. It might not land where the head means. F71f's playable round should check it in a match.
- All weights, paces, spreads, run speed and heights are guesses for the balance pass.
- Singles only: targets use the singles sideline. Doubles partners are not considered.
- Forehand/backhand side is not chosen (`Spot::Read`). Characters' reach and handedness are not used.
- Drop and slice share ○, and smash and topspin share ✕. Whether the game plays a drop from a short stick on ○ is not verified.
- Not run in a live match or in netplay.
