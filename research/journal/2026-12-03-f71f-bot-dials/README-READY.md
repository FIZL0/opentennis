# F71f: skill dials and the choice at character select (human-like CPU part 6, concept K15 option A)

## Where the code is

- Branch `concept/human-bot`, commits a37ca5f1 and aeab72fe. It is NOT pushed. Someone with push rights runs `git push -u origin concept/human-bot`.
- The task branch carries only this journal.
- New: `hst_sim::bot::dials` (crates/hst-sim/src/bot/dials.rs).
- `HumanBot` wires the F71b–e parts together: eyes, hands, head and memory.
- `Bot::tick_around` takes `Around` (the opponent's position and the score). `bot_pad` fills it from the match.
- `ai_setup.rs` was not needed. The bot is seated through `bot_pad` as a pad player.

## What it adds

- Five dials:
  - read delay, in ticks;
  - read noise;
  - timing jitter, in ticks;
  - stick jitter, in degrees;
  - tactics depth (OpenCourt or NextBall);
  - memory on or off.
- Three levels:

| Level | Delay | Noise | Timing | Stick | Tactics | Memory |
|---|---|---|---|---|---|---|
| Club | 14 | 0.8 | 2.0 | 9° | OpenCourt | off |
| Pro | 4 | 0.15 | 0.3 | 2° | NextBall | on |
| Ace | 2 | 0.05 | 0 | 0° | NextBall | on |

- The bot serves itself. It tosses, then hits about 30 ticks later. It aims cross-court wide or at the T.
- After a bounce, it runs in to the earliest point it can reach. Short and sliced balls get met, not waited for on the baseline.
- `--human-cpu seat:level[:seed]` seats a bot. Seats run 1..4, in the same menu order as `--pads`. With no PadBots resource, nothing runs, so the stock match is untouched.
- Character select: on a local computer player's card, B (keyboard) or L3 (pad) cycles:
  Stock CPU → Human-like Club → Pro → Ace → Stock CPU.
- The card line shows "Human-like Pro" in place of the rank. The footer shows "B Human-like CPU".
- The level follows the computer player when cards swap.
- Online seats keep the stock CPU.
- `HST_MENU=coms-human` shows the screen.

## Try it

- `git switch concept/human-bot`, then build.
- Open character select, add a CPU, and press B (keyboard) or L3 (pad) on its card.
- Or run `hst <iso> --play --human-cpu 2:ace`.

## Balance (headless matches, points won)

- 60000 ticks, characters [6,1]:
  - Club: about 15–64 against stock.
  - Pro: about 50–50.
  - Ace: 61–47.
- Pro with OpenCourt and no memory: 31–50. So the head and memory help.
- Ace over 6 seeds per pairing:
  - [6,1]: 88–67.
  - [1,6]: 221–54.
  - [3,4]: 140–162. Ace lost this one.
- Total: 449–283 for Ace.
- "Sharpest beats stock" holds overall. It does not hold for every pairing. F71g is the balance pass.

## Tests

- hst-sim `bot_dials`: level order and word round trip.
- hst-play `human_cpu`: each level plays a match against stock. Same seed gives the same match. Flag round trip.
- hst `brain`: the cycle, the flags and the swap.
- Replay tests on concept/human-bot passed: hst-sim `replay` 4, hst-play `replay` 12.
- hst `main_menu`: 589 passed.
- Screenshots, 4:3 and wide, stock and human: `context/f71f/` and `context/notes/asks/F71f/`. They are not in this journal.

## Not verified / not 1:1

- This is an addition, not a port. Nothing here is checked against the original game.
- Balance depends on the characters. No test asserts that Ace wins.
- Ace reacts in 2 ticks with exact timing. It has no hidden information, but it is faster than a person.
- The bot never lobs. The stock CPU's wide angles beat it. Serve aim is simple.
- No tap or touch way to change the brain yet, so phones cannot reach it. The cycle only goes forward. B and L3 cannot be rebound.
- Doubles: partner choice and the opponent it watches (the one nearest the ball) are untested in play.
- With autoplay (all-CPU Pads), the bot seat may get no slot. Untested.
- One trace showed the bot's player not moving, though its stick was pushed. Cause unknown.
- Save-and-quit, then Continue: the bot restarts with the same seed but no memory of the opponent.

## Next

- The user tries it and picks a direction.
- Then F71g: the balance pass, lobs, and tap control.
