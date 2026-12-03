# F71a: the pad bot's virtual pad (human-like CPU part 1, concept K15 option A)

## Where the code is

- Branch `concept/human-bot`, commit dcb62c6f, made from main 297834b4. It is NOT pushed: this run's git hook refuses `git push` ("run done pushes your task branch; the runner pushes the merge").
- The ref lives in the shared repo, so `git switch concept/human-bot` works from any checkout.
- Someone with push rights needs to run `git push -u origin concept/human-bot`.
- The task branch carries only this journal.

## What it adds

- `hst_sim::bot` (crates/hst-sim/src/bot/mod.rs, no Bevy):
  - `View`: what a pad bot sees each tick. Tick, moment (Serve / Rally / Between), whether it serves, its player's position, the ball's position and per-tick motion, and whether the camera is flipped.
  - `Bot` trait: `tick(&View, &mut VirtualPad)`.
  - `Chaser`: the trivial test bot. On its own half it walks toward the ball. While the ball is over the net it lines up on the ball's x. It presses ✕ (topspin) when the ball is coming at it within 3 m. It serves with ✕ presses 30 ticks apart (toss, then hit).
- `hst_sim::bot::pad` (crates/hst-sim/src/bot/pad.rs):
  - `VirtualPad` holds left-stick bytes and buttons and sends one wire pad (`replay::Pad`) per tick.
  - A press lasts one tick and is refused if the button was down the tick before, so the bot must let go first, like a thumb.
  - `run(dir, flipped)` turns a court direction into stick bytes through the screen flip.
- hst-play `play/bot_pad.rs`:
  - `PadBots` resource maps seat to bot and pad.
  - `drive` system runs in FixedPreUpdate, after the frame's device reads and before the tick's input source. It builds each bot's View from the match and writes the pad it sent into `Pads::slots[seat]`, decoded with its press latched.
  - It marks the seat human, so `tick_input`/`control` play it exactly like a person's pad.
  - Nothing in it sets player or ball state.
  - With no `PadBots` resource nothing runs, so stock matches and replay tests are unchanged. All 399 hst-play tests pass on the branch.
  - `play.rs` gets only `pub mod bot_pad;` and `app.add_plugins(bot_pad::plugin);`.
- `HST_PAD_BOT=2` (seat numbers 1..4, comma-separated) puts the Chaser in those seats of a real game. This is the try-it switch the concept rules ask for.
- `bot_pad::headless(iso, chars, bot, ticks)`: a headless singles match, 1P the stock CPU and 2P a pad bot.
- Test: crates/hst-play/tests/bot_pad.rs (about 1.3 s with the disc). It checks that the bot moved its player by stick, that its presses struck the ball, that points were played, and that two runs give the same match.

## Measured results

- 3000 ticks: the bot moved on 593 ticks, made 44 presses, struck the ball 5 times, and the stock CPU won game 1.
- 8000 ticks: the bot struck the ball 20 times and lost 0-3 in games.

## How to try it

- `git switch concept/human-bot`, then `HST_PAD_BOT=2 hst <iso> --play` (2P is the test bot, 1P is you).
- Or `tools/check.sh -p hst-play bot_pad`.

## Next (F71's other parts)

- Eyes: what it perceives, reaction delay.
- Hands: timed presses, aim with the stick.
- Head: shot choice.
- Memory layer.
- Select and dials in the menu.
- A headless balance pass.

## Not verified / not 1:1

- Nothing gameplay-exact was ported. The bot is new behaviour, so there is no oracle or PINE check. The stock CPU and replay paths are untouched, which the existing tests cover.
- Not tried live in the game window or against PCSX2. Only the headless test was run. The `HST_PAD_BOT` switch is untested in a windowed run.
- The Chaser is deliberately weak (it lost every game). It only proves the input path.
- The pad bot is fed from local seats only. A `Replay` input source or netplay ignores it.
