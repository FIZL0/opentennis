# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F70** Daily challenge: two kinds of daily, Stock and Modded, picked on the Daily page like Singles/Doubles. Stock: the day's opponents and the player's pick come from the stock roster only, and the run counts only toward the Stock leaderboard. Modded: what F59 does today (the opponents can include mod store characters, downloaded before their round; any character can be picked), with its own leaderboard. Each kind keeps its own saved lineup and runs per day, and both draw from the UTC date so every player meets the same opponents. Team up stays stock-only. Check: tests that the same date gives the same Stock lineup with or without the store catalog, that Stock refuses a mod pick, and that the two kinds' runs and boards don't mix; --shot of the page with each kind. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/**, crates/hst/src/play/main_menu/mods_screen/daily_store.rs
- [ ] **F69** Online lobby: in team-up modes against the computer (Daily and the other bot modes), show only the 1P and 2P cards. Today the 3P and 4P cards still show 'Waiting for a player', but those seats are the computer's and nobody can join them. Hide them, let the two cards use the freed space (any aspect ratio, uniform scale), keep 'N of M ready' counting only people, and refuse joins past 2 in the room. Check: a menu test that a Daily room draws 2 cards and says '0 of 2 ready', a versus room still draws 4, plus a --shot of each. | files: crates/hst/src/play/main_menu/roster/card.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**
- [ ] **F68** Tournament sizes itself to the people in it, so few computer matches (user 2026-12-03): no Cup Size choice; the cup is the smallest of 2/4/8/16 teams (or players in singles) that fits everyone, and any line left over is a bye (a team goes straight to the next round), not a computer team. 2 teams = just a final; 4 = two semis then the final. The bracket (draw page and Standings) is drawn from both sides: one half of the draw on the left, the other on the right, rounds closing in to the final in the middle. Old saved cups still load. E.g. 9 people doubles = 5 teams -> 8-line cup with 3 byes, no computer teams. Check: tour test that 2/3/4/5/9 entrants give sizes 2/4/4/8/8 with byes and no computer entrants, and byes advance; --shot of the draw page at 2, 4, 5 and 16 entrants, 16:9 and 4:3. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/continue_cup.rs, crates/hst/src/play/main_menu/tests/tour_teams.rs | test: tour
- [ ] **F67** Tournament setup (Who's playing?): the right-hand settings (Matches, Courts, Final On, Sets, Games, Computer Matches) become dropdowns like the Settings screen's (reuse its dropdown from options.rs/setup.rs, not a copy): select opens a list, pick closes it, cursor stays on that row. Cup Size goes (F-task below sizes the cup by itself). Also check on current main that Right on the people list reaches the panel (F64) and keep it working. User 2026-12-03, screenshot context/notes/uploads/20261203-101953-image.png. Check: menu test opens each dropdown, picks a value, asserts it applied and the cursor stayed; --shot with a dropdown open at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs | test: tour_setup
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B850** (follow-up, normal) Menu hand pink sliver after an early match quit: check the GPU side the mode switch keeps (skin buffers, mesh slabs, uploaded textures). B830a ruled out every main-world cause: the menu builds a new hand after each match. Capture with the renderer on: quit mid court flyover (no start-key skip), then a page change inside the menu frame by frame | files: crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/mode.rs | after: B830a — User capture 2026-12-03 (context/notes/uploads/20261203-102615-Replay_2026-12-03_10-25-03_trimmed.mp4, 4K 60fps, 3.6 s): Gauntlet (Just me), Sonia vs Alex at Wonderland C.C., ~2 min into the match, 0-1 games. Pause > Quit > Quit without Saving > the Gauntlet 'Run over' result screen shows the glitched pink hand cursor beside 'Try again' on its very first frame. So it's not a mid-flyover quit: it's a mid-match quit from the pause menu straight into the Gauntlet result page. Repro that path (Gauntlet, play a few points, pause-quit without saving) and capture the result screen's hand.
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
