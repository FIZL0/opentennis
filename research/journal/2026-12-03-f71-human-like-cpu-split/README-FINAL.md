# F71 — Human-like CPU opponent: split into parts (round 1)

Task: build the option the user approved on concept K15's page: option A "Human-model bot", plus a memory layer.

Option A as the page describes it:

- Eyes: sees the ball after a ~12-tick delay. Landing estimate, with error growing with ball speed, spin and
  how off-balance it is. Sharpens as the ball flies.
- Head: utility scoring of shot and target from the score, the positions and the opponent's habits.
- Hands: stick and button timing with jitter. A late read means a late swing.
- Skill: a few dials (read delay, read noise, timing jitter, tactics depth). "Better than stock" means sharper
  eyes and a smarter head, never cheating.
- Approved add-on, memory: during the match it learns where the opponent positions after each kind of shot, and
  where they hit from each spot (serve targets, cross-court vs line, net rushes). It moves early toward the likely
  next ball, so it can be wrong-footed.
- Experimental, concept/human-bot only, aimed at v2. Stock CPU and replay tests stay exact.

## What this round did

No code. Per the run's note ("split into parts first"), this round only filed the plan.

Seven subtasks, chained with `after:` because they all build on one branch, `concept/human-bot` (created by the
first part):

- F71a: virtual pad. The bot drives its player only through the same pad input a human seat uses. Bot logic goes
  in a new Bevy-free `hst-sim` bot module. `hst-play` feeds it what it sees and applies its pad. A trivial test
  bot runs in a headless match.
- F71b: eyes.
- F71c: hands.
- F71d: head.
- F71e: memory.
- F71f: skill dials and a "Human-like CPU" choice at character select. First playable round: ends blocked,
  waiting on the user to try it.
- F71g: headless balance pass against the stock CPU. Ends blocked, for the user to play it.

Design rules written into the parts:

- The bot's noise comes from its own per-match seeded generator, never the sim's RNG. This keeps netplay in sync
  and stock matches exact.
- The bot never sets player or ball state directly.

Why parts a–e end done rather than blocked: they give the user nothing to try on their own. The rounds a person
can play (f, g) end blocked, waiting on the user.

Where option A's text came from: the concept page's artifact needs a login to read, so the text was taken from the
concept session's own copy of the page.

## Not verified / not 1:1

- None in this round (no code).
- The new bot is an addition, not a port of the original's AI, so it has no original to match.
- The stock CPU is untouched.
