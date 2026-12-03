# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B891** (follow-up, high) Check that a Save Bug Report replay of a pad-played match gives the same points: B888's fixes (presses under a loading screen stay dropped, intro clock waits for the cover) can't be proven on the user's 2026-12-03 report, recorded before them (its intro ran ~1.2 s under the cover). Record a fresh singles match with a pad on a build with B888, replay with HST_REPLAY, compare the 'point:' log lines and the fastest serve; if it still differs, log per-tick pad input (control) and strikes in both runs and find the first differing tick. | files: crates/hst-base/src/bug_record/replay.rs, crates/hst-base/src/bug_record/tests.rs | after: B888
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
- [ ] **B890** (follow-up, normal) Bug reports save each match's setup at match start (players' characters with their mod name and version, court and court mod, rules, sides, CPU levels, the sim's seed and state) beside the input recording, and HST_REPLAY=FILE --match N starts that match directly and plays only its inputs, so menus, usernames and a different mod list on the developer's machine can't send it off course. A character or court mod the developer lacks or has at another version is fetched from the mod store at the recorded version, or the replay says which one is missing and stops. Check: a test records a match after menu navigation, changes the installed mod list, and the match replay still ends on the same score and frame count. | files: crates/hst-base/src/bug_record.rs, crates/hst-base/src/bug_record/replay.rs, crates/hst-base/src/bug_record/file.rs, crates/hst-base/src/bug_record/report.rs, crates/hst-base/src/bug_record/match_start.rs, crates/hst-base/src/bug_record/tests.rs | after: B888
- [ ] **B892** (follow-up, normal) HST_REPLAY writes hst-log.txt (and the Steam log) into the player's real data folder, rotating away their own log: replay setup caches disc::data_dir() as the real folder before it sets HST_DATA, and main.rs logs to disc::data_dir(). Log to the replay's scratch folder instead (store::dir after store::init). | files: crates/hst/src/main.rs, crates/hst-base/src/bug_record/replay.rs | after: B888
- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 BLOCKED: Waits for the next release with the Adreno fix, then reply on issue 4 (asked 2026-12-03 17:58) BLOCKED: (until version:1.11.0) Reply on issue 4 once a release with the Adreno fix is out
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
