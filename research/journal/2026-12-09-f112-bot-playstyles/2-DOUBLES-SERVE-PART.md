# F112 round 4, part 1: doubles formation and serve ownership

State: PART. Rally court sharing (F112a), switching sides (F112b) and the hand-off to the user with a shot sheet (F112c) follow.

## The bug

The user played doubles on 2026-12-15. Bug report: `~/.local/share/hst/bug-reports/bug-report-20261215-020600.zip`.

- Both bot partners chased every ball. That included serves meant for the other side's partner.
- The human's bot teammate got ready to receive when the human was the one receiving.

Two causes:

1. Round 3 had no idea of a partner. Every non-server took the "returning" phase and walked to a return spot during the serve.
2. With no read on the ball, the bot's fallback plan still carried topspin as its button. So its hands swung at any ball that came near, the partner's too.

## Split

The task was split in four:

- F112 (this part): formation, and only the receiver plays the serve.
- F112a: rally court sharing. One partner takes the ball, the other covers its half. This is about human feel.
- F112b: switching sides on a lob over the net player, or when a partner is pulled wide.
- F112c: all doubles numbers together, plus a side-by-side shot sheet (stock vs human-like doubles) in `context/`. Then it blocks for the user to play doubles.

## What's on the branch

- Branch `concept/human-bot`, commit `c780f782`, on top of `93f2f3e1`.
- Committed locally, NOT pushed. This slot's git hook forbids `git push`. Push from the main checkout: `git push -u origin concept/human-bot`.
- Worktree used: `concept-f112` at the top of the slot (git ignores new top-level folders; the file guard only allows edits inside the slot). It was removed after the commit; later parts make their own the same way.

What the commit does:

- New module `crates/hst-sim/src/bot/doubles.rs`. It holds the four roles (server, server's partner, receiver, receiver's partner), their formation spots, and a serve watcher.
- Each tick, the bot gets its doubles role, the server's position and its partner's position. This is an optional doubles part of what the bot knows, next to its view. In singles there is none.
- The two partners hold their formation spot from before the serve until the serve is returned. They keep no eye on the ball, so their hands never swing.
- The receiver sets up on its style's return spot and plays the serve.
- Starting phases: the receiver starts "returning", the partners start at the net, and the server starts as before.
- "Return" means the ball moves back over the receiving half faster than 0.1 m per tick. A first cut counted any backward motion. A serve that dropped back off the net cord sent a partner after it. That is fixed.
- Headless doubles harness in `crates/hst-play/src/play/bot_pad.rs`. It logs every player's position and pad, the server, the receiver, the last hitter, and shots per tick.
- New test `crates/hst-play/tests/bot_doubles.rs`.
- Same rules for a bot beside a person. This is tested with an "idle person" seat that only serves.

## Formation spots

Stock CPU spots, measured at the median serve contact. The serving team stands at −z. The server is on the +x half. Units are metres.

- Server: (2.73, −12.25)
- Server's partner: (−2.74, −3.2)
- Receiver: (−3.0, 12.25)
- Receiver's partner: (2.74, 5.2)

The stock CPUs stand exactly on these spots at the serve. They are placed there at the start of each point.

## Numbers

Setup: characters 6, 1, 3, 2. Bots on players 1 and 3, Pro level. 9000 ticks per run, 18000 for the idle-person run.

The "off stock" column is distance from the stock spot, per role: server / server's partner / receiver / receiver's partner.

| Run | Serves | Off stock (m) | Partner serves sat out | Partner moved during serve | Wrong |
|---|---|---|---|---|---|
| Stock | 14 | — | — | — | — |
| Bot+bot, all-court | 10 | 0.27 / 0.00 / 0.41 / 0.00 | 10 | 0.00 m | none |
| Bot+bot, serve-and-volley + baseliner | 9 | 0.27 / 0.00 / 0.51 / 0.00 | 9 | 0.00 m | none |
| Bot + idle person | 29 | 0.27 / 0.00 / 0.88 / 0.00 | 16 | 0.00 m | none |

Before the fix. Same test, with the partner hold switched off. Bot+bot, all-court:

- The partner pressed a shot on 7 of 11 serves.
- It sat out only 4 serves.
- It stood 2.92 m off the stock spot (server's partner) and 3.22 m (receiver's partner).
- It moved up to 2.05 m during the serve.

The test fails on that.

The receiver stands 0.4 to 0.9 m off its stock spot. That is on purpose. It uses its playstyle's return depth, which is deeper than the baseline.

## Not verified / not 1:1

- No human play-test of this part. The user plays doubles after F112c.
- Formation spots were measured from one headless stock match (characters 6, 1, 3, 2). They are the game's fixed start spots, so other characters should match. I did not check that across the roster.
- After the return, both partners still follow the round-3 singles rules. They can both chase the same ball. That is F112a. Switching sides is F112b.
- The idle person is a test stand-in. It serves, otherwise stands still. It is not a real person.
- This is our addition, not a port. Nothing was compared to the original game.

## Tests run

- hst-sim `bot` unit tests (12), and its `bot_*` test files: style (9), dials (2), eyes (5), hands (5), head (8), memory (7).
- hst-sim `replay` (12).
- hst-play `bot_` (12), `replay` (53), `human_cpu` (4), `bot_style` (2).
- New `bot_doubles` (1), 7.5 s.
- Clippy clean.
- Stock CPU and the replay tests stay exact. Bots only work through a pad seat.
