# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **B836** Aloha Beach: the plane that flies over after a game or set is won makes no engine sound (user 2026-12-02). B261 ported the plane (court 2, trigger type 6, sound 30, volume from its z, re-panned each tick) but never checked it by ear against the game. Find why it is silent: the play never starts, the volume/pan is wrong (e.g. 0 or the mixer's falloff), the sound id/bank is wrong, or the plane doesn't trigger at all (B261 noted its trigger misses named-point kind 4). Check: win a game on Aloha Beach with PCSX2's audio next to ours (tools/screenshot.sh for timing), hear the plane in both; a test pins that the flyover's play starts with a non-zero volume. | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-base/src/audio.rs, crates/hst-play/src/play/heard.rs, crates/hst-sim/tests/npc.rs BLOCKED: DECIDE: Should the Aloha Beach plane's engine follow the Sound Effects slider, so it's heard over the applause? [Yes (recommended) / No, keep Ambience] (asked 2026-12-02 09:45)
- [ ] **B835** Match intro: draw the 'Start the Match!' banner's words crisp at screen resolution in the Lilita One look the end screen's 'Game, Set, Match!' uses (match_stats/banner_art.rs, F39), instead of the disc's inpane_start sheet text. Keep the pill, its 'N Sets N Games' line, timing, fade (banner_alpha) and sound as they are. Check: --shot of the intro banner beside the end screen's banner at 16:9 and 4:3; letters match in font, fill, outline; no sim/timing change. | files: crates/hst-play/src/play/intro.rs, crates/hst-play/src/play/match_stats/banner_art.rs | test: intro
- [ ] **B834** Gauntlet: the menu at Game, Set and Match shows only Next Match and Return to the Menu, not Rematch or New Match (user 2026-12-02). Next Match goes on with the run as coming back does now (the Ladder, or the Run over page after a loss); Return to the Menu goes to the main menu, the run left as it is. Other modes keep their own menu. Check: a test that a Gauntlet match's result menu lists those two, and each goes where it should; a --shot of the result menu in a Gauntlet match. | files: crates/hst-play/src/play/match_stats/next.rs, crates/hst-play/src/play/match_stats/**, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/gauntlet/step.rs | test: next
- [ ] **B833** Character select: a computer teammate set to Random at a chosen difficulty (for example King) goes into the match as Kaito in costume 1 instead of a random character at that difficulty. Reported by the user 2026-12-02 for a computer teammate in doubles. Find where the Random card's pick gets lost or falls back to the first tile (when the computer player readies or joins, when a human picks for it, the Gauntlet partner, or the match start), fix it, and add a test that a computer teammate on Random at King readies as a character and costume that play at King. | files: crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu/com_cursor.rs, crates/hst/src/play/main_menu/com_join.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/gauntlet/partner.rs, crates/hst/src/play/main_menu/setup.rs, crates/hst/src/play/main_menu/tests/com_picks.rs | test: com_picks
- [ ] **B830** (follow-up, high) Daily challenge: after quitting a match back to the Daily challenge page, the row cursor (hand/arrow) draws as a stretched pink sliver across the rows instead of its normal shape (user screenshot context/notes/uploads/20261202-084652-image.png). Likely the Tex::Cursor quad or its texture/mesh is stale or overwritten after the match tears down. Reproduce with a --shot run that plays a daily match, quits, returns; fix; check whether other menu pages show the same after a quit; add a test that the cursor quad keeps its size/UVs after returning from a match. | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu.rs
- [ ] **B832** (follow-up, high) Gauntlet and tournament: Quit label, gauntlet quit without saving, Play button, pick characters once (split into B832a, B832b, B832c) | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/tour.rs
- [ ] **B832a** (follow-up, high) Gauntlet and tournament quit: the Back legend says "Save & quit" on the gauntlet Ladder and tournament Standings pages; make it "Quit". Gauntlet Quit opens the same confirm the tournament has (Save and Quit / Quit without Saving / Cancel); Quit without Saving ends the run and deletes its save (Continue no longer lists it). Tests: legend labels; gauntlet quit-without-saving removes the save. | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/tour.rs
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

- [ ] **B846** (follow-up, normal) Pause screen: a sound that follows the match (the Aloha Beach plane's engine, the flight whistle) is held at pitch 0 while paused, and re-levelling it after the pause does not give its pitch back, so it may stay silent for the rest of its play. Read in the code, not tried: pause mid-flyover and listen; restore the pitch when the match resumes; a test in audio.rs. | files: crates/hst-base/src/audio.rs
- [ ] **B847** (follow-up, normal) Aloha Beach: the plane after a won game flies on past where the original's ends: ours reaches z ≈ −637 before the post-point reset stops it, the original resets at z ≈ −406 (≈3.1 s, B261's RAM capture). Find why our reset comes later and match the original's timing; check against a PINE capture of the plane's z (research/journal/2026-12-02-b836-plane-engine/scripts/b836_plane.py). | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-sim/tests/npc.rs
- [ ] **B848** (follow-up, normal) Aloha Beach plane: it also flies after a game won on the original's fourth named-point kind (a passing or diving winner flag the swing sets), which ours never tells apart, so ours flies less often. Port that kind into the trigger's named check; check against the game over PINE (point kind 4 at the game's end). | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-sim/tests/npc.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
