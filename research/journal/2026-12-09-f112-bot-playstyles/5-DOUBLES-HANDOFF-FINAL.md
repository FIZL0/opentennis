# F112c: human-like CPU doubles, hand-off to the user

Date: 2026-12-14. State: READY. The user's verdict is next.

## The ask

Round 5 of F112, the hand-off. The human-like CPU in doubles now has four parts:

- F112a: court sharing (side-by-side or up-and-back, one ball for the team).
- F112b: lob switch (a partner crosses to cover a lob over the net player, then goes back).
- F117: run back for lobs over the head of a net player.
- F112c (this round): headless tests re-run, a shot sheet, and the ask to the user.

Concept branch: `concept/human-bot`. No code was added in this round. Only this journal.

## What's on the branch

- Local commits `910f8a4f` and `1458114d` are NOT pushed yet. F112b asked the user to push from the main checkout: `git push -u origin concept/human-bot`.
- The code is the same as F112b's round. The numbers below match F112b's exactly (same seeds, deterministic).
- Try it: `git switch concept/human-bot`, build, then run one of the commands in "How to try it".

## Headless doubles tests

All passed on `concept/human-bot`, release build, 2026-12-14.

Table 1. Serve formation (`bot_doubles`, 9000 ticks, characters 6, 1, 3, 2). Stock served 14 times. Median spots (server, server's partner, receiver, receiver's partner) as |x| and z in metres stock: (2.73, -12.25), (2.74, -3.2), (3.0, 12.25), (2.74, 5.2).

| Setup | Serves | Off stock (m): server / partner / receiver / partner | Wrong formation |
|---|---|---|---|
| Bot + bot, all-court | 13 | 0.27 / 0.00 / 0.46 / 0.00 | 0 |
| Bot + bot, net + base | 14 | 0.27 / 0.00 / 0.73 / 0.00 | 0 |
| Bot + idle person | 40 | 0.27 / 0.00 / 0.87 / 0.00 | 0 |

In the all-court run the partner never moved during the serve (0.00 m).

Table 2. Rally court sharing (`bot_doubles_rally`).

| Setup | Balls at team | Hit back | Both went for the same ball | Side-by-side vs up-and-back | Off stock (m): front / back |
|---|---|---|---|---|---|
| Stock | 40 | n/a | 0 | 6 / 34 | n/a |
| Bot + bot, all-court | 39 | 27 (69%) | 0 | 4 / 35 | 0.30 / 0.26 |
| Bot + bot, net + base | 52 | 41 (79%) | 0 | 21 / 31 | 0.93 / 0.71 |
| Bot + idle person | 20 | 10 (50%) | 0 | 4 / 16 | 1.07 / 0.39 |

Table 3. Lob switch (`bot_doubles_switch`). The opponents are test-only lobbers. They lob over the net player.

| Setup | Balls | Lobs | Back partner took | Crossed | Net player chased | Back on own halves within 3 shots (after 1 / 2 / 3) | Point over on first shot |
|---|---|---|---|---|---|---|---|
| Net + base | 26 | 22 | 6 | 3 | 0 | 2 (2 / 0 / 0) | 20 |
| Net + all-court | 29 | 24 | 10 | 6 | 0 | 7 (3 / 2 / 2) | 17 |
| Baseliner + idle person | n/a | 15 | 0 | 0 | n/a | n/a | n/a |

- The baseliner + idle person row: deep return lobs are out of reach, so they are lost (F149).
- Against stock opponents, pulled wide: 4 balls were met past the singles sideline. The partner's median |x| was 0.61 m on those, and 2.52 m otherwise.

Other tests:

- `bot_pad`: 2 passed. Same match every run. It plays through its pad.
- `bot_style`: 3 passed, 1 ignored. The net bot played back 7 of 7 lobs over its head.
- `human_cpu`: 4 passed.

## Shot sheet

- Two all-CPU doubles matches, same court (3, the western court), weather seed 1234, 960x540 window, no HUD. A frame every 0.5 s for 50 s.
- Stock: `--pads -,-,-,-`.
- Human-like: `--human-cpu 1:pro:net,3:pro:base,2:pro:net,4:pro:all`.
- Rows: serve formation, return of serve, rally, lob over the near team, the same lob a second later.
- Sheet: `context/f112c/sheet.jpg` (git-ignored, not in git). It was attached to the ask.
- The frames show the same kind of moment, not the same instant. The two matches play different points.

What it shows:

- The formations match stock. The human-like team has no COM tags in the sheet because the HUD faded later.
- In the rally, the human-like near team stands side by side at the service line.
- The human-like lob lands in the near baseline corner, behind both players. Nobody turns back for it, so the point is lost. This is the F149 case.
- The stock lob is short, and the back player takes it.
- No lob switch (a partner crossing) happened in either 50 s run. The switch is only seen in the headless test.

## How to try it

- Opponents: `hst <iso> --play --human-cpu 2:pro:net,4:pro:base`.
- Your partner in doubles: `hst <iso> --play --human-cpu 3:pro:all`.
- Or in character select: add a CPU, then press L3 (or B) on its card to make it Human-like.
- Built binary of the concept branch: `context/f112c/hst-concept`.

## Asked the user

Play doubles with the human-like CPU as your partner, and as both opponents. Then say: keep, change or drop.

## Not verified / not 1:1

- This is our addition, not a port. Nothing was compared to the original game.
- No person has played it yet. That is the ask.
- The shot sheet frames are matched by kind, not by the same rally. No lob switch was caught on screen in the live matches.
- Deep lobs over a human-like team at the net still win the point (F149, open).
- Bot + person runs never saw the bot cross. That rule is unit-tested only.
- Lob numbers come from a test-only lobber. Stock CPUs rarely lob over a net player.

## Next

The user's verdict:

- Keep: merge `concept/human-bot` into main as a normal task.
- Change: a new concept round.
- Drop.

## Verdict (2026-12-22)

Keep. The ask went 3 days unanswered and the runner took the recommended answer. It can be asked again with
`agent-runner plan undo-taken F112c`.

The merge of `concept/human-bot` into main is F150. Note that the branch's last two commits were still local, not
pushed, when this was written. F149 (deep return lobs over the net partner) is still open on
`concept/human-bot-f149`. F150 brings it in if it is settled by then.

## Not verified / not 1:1 (this session)

- No person played it: the verdict was taken by the runner after no answer, not given after play.
- No new tests or shots this session. The numbers and the sheet above are from 2026-12-14.
