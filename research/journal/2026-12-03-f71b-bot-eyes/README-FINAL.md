# F71b: the bot's eyes (human-like CPU part 2, concept K15 option A)

## Where the code is

- Branch `concept/human-bot`, commits 80f6e171 and bf4d1218, on top of F71a's dcb62c6f with main merged in.
- It is NOT pushed: this run's git hook refuses `git push`. Someone with push rights runs `git push -u origin concept/human-bot`.
- The task branch carries only this journal.
- `hst_sim::bot::eyes` (crates/hst-sim/src/bot/eyes.rs, no Bevy). `pub mod eyes;` added to crates/hst-sim/src/bot/mod.rs.

## What it adds

- `Eyes::new(seed, skill)`: skill 0..1, default `Eyes::SKILL` = 0.5.
  - Read delay = round(20 - 16 x skill) ticks: 12 at default, 4 at best, 20 at worst.
  - Base error = 0.2 + 1.2 x (1 - skill) m: 0.8 m at default.
- `look(&View) -> Option<Sight>`:
  - None for the first `delay` ticks.
  - After that: the ball and its per-tick motion as they were `delay` ticks ago, plus a `Bounce` guess (x, z, ticks from now, and the error size this tick).
- The guess flies the seen ball on with the acceleration measured between its last two seen samples, until it reaches ground height. For a hit or bounce just made, it uses gravity and drag of a flat ball.
- Error direction: one per flight, from the eyes' own splitmix64 generator (seeded by the caller). It leans toward small misses with occasional big ones.
- Error size = base x (1 + speed / 0.25 m/tick + curve / 0.002 + off-balance).
  - Curve = measured acceleration beyond what gravity and drag do to a flat ball, so it shows spin.
  - Off-balance = the bot's running speed over 0.1 m/tick, plus its change of run in a tick over 0.02 m/tick, capped at 1.
  - The size is scaled by min(1, ticks from the seen ball to its bounce / 40), so it shrinks to nothing as the ball nears.
- The sim's RNG is never touched. Same seed and same view give the same guesses.
- Nothing in the game uses the eyes yet. The Chaser still reads the true View.

## Measured results

- Test: crates/hst-sim/tests/bot_eyes.rs, 5 tests, no disc, instant. Flights are flown with the sim's own ball flight (`Ball::fly`, default params).
- Mean miss over 64 seeds, default skill, 0.35 m/tick (21 m/s) ball, by ticks before the bot's last sight of it in the air:
  - 30 ticks out: 0.81 m
  - 20 ticks out: 0.42 m
  - 10 ticks out: 0.20 m
  - 0 ticks out: 0.02 m
- At 20 ticks out:
  - slow, 0.2 m/tick: 0.31 m
  - fast, 0.45 m/tick: 0.55 m
  - slow with spin 6: 0.46 m
  - slow while running 6 m/s: 0.51 m
- Tests check: seen after 12 ticks and exactly the ball from 12 ticks earlier; the guess converges (last guess under 0.1 m for 32 seeds, error shrinks every tick over the last 20, watched past the bounce); error widens with speed, spin, running and side-to-side shuffling; same seed gives same guesses, another seed differs.
- Spec review found three things, all fixed:
  - Spin term counted drag as curve. Now a flat ball's drag is subtracted.
  - Off-balance was only running speed. Change of run now counts too.
  - The convergence test passed by construction. Error now sharpens with the seen ball's distance to its bounce, and the test runs past the bounce.

## How to try it

- `git switch concept/human-bot`
- `tools/check.sh -p hst-sim --test bot_eyes`

## Next

- Hands (timed presses, aim) should drive from `Sight` instead of the true View.
- hst-play must seed each bot's eyes per match (e.g. from the match seed and the seat) so netplay peers agree. No caller yet.
- Skill dial in the menu.
- Headless balance pass to tune the constants.

## Not verified / not 1:1

- New behaviour, no original to match, so no oracle or PINE check. Stock CPU and replay paths are untouched.
- Constants (delay 12, error sizes, 40-tick sharpening) are guesses picked to feel human. They get tuned in the balance pass.
- The guess uses a constant-acceleration flight, not the sim's exact drag/Magnus path. Part of the miss is model error, which also goes to about 0 near the bounce.
- Not tried in a running match or in netplay.
- After the real bounce the bot still sees the pre-bounce ball for `delay` ticks. This is deliberate: it is the read delay.
- Bounces off the net or a wall are not foreseen.
