# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B839** Challenge opened to online: the lobby shows seats 3 and 4 filled with the chosen match's computer players (a singles match's one computer player in both, as the team match plays it), and only seat 2 is open, so just one buddy can join (user 2026-12-02). Same as the Gauntlet lobby (B838). Check: a test that a Challenge lobby opened to online has seats 3 and 4 as the match's computer players and turns away a second joiner; --shot of the lobby. | files: crates/hst/src/play/main_menu/online/open.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/open_tests.rs, crates/hst/src/play/main_menu/online.rs | after: B838 | test: open_tests
- [ ] **B838** Gauntlet opened to online: the lobby shows seats 3 and 4 filled with the next rung's two computer players (their characters and costumes, as the match will play them), and only seat 2 is open, so just one buddy can join (user 2026-12-02). Nobody else can take seats 3 or 4, and the lobby says it is full once the buddy is in. Check: a test that a Gauntlet lobby opened to online has seats 3 and 4 as the next rung's computer players and turns away a second joiner; --shot of the lobby. | files: crates/hst/src/play/main_menu/online/open.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/open_tests.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/gauntlet/partner.rs | test: open_tests
- [ ] **B837** Challenge: no Rematch, New Match or Play again after a match (user 2026-12-02). (1) The menu at Game, Set and Match in a Challenge match: after a win, Next Match and Return to the Menu; after a loss, Try Again (the same match, same picks) and Return to the Menu. (2) The Challenge result page (You won! / You lost): after a win, Next Match and Match list instead of Play again; after a loss, Try Again and Match list. Next Match starts the next match on the list (the one the list would put the cursor on next) with the same picks. Keep the online team guest's Lobby button as it is. Check: tests for both menus' buttons after a win and after a loss, and that Next Match plays the next match; --shot of both. | files: crates/hst-play/src/play/match_stats/next.rs, crates/hst-play/src/play/match_stats/**, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge/** | after: B834 | test: challenge
- [ ] **B836** Aloha Beach: the plane that flies over after a game or set is won makes no engine sound (user 2026-12-02). B261 ported the plane (court 2, trigger type 6, sound 30, volume from its z, re-panned each tick) but never checked it by ear against the game. Find why it is silent: the play never starts, the volume/pan is wrong (e.g. 0 or the mixer's falloff), the sound id/bank is wrong, or the plane doesn't trigger at all (B261 noted its trigger misses named-point kind 4). Check: win a game on Aloha Beach with PCSX2's audio next to ours (tools/screenshot.sh for timing), hear the plane in both; a test pins that the flyover's play starts with a non-zero volume. | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-base/src/audio.rs, crates/hst-play/src/play/heard.rs, crates/hst-sim/tests/npc.rs
- [ ] **B835** Match intro: draw the 'Start the Match!' banner's words crisp at screen resolution in the Lilita One look the end screen's 'Game, Set, Match!' uses (match_stats/banner_art.rs, F39), instead of the disc's inpane_start sheet text. Keep the pill, its 'N Sets N Games' line, timing, fade (banner_alpha) and sound as they are. Check: --shot of the intro banner beside the end screen's banner at 16:9 and 4:3; letters match in font, fill, outline; no sim/timing change. | files: crates/hst-play/src/play/intro.rs, crates/hst-play/src/play/match_stats/banner_art.rs | test: intro
- [ ] **B834** Gauntlet: the menu at Game, Set and Match shows only Next Match and Return to the Menu, not Rematch or New Match (user 2026-12-02). Next Match goes on with the run as coming back does now (the Ladder, or the Run over page after a loss); Return to the Menu goes to the main menu, the run left as it is. Other modes keep their own menu. Check: a test that a Gauntlet match's result menu lists those two, and each goes where it should; a --shot of the result menu in a Gauntlet match. | files: crates/hst-play/src/play/match_stats/next.rs, crates/hst-play/src/play/match_stats/**, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/gauntlet/step.rs | test: next
- [ ] **B833** Character select: a computer teammate set to Random at a chosen difficulty (for example King) goes into the match as Kaito in costume 1 instead of a random character at that difficulty. Reported by the user 2026-12-02 for a computer teammate in doubles. Find where the Random card's pick gets lost or falls back to the first tile (when the computer player readies or joins, when a human picks for it, the Gauntlet partner, or the match start), fix it, and add a test that a computer teammate on Random at King readies as a character and costume that play at King. | files: crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu/com_cursor.rs, crates/hst/src/play/main_menu/com_join.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/gauntlet/partner.rs, crates/hst/src/play/main_menu/setup.rs, crates/hst/src/play/main_menu/tests/com_picks.rs | test: com_picks
- [ ] **B830** (follow-up, high) Daily challenge: after quitting a match back to the Daily challenge page, the row cursor (hand/arrow) draws as a stretched pink sliver across the rows instead of its normal shape (user screenshot context/notes/uploads/20261202-084652-image.png). Likely the Tex::Cursor quad or its texture/mesh is stale or overwritten after the match tears down. Reproduce with a --shot run that plays a daily match, quits, returns; fix; check whether other menu pages show the same after a quit; add a test that the cursor quad keeps its size/UVs after returning from a match. | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu.rs
- [ ] **B832** (follow-up, high) Gauntlet and tournament: Quit label, gauntlet quit without saving, Play button, pick characters once (split into B832a, B832b, B832c) | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/tour.rs
- [ ] **B832b** (follow-up, high) Gauntlet Ladder Play button: drop the "Choose your player  >" pill; a bottom-right Play button like the online lobby's, last in the focus order (after the ladder rows, reached as in the lobby), clickable/touchable, and Start on the controller presses it. Any aspect ratio. Tests: Play last in focus order; Start triggers it. | files: crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/gauntlet/step.rs | after: B832a
- [ ] **B832c** (follow-up, high) Gauntlet: pick characters once. Starting a gauntlet opens the character select first; after that the Ladder's Play button (B832b) starts the next match with those picks, with no second trip to the roster. Today you set characters, come back out to the Ladder, then have to pick again. Changing characters stays possible from the Ladder (a legend key), not forced each match. Test: start a gauntlet, pick, Play: the match launches with the picks without reopening the roster. | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs | after: B832b
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
