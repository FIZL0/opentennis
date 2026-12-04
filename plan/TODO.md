# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **F71f** Human-like CPU part 6, skill dials and the choice at character select (concept K15 option A): a few dials (read delay, read noise, timing jitter, tactics depth, memory on/off) grouped into a couple of named levels, the sharpest able to beat the stock CPU without cheating; a Human-like CPU option at character select seats the new bot for a computer player (stock CPU stays the default and is untouched). Laid out for any aspect ratio. Screenshots at 4:3 and wide. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; this is the first playable round, so end it --blocked waiting on the user to try it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-play/src/play/ai_setup.rs, crates/hst/src/play/main_menu.rs | after: F71e — you said, on stuck (concept round 1 on concept/human-bot: waiting on the user): go ahead: round 1 approved; carry on (menu tap, reverse cycle, Ace-wins test left from review) BLOCKED: Try round 2 of the human-like CPU (tap or Shift+B its level, play Ace): concept round 2 on concept/human-bot (asked 2026-12-03 20:47)
- [ ] **F71g** Human-like CPU part 7, balance pass (concept K15 option A): run many headless matches of each skill level against the stock CPU (and against itself), record win rates, rally lengths, unforced errors and how often its memory wrong-foots or gets wrong-footed; tune the dials so the levels are spaced sensibly and the sharpest wins more often than not. Write the numbers in the journal. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end it --blocked waiting on the user to play it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-sim/src/bin/bot_balance.rs | after: F71f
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
- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 BLOCKED: Waits for the next release with the Adreno fix, then reply on issue 4 (asked 2026-12-03 17:58) BLOCKED: (until version:1.11.0) Reply on issue 4 once a release with the Adreno fix is out
- [ ] **B897** (follow-up, normal) The winners' ceremony starts when its disc read (a background job) finishes, so how many match ticks run after match point depends on the machine and differs between replays of one bug report (B891 saw 2 fewer ticks in one of six replays). Start it on the match's own clock instead (for example a fixed number of ticks after match point, waiting for the read only after that), so a replay plays the same ticks. Points and stats aren't affected now. | files: crates/hst-play/src/play/match_stats/ceremony.rs | after: B891
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
