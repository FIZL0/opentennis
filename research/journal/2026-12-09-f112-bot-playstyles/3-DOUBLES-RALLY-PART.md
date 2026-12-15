# F112 round 4, part 2: doubles rally court sharing

State: PART. Switching sides (F112b) and the hand-off to the user with a shot sheet (F112c) follow.

## The bug

Round 4 user report: both bot partners chase every ball. In a rally they should share the court: one takes the ball by a clear rule, the other covers its half. This applies with a human partner too.

Part 1 (F112, `2-DOUBLES-SERVE-PART.md`) fixed the serve. This part fixes the rally.

## What's on the branch

- Code is on `concept/human-bot` only, commit `36be64f1` ("F112a Human-like computer partners in doubles share the court: one takes the ball, the other covers its half"), after merging main into it (merge `8a1032b8`).
- One conflict in `crates/hst/src/play/main_menu/roster.rs` during that merge. Both sides were kept: the F71f device arrows line and the F147 face_hidden line.
- Committed locally, NOT pushed. This slot's git hook forbids `git push`. Push from the main checkout: `git push -u origin concept/human-bot`.
- Files:
  - new `crates/hst-sim/src/bot/partner.rs`
  - `crates/hst-sim/src/bot/dials.rs` (uses it)
  - `crates/hst-sim/src/bot/mod.rs` (module line)
  - new test `crates/hst-play/tests/bot_doubles_rally.rs`
- `head.rs` was on the task line, but it needed no change.
- Try it: as in `2-DOUBLES-SERVE-PART.md`. Run `git switch concept/human-bot`, then start a doubles match with human-like CPUs.

## How the partners share the court

This is our own addition, not a port. The stock CPU's choice is only a reference.

Each partner has:

- A half, left or right. It is set from where the bot stood at the serve. The halves swap if the partner crosses more than 2 m onto its side.
- A depth, from its style and the phase of the point:
  - At the net: 4.3 m from the net. A net rusher stands at 3.8 m.
  - In a rally: inside the baseline. A net rusher stands 1.2 m in, an all-court player 0.8 m, a baseliner 0.3 m. A counterpuncher stands 0.3 m behind the baseline.
  - Serving and returning: the style's own depth, as before.
- A spot in the middle of its half, about 2.6 m across. It leans a little toward the opponent when it has the ball.

When the opponents hit the ball:

- Each bot reads the ball with its own eyes. The read is delayed and noisy.
- It models the flight of the ball (gravity and bounce). From that it works out where it and its partner would meet the ball. That is where the ball crosses its contact line, or a point in toward the net. It never goes back.
- If neither bot can get there in time, the point is the nearest hittable one. It is marked as out of time.

The call on who takes the ball:

- A bot that can get there in time beats one that can't.
- If neither can get there in time, the shorter run wins.
- If both can get there, the one that is sooner and shorter wins.
- If either run is under 2.5 m, or the two times are within 4 ticks, the shorter run wins. Otherwise the sooner one wins.
- Each ball gets a small random lean of ±0.4 m. Close balls are not always split the same way.
- There is also a lean toward the call already made. The call does not flip as the read gets firmer.

Watching the partner:

- A bot that called the ball lets it go for good when:
  - the partner is a metre nearer its point and closing on it, or
  - the partner is already set on its own point.
- A bot that left the ball takes it after all when:
  - the partner has not moved toward the ball for 8 ticks,
  - the partner stands more than 1.5 m off its point, and
  - the partner is further from the ball than this bot is.
  This is how a bot next to a person who freezes still plays the ball.
- A bot that called a ball it plainly can't reach lets it go. That is when it is not in time and more than 1.5 m off. It does not swing at air.

The bot that leaves the ball walks to its cover spot. It never presses a shot button for that ball.

## Numbers

Setup: headless doubles, 12000 ticks, characters [6, 1, 3, 2]. The bot team is players 1 and 3. The other team is stock CPUs.

Definitions:

- "Both went for": both partners pressed a shot button during the ball. Or both ran from more than 3 m away to within 1.5 m of where the ball ended.
- Spots: the median (|x|, z from the net) of the front and back partner at each opponent contact.
- Shape: side by side, or up-and-back (more than 4 m apart in depth).
- A shape is compared only with at least 10 contacts on both sides.

Stock CPU team:

- 40 balls at the team. Both ran in on 0 of them.
- Shapes: side by side 6, up-and-back 34.
- Up-and-back spots: front (2.74, 4.27), back (2.51, 11.06).
- Stock side-by-side spots: front (2.46, 4.33), back (4.75, 6.53). These come from only 6 contacts, too few to compare. That is why the 10-contact floor exists.

Before (concept before F112a, bot+bot all-court):

- 64 balls at the team, 63 hit back, both went for 14.
- Both stood up-and-back at the centre line: front (0.82, 2.85), back (0.56, 12.70).
- That is 2.40 m and 2.55 m off the stock spots.

After:

| Run | Balls at team | Hit back | Both went for | Shapes (side by side / up-and-back) | Off stock, up-and-back front / back (m) |
|---|---|---|---|---|---|
| Bot+bot all-court (seeds 21, 22) | 48 | 35 | 0 | 16 / 32 | 0.34 / 0.23 |
| Bot+bot net rusher + baseliner (23, 24) | 47 | 37 | 0 | 19 / 28 | 0.41 / 0.65 |
| Bot + idle person (25, plus a person who only serves) | 20 | 10 | 0 | 4 / 16 | 1.07 / 0.39 |

The test passes. The two partners never both go for a ball. Every compared spot is within 1.5 m of the stock spot.

## Not verified / not 1:1

- The hit-back rate fell. It was 63 of 64 before. For bot+bot it is now about 75%. The bots now let go of balls they can't reach, and some balls fall between the two of them. The stock hit-back rate was not measured in this test. Watch it in play.
- The idle-person run has only 20 balls, the test's minimum. Its front spot is 1.07 m off stock. The person stands where it was put, so only the bot's spot moves.
- Side-by-side spots are not compared. Stock rarely plays that shape.
- No person has tried this in a live match. No shots were taken in the test. The not-verified points in `2-DOUBLES-SERVE-PART.md` still stand.
- This is our addition, not a port. Nothing was compared to the original game.

## Tests run

- hst-sim `all`: 417 passed. This includes the replay and bot unit tests, and 6 new partner tests.
- hst-play `bot_doubles`, `bot_pad`, `bot_style`, `human_cpu`: 9 passed.
- New `bot_doubles_rally` passes.
- Clippy is clean on the touched files.

## Next

F112b (switching sides) and F112c (hand-off to the user) come next.
