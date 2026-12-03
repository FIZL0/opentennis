# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F71d** Human-like CPU part 4, the head (concept K15 option A): scores each shot type and target from the score, both players' positions and the bot's own position, and picks the best (the tactics-depth dial sets how far ahead it looks: just the open court, or setting up the next ball too). Feeds the hands its chosen shot and target. Test: against an opponent stuck on one side it aims away from them; on a short high ball near the net it picks a smash. Concept: code only on concept/human-bot, the task branch carries just the journal and plan. — The head's scoring takes the opponent's habits as an input (empty until F71e's memory fills it), so habit-aware targets need no rework later; test it with a hand-made habit table. | files: crates/hst-sim/src/bot/head.rs, crates/hst-sim/tests/bot_head.rs | after: F71c | test: bot_head | held: yes
- [ ] **F71e** Human-like CPU part 5, the memory (approved add-on to concept K15 option A): during a match the bot learns where the opponent moves after each kind of shot it hits, and where they usually hit from each spot (serve targets, cross-court vs down the line, net rushes); it starts moving early toward the likely next ball, so a player who breaks habit can wrong-foot it. Learns from what it saw, not from inputs; forgets nothing within a match, starts empty each match. The head uses the habits when scoring targets. Test: after a run of cross-court returns it leans cross-court before contact; one down-the-line ball then catches it out of position. Concept: code only on concept/human-bot, the task branch carries just the journal and plan. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/memory.rs, crates/hst-sim/tests/bot_memory.rs | after: F71d | test: bot_memory | held: yes
- [ ] **F71f** Human-like CPU part 6, skill dials and the choice at character select (concept K15 option A): a few dials (read delay, read noise, timing jitter, tactics depth, memory on/off) grouped into a couple of named levels, the sharpest able to beat the stock CPU without cheating; a Human-like CPU option at character select seats the new bot for a computer player (stock CPU stays the default and is untouched). Laid out for any aspect ratio. Screenshots at 4:3 and wide. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; this is the first playable round, so end it --blocked waiting on the user to try it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-play/src/play/ai_setup.rs, crates/hst/src/play/main_menu.rs | after: F71e | held: yes
- [ ] **F71g** Human-like CPU part 7, balance pass (concept K15 option A): run many headless matches of each skill level against the stock CPU (and against itself), record win rates, rally lengths, unforced errors and how often its memory wrong-foots or gets wrong-footed; tune the dials so the levels are spaced sensibly and the sharpest wins more often than not. Write the numbers in the journal. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end it --blocked waiting on the user to play it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-sim/src/bin/bot_balance.rs | after: F71f | held: yes
- [~] **B870** Stock player's back hair sits wrong (user 2026-12-03, ours context/notes/uploads/20261203-104050-image.png vs PS2 context/notes/uploads/20261203-104105-image-2.png; girl with blue bow headband, white outfit): in ours the back hair stops at the collar and its strands flick up/out, on the PS2 it hangs straight down past the shoulders to a point. Likely the hair's costume noise deformer (.NOI sway: rest offset, axis, sign, amplitude or wrong parent joint) or its skin weights, not the mesh. Find the character/costume, compare --shot vs tools/screenshot.sh at the same moment (idle and serve stance), fix at the cause, check every disc character's hair/ribbons for the same fault. Rendering: matches by eye. Shots in context/. | files: crates/hst-base/src/hair_chain.rs, crates/hst-base/src/character.rs, crates/hst-base/src/lib.rs BLOCKED: DECIDE: B870 landed only part of its work and filed nothing for the rest: file the rest as a task, change the task, or tick it; `plan unblock B870` starts it again (asked 2026-12-03 11:14)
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
- [ ] **B873** (follow-up, normal) Save Bug Report on iOS: open the share sheet with the saved bug report zip (T35 only saves it there) | files: crates/hst-base/src/ios.rs, crates/hst/src/play/main_menu/options.rs | after: T35
- [ ] **B874** (follow-up, normal) Save Bug Report on Android: share the saved bug report zip through a share intent (FileProvider in the manifest; T35 only saves it there) | files: crates/hst-base/src/android.rs, crates/hst/src/play/main_menu/options.rs | after: T35
- [~] **F72** Build the option a person approves on concept K16's page: Concept: split the Daily challenge leaderboard into a Classic board (disc characters only) and an Open board (disc characters plus public mod store characters); private mods count on neither. Today any character or own mod can run the daily and the board shows mod names (F58, F70). Mock up the roster pick, the leaderboard page with the two boards, and what a private-mod player sees; give 2-3 options and a recommendation. Asked by iFizBox control session 16 and answered Yes, mock-up first. | files: src/play/main_menu/daily_challenge.rs, src/net/daily.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/EQ5RAH3vNKFZbf1MjcooMY (asked 2026-12-03 13:04)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
