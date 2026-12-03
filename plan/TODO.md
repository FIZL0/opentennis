# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B886** Player shadows (B871, Shadows High/Original) show the player's shirt folds, hair and body detail as lighter patches instead of a solid dark shape (user 2026-12-03, context/notes/uploads/20261203-155023-image.png). Cause: the player's picture marks a texel as shadow only where the drawn alpha is over 1/16 (players.wesl covered()), but the player materials write their GS alpha there, not coverage: HIGHLIGHT2 writes the texture alpha, MODULATE writes texture x vertex alpha, and on VU1 the vertex alpha holds the highlight, so it changes with the lighting. Opaque draws have no blend, so that alpha lands in the picture unchanged. Fix: base coverage on whether anything drew the texel. For example, opaque GS draws (no blend) write alpha 1 after the alpha test (a shader def from gs.rs specialize; no blend reads the scene's alpha, and the inspect previews only need it to be >= 0), so alpha-tested cut-outs such as racket strings still let light through. Check: a --shot of the same serve gives a solid shadow with clean racket-string holes; tools/check.sh -p hst-base shadow passes. | files: crates/hst-base/src/gs.rs, crates/hst-base/src/gs.wesl, crates/hst-base/src/shadow/players.rs, crates/hst-base/src/shadow/players.wesl | test: shadow
- [ ] **B885** Tournament setup: pressing left while on the right-hand column must move focus back to the left column (currently it doesn't). Check with the menu nav test.
- [ ] **F71d** Human-like CPU part 4, the head (concept K15 option A): scores each shot type and target from the score, both players' positions and the bot's own position, and picks the best (the tactics-depth dial sets how far ahead it looks: just the open court, or setting up the next ball too). Feeds the hands its chosen shot and target. Test: against an opponent stuck on one side it aims away from them; on a short high ball near the net it picks a smash. Concept: code only on concept/human-bot, the task branch carries just the journal and plan. — The head's scoring takes the opponent's habits as an input (empty until F71e's memory fills it), so habit-aware targets need no rework later; test it with a hand-made habit table. | files: crates/hst-sim/src/bot/head.rs, crates/hst-sim/tests/bot_head.rs | after: F71c | test: bot_head | held: yes
- [ ] **F71e** Human-like CPU part 5, the memory (approved add-on to concept K15 option A): during a match the bot learns where the opponent moves after each kind of shot it hits, and where they usually hit from each spot (serve targets, cross-court vs down the line, net rushes); it starts moving early toward the likely next ball, so a player who breaks habit can wrong-foot it. Learns from what it saw, not from inputs; forgets nothing within a match, starts empty each match. The head uses the habits when scoring targets. Test: after a run of cross-court returns it leans cross-court before contact; one down-the-line ball then catches it out of position. Concept: code only on concept/human-bot, the task branch carries just the journal and plan. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/memory.rs, crates/hst-sim/tests/bot_memory.rs | after: F71d | test: bot_memory | held: yes
- [ ] **F71f** Human-like CPU part 6, skill dials and the choice at character select (concept K15 option A): a few dials (read delay, read noise, timing jitter, tactics depth, memory on/off) grouped into a couple of named levels, the sharpest able to beat the stock CPU without cheating; a Human-like CPU option at character select seats the new bot for a computer player (stock CPU stays the default and is untouched). Laid out for any aspect ratio. Screenshots at 4:3 and wide. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; this is the first playable round, so end it --blocked waiting on the user to try it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-play/src/play/ai_setup.rs, crates/hst/src/play/main_menu.rs | after: F71e | held: yes
- [ ] **F71g** Human-like CPU part 7, balance pass (concept K15 option A): run many headless matches of each skill level against the stock CPU (and against itself), record win rates, rally lengths, unforced errors and how often its memory wrong-foots or gets wrong-footed; tune the dials so the levels are spaced sensibly and the sharpest wins more often than not. Write the numbers in the journal. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end it --blocked waiting on the user to play it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-sim/src/bin/bot_balance.rs | after: F71f | held: yes
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B850** (follow-up, normal) Menu hand pink sliver after an early match quit: check the GPU side the mode switch keeps (skin buffers, mesh slabs, uploaded textures). B830a ruled out every main-world cause: the menu builds a new hand after each match. Capture with the renderer on: quit mid court flyover (no start-key skip), then a page change inside the menu frame by frame | files: crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/mode.rs | after: B830a — User capture 2026-12-03 (context/notes/uploads/20261203-102615-Replay_2026-12-03_10-25-03_trimmed.mp4, 4K 60fps, 3.6 s): Gauntlet (Just me), Sonia vs Alex at Wonderland C.C., ~2 min into the match, 0-1 games. Pause > Quit > Quit without Saving > the Gauntlet 'Run over' result screen shows the glitched pink hand cursor beside 'Try again' on its very first frame. So it's not a mid-flyover quit: it's a mid-match quit from the pause menu straight into the Gauntlet result page. Repro that path (Gauntlet, play a few points, pause-quit without saving) and capture the result screen's hand. BLOCKED: CONFIRM: Tell me if the pink menu hand after quitting a Gauntlet match happens every time, and send the game log (asked 2026-12-03 10:55) BLOCKED: shelved: CONFIRM: Tell me if the pink menu hand after quitting a Gauntlet match happens every time, and send the game log (asked 2026-12-03 10:55)
- [ ] **B884** (follow-up, normal) Check every other Get a Grip court mod's sun against its painted shadow map (c01, c03, c04, c05, c07, c15, c18 have one): on c08 the light pointed the opposite way across the ground (B883). Shoot each on Shadows High; where the players' shadows run against the painted ones, add the court to SUN_TURNED in the exporter, re-export it and bump its mod.json version. Check: side-by-side shots in context/. | files: ../opentennis-mods/tools/psp2gltf/export_getagrip_courts.py
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
