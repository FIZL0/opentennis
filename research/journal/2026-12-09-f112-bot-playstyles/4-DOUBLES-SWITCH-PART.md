# F112 round 4, part 3: doubles side switching

State: PART. The hand-off to the user with a shot sheet (F112c) follows.

## The ask

A lob over the net player, or a partner pulled wide, sends the other partner across to cover. After the point's shots, they reset to their own halves. The same rules apply to a bot teammate of a human. Keep the human feel.

## What's on the branch

- Code is on `concept/human-bot` only, commits `910f8a4f` and `1458114d`, on top of F117's `7af985bd`. Main was merged in first, with no conflicts.
- Committed locally, NOT pushed. Slots can't push. Push from the main checkout: `git push -u origin concept/human-bot`.
- Files:
  - new `crates/hst-sim/src/bot/switch.rs`
  - `crates/hst-sim/src/bot/dials.rs` (uses it for the cover spot, and ticks it after the call)
  - `crates/hst-sim/src/bot/mod.rs` (module line)
  - `crates/hst-sim/src/bot/partner.rs`, with two changes:
    - The half moved out of Share into Switch. F112a's swap-on-cross rule stays there.
    - The reach model now lets a player run back, 8 ticks slower for the turn, to meet a ball coming down behind its contact line. Before this, a lob that bounced deep was never "in time" for anybody, so the back partner let reachable lobs drop.
  - new test `crates/hst-play/tests/bot_doubles_switch.rs`
- Try it: `git switch concept/human-bot`, then start doubles with human-like CPUs. Lob over their net player.

## How switching works

This is our own addition, not a port.

- Each partner has its own half, from where it stood at the serve. It also has the half it covers now.
- A bot that takes a ball met more than 1.2 m over the centre line, on the other half, takes that half at once. It knows its own intent.
- The other partner sees its partner's ball more than 1.2 m onto its own half. It goes to the half its partner left only after it has seen the partner moving across for 6 ticks. This is late, as a person notices. A partner that stands still is not followed.
- At most one switch per ball. A call that changes as the read firms up does not swing back.
- A partner that comes more than 2 m onto its half, and keeps coming, has taken it. This is F112a's old rule. It now applies only while the partner is moving that way.
- Going back: once the team has hit one shot since the switch, and the ball is going away, both go back to their own halves. A lost sight of the ball does not count as a shot.
- Beside a person: after going back, the bot watches the partner for 90 ticks. A partner still on its half then, and not heading back, keeps that half. The bot keeps the other one from then on. It does not walk into a person who didn't switch back.
- Pulled wide: a partner whose ball is met more than 4.115 m out, past the singles sideline, on its own half, makes the other partner step 1.8 m in. That step is from the middle of its half toward the centre line. It holds until the wide partner is back within about 3.6 m of the centre, with the ball going away.
- The net player whose call is "yours" never chases back for the lob. It goes to its switched cover spot, at its net depth.

## Numbers

Setup: headless doubles, 12000 ticks each, characters [6, 1, 3, 2]. The bot team is players 1 and 3.

The opponents are a test-only "lobber". It is a human-like bot. On each rally shot, when the nearer opponent is within 6 m of the net, it lobs over that player. The stock CPUs almost never do this. In 12 stock runs they lobbed over the net player 31 times, and only 1 lob crossed.

A lob over the net player means: the team is more than 4 m apart up-and-back, the ball passes the front player above 2.8 m, and it bounces in or is met in the air.

After (seeds 31/32 net rusher + baseliner, seeds 33/34 net rusher + all-court):

| Run | Balls at team | Lobs over net player | Back partner took | Crossed to take | Net player chased | Back on own halves within 3 shots |
|---|---|---|---|---|---|---|
| Net + baseliner | 26 | 22 | 6 | 3 | 0 | Of the 3 crossed: 1 (after 1 shot). 2 points ended first. |
| Net + all-court | 29 | 24 | 10 | 6 | 0 | Of the 6 crossed: 3 (after 1, 3, 3 shots). 3 points ended first. |

In every crossed lob, the net player went over to the other half too. None stayed switched past 3 shots.

Before, same test on F112a's code (no switch, no run back):

- Net + baseliner: 30 lobs. Back partner took 13. Crossed 11.
- Net + all-court: 24 lobs. 8 took. 8 crossed.
- Net player chased 0.
- Back on own halves: 0 of 19. The back partner stayed on the net player's half, so both were on one half and the other was open. The test fails.
- There were more crossings before because once over, the bot stayed there, and the lobber kept lobbing that side.

Switching off, with the run-back change only: 30 + 25 lobs, 19 crossed, 0 back on halves. The test fails.

Pulled wide, against stock opponents (seeds 35/36, net + baseliner):

- 4 balls were met past the singles sideline.
- At those contacts, the other partner's median |x| was 0.61 m from the centre line. At the other contacts it was 2.52 m.
- Before (F112a): 1 such ball, with the partner at 2.84 m.

Bot beside a person (seed 37, baseliner plus a person who only serves):

- 15 lobs over the person at the net. All were return-of-serve lobs that bounced high on the person's half, about 8.4 m from the net. The bot stood at the baseline, about 5.5 m across.
- The bot's run model (0.072 m per tick, the game's run pace; contact after the bounce at most 1.4 m high) puts these out of reach. So it lets them go, as F112a does for air it can't reach.
- Took 0 of them. Filed as F149.

## Not verified / not 1:1

- This is our addition, not a port. Nothing was compared to the original game.
- No person has played it. There is no live match and no screenshots.
- The lobs come from a test-only lobber. The stock CPUs rarely lob over a net player, so the stock-opponent numbers are thin.
- Deep, high-bouncing lobs (most return-of-serve lobs over the net partner) stay out of reach and win the point. Follow-up F149.
- Only 9 crossed lobs over 2 runs. 5 of them ended the point before the reset could be seen. The reset within 3 shots was seen 4 times.
- The bot + person run never had the bot cross. So the "person stays over, bot keeps the other half" rule is only unit-tested.
- Pulled wide: 4 balls.
- The run-back change in `partner.rs` changes F112a's calls for all balls. `bot_doubles_rally` still passes, but its hit-back rate was not re-measured.

## Tests run

- hst-sim, all: 424 passed, including 4 new switch unit tests.
- hst-play `bot_doubles`, `bot_doubles_rally`, `bot_doubles_switch`, `bot_pad`, `bot_style`, `human_cpu`: 12 passed.
- Clippy is clean on the touched files.
- Spec review found these problems, all fixed or filed:
  - STAYED was too short (45 ticks, now 90), and it did not wait while the partner headed back.
  - A possible double switch on one ball. Now at most one switch per ball.
  - A lost sight of the ball counted as a team shot. Fixed.
  - The test passed with no reset seen. It now requires one.
  - There was no bot + person run. Added.
  - Follow-up F149 filed.

## Next

F112c, the hand-off to the user with a shot sheet.
