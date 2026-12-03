# F71c: the bot's hands (human-like CPU part 3, concept K15 option A)

## Where the code is

- Branch `concept/human-bot`, commits 63eb5c20 and 28203c59, on top of 104eb604 (main merged into the concept branch).
- It is NOT pushed: this run forbids `git push`. Someone with push rights runs `git push -u origin concept/human-bot`.
- The task branch carries only this journal.
- `hst_sim::bot::hands` (crates/hst-sim/src/bot/hands.rs). `pub mod hands;` added to crates/hst-sim/src/bot/mod.rs.
- Small edit to crates/hst-sim/src/bot/eyes.rs: the splitmix64 `Seed` is now `pub(super)` and has a `spread()` (a triangle-shaped draw from -1 to 1). Hands share the generator type but get their own seed. This file was not in the task's list; the shared generator needed it.

## What it adds

- `Hands::new(seed, skill)`:
  - Timing jitter = 0.5 + 2.5 x (1 - skill) ticks: 1.75 at default skill 0.5.
  - Stick angle jitter = 2 + 13 x (1 - skill) degrees: 8.5 at default.
- `Hands::exact(seed)`: no jitter. `with_jitter` sets the sizes by hand.
- `tick(view, sight, eyes_delay, plan, pad)`:
  - `Plan { to: Spot::Read | At(x, z) | Still, shot button }`. Default: Read, topspin on ✕.
  - `Spot::Read` stands on the bot's contact line (0.6 m in front, `AHEAD`), where it reads the ball will cross. Forehand or backhand is left to the head (F71d).
- Timing:
  - `meet()` estimates the ticks until the read ball reaches the contact line.
  - If the ball reads as bouncing first, it uses the eyes' bounce guess, with pace slowed by drag (0.04 x pace²) and 83% kept through the bounce (`KEEP`).
  - Otherwise it flies on straight from the seen ball. Then it subtracts the eyes' delay.
  - It tracks the bounce on its own side itself (falling, then rising on its half), so it never uses the eyes' guess of a second bounce.
  - It presses when the estimate is at or below `SWEET` (the sim's sweet frame, 8), minus this flight's offset.
  - A read that arrives already past that presses at once (a late swing).
  - One press per coming ball.
- Jitter:
  - The press offset is drawn once per flight, when the ball starts coming.
  - The stick angle wobble is redrawn every 8 ticks (`HOLD`).
  - The stick eases off within 1 m of the spot and lets go within 0.15 m.
  - Nothing is random at contact. The hands use their own generator; the sim's RNG is untouched.
- Nothing seats the hands in a match yet (no caller). Stock CPU and replay paths are untouched.

## Measured results

- Tests: crates/hst-sim/tests/bot_hands.rs, 5 tests, no disc. Flights are flown by the sim's `Flight::step` on court 0, with bounces. Each press is graded by the sim's own contact search (`swing::search`) on the true path, using a made-up reach: contact point 0.6 m ahead, timing tables `timing([2,2,4],[2,2,4])`.
- Zero jitter, zero delay, 6 balls (3 paces, with and without spin, and a volley at the net):
  - 5 presses land on the sweet frame.
  - 1 lands two frames early, still a clean grade.
  - The test asserts every press grades clean.
- Jitter at default skill, 128 seeds:
  - Offsets run from -1 to +1 frames, mean about 0, on both sides.
  - Same seed gives the same result.
- Late read: a fast ball at a bot standing at the net, with 12-tick eyes, gives a late swing or a whiff. The same ball from the far baseline is a clean hit.
- Misreads: jitter-free hands behind skill-0 eyes, on a deep spinning ball, press anywhere from -6 to +8 frames from misreads alone.
- Stick: it pushes toward the read. With jitter it leans off the line, and the lean changes each hold.
- Without jitter, default-skill eyes (12-tick delay, error zeroed) over deep balls (landing 18 to 20 m out), the press is off by -9 to +5 frames:
  - The decision falls around the bounce, so the bot reads the pre-bounce ball late.
  - Spin changes the bounce pace beyond the fixed 83% the bot expects.
- Replay tests on concept/human-bot: hst-sim `replay` and `replay_camera` pass. hst-play: 333 tests pass. bot_eyes: 5 pass.
- Spec review: the test now grades presses against the bot's own contact line, through the contact search, instead of the sim's timing grades. The reviewer also noted the eyes.rs edit sits outside the task's file list (see above).

## How to try it

- `git switch concept/human-bot`
- `tools/check.sh -p hst-sim --test bot_hands`

## Next

- Head (F71d) picks the spot's side and the shot.
- hst-play seeds the hands per match and seat, not from the eyes' seed, so netplay peers agree.
- Serves are still the Chaser's; the hands don't handle them.
- Balance pass to tune the constants.

## Not verified / not 1:1

- New behaviour, no original to match, so no oracle or PINE check.
- Constants (`AHEAD` 0.6, `KEEP` 0.83, jitter sizes, `HOLD` 8) are guesses. They get tuned in the balance pass.
- Real characters' reach, contact point and timing tables come from the disc and were not used; the test uses a made-up reach.
- The bot's bounce-pace model ignores spin and court.
- Not run in a live match or in netplay.
- Serves are not handled by the hands: they stay the Chaser's.
