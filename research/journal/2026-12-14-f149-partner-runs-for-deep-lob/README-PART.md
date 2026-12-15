# F149 — doubles bot partner runs for a high, deep lob over the net partner

## Status

Not done. Two rally-count checks still miss their thresholds, so the task is blocked. Whose move it is: the human (see "Unblocks" below).

## Where the code is

- The human-like bot lives on the concept branch `concept/human-bot`, not on main.
- That branch is checked out in runner slot s1 (F112c), so the work went onto a new local branch `concept/human-bot-f149`.
- Commit: `9972c0e7`, made from `concept/human-bot` at `1458114d`.
- It is not pushed.
- Someone has to merge it into `concept/human-bot` by hand.
- Nothing from this task is on `task/F149` except this journal.

## Why the lobs dropped (cause found)

- The partner module's flight guess for the coming ball had no air drag. So it overshot the bounce.
- It also stopped at 3 m behind the baseline. The bot's own bounce model puts a high lob's fall to hitting height near z ≈ 16.
- A bot that judges a ball out of reach ("hopeless") goes home and stands still.
- Early reads gave the ball to the net partner, who just stood there.

## What changed (concept/human-bot-f149)

- `partner.rs`: the flight guess now fits one steady pull to where the eyes think the ball will bounce. The pull is clamped to at most 0.006 m/tick² off a plain fall. After the bounce it falls with plain gravity.
- `partner.rs`: it follows the ball up to 5 m behind the baseline (was 3).
- `partner.rs`: the bot remembers whether the ball has already bounced on its half.
- `partner.rs`: bounced balls count as hittable up to 2.2 m (was 1.4). The game lets players hit bounced balls at about 1.3 to 2.6 m.
- `partner.rs`: a ball that goes over one partner's head out of the air (too high to volley) belongs to the other partner, if the other can get there in time.
- `switch.rs`: a bot takes the other half only after it has called and gone for a ball there for 6 ticks in a row. The new constant is `SURE`. Before, one tick was enough. A first rough read of a return of serve could flip the net player's half for one tick.
- `bot_doubles_switch` test: new F149 checks.
  - Beside an idle person, the bot takes at least 2/3 of the lobs over the person.
  - The back partner takes at least half of the returns of serve lobbed over the net player.
  - Between two bots, the net player chases at most 1 in 5 lobs, and never both partners at once.
  - The go-back checks apply only between two bots. They skip a lob that another lob over the net player follows before the pair is back.

## Numbers (bot_doubles_switch, seeds as in the test)

Before:
- net + base: 22 lobs, back took 6.
- net + all-court: 24 lobs, took 10.
- base + idle person: 15 lobs, took 0 (all dropped).

After (last run):
- net + base: 34 lobs, back took 28, net player chased 5.
- net + all-court: 49 lobs, took 42, net player chased 6.
- base + idle person: 29 lobs, took 26.
- Returns of serve lobbed over the net player: back took 3 of 4, 2 of 3, and 3 of 4.

## Still failing (why this is -PART and the task is blocked)

- `bot_doubles_rally` at its default seeds: "bot+idle person: too few rally balls at the team: 19" (needs 20).
- `bot_doubles_switch`: stock opponents "too few balls met wide: 2" (needs 3).
- Both are count thresholds on chaotic runs. Any change to the bot reshuffles every rally.
- A seed sweep of `bot_doubles_rally` (6 seed offsets) showed the old `concept/human-bot` code also failing 3 of 6. Failures: an idle run with 16 balls at one offset, and a "both went for" ball at two others.
- The new code fails at a similar rate: 4 of 8 at first, before the `switch.rs` `SURE` fix. The last sweep was not recounted after that fix.

### Unblocks

A decision on these checks. Either:
- run them over several seeds and assert on totals, or
- lower the thresholds, or
- ask for more tuning.

## Also seen

- In a seed sweep, the net player in one rally ran back for a lob while the back partner also crossed for it. That is a real double chase. It was not looked into further.

## Not verified / not 1:1

- All of this is our addition (the human-like bot), not a port. Nothing was compared with the original game.
- No live play. Only headless test runs, against a test-only lobbing bot and an idle stand-in for a person.
- The bot's bounce model (keeps 0.83 forward, 0.7 up) differs from the game's high-lob bounce (about 0.61 forward, 0.84 up). This was left as is.
- The go-back-to-own-half check does not apply beside an idle person. A person who never covers gets every lob, so the bot can't get back before the next one.
