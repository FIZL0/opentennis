# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F62** Build the option a person approves on concept K13's page: Game, Set, Match / Start the Match banner lettering: add the disc's gloss and shine sweep to our Lilita One banners, keep flat, or go back to the disc art | files: crates/hst-play/src/play/match_stats/banner_art.rs, crates/hst-play/src/play/match_stats.rs, crates/hst-play/src/play/intro.rs | after: B845 — approved (https://claude.ai/artifact/So15Ydumsgqzj4yJyKsGzK): option B: our Lilita One lettering with the disc's gloss band across the top of the letters and the shine sweep, on the zoom-in, the results board and Start the Match! — Wait for B845 (zoom-in uses our banner even with a texture pack) to merge first: same file banner_art.rs. Match the disc's gloss: compare against --original shots of the zoom-in and results board. — User 2026-12-02: no shine sweep on 'Start the Match!' (the original's had none). Gloss/shine only on the Game, Set, Match! banners (zoom-in and results board).
- [ ] **B841** (follow-up, high) Menu page slide breaks when you back out of a screen and move the cursor right away: backing out, then pressing a direction before the slide finishes, leaves the page animation broken (panels stuck mid-slide, wrong page, or no slide). A cursor move mid-slide must never break it: the slide finishes cleanly or the new page shows correctly. Check: back out of a menu screen and immediately move the cursor (also from a Clubhouse tile zoom and Continue's page), repeat fast; the slide always completes and the right page shows. Add a test in slide.rs that steps a back-out then a cursor move a frame later and checks the slide state ends settled on the right page. | files: crates/hst/src/play/main_menu/slide.rs, crates/hst/src/play/main_menu/slide/zoom.rs, crates/hst/src/play/main_menu/cursor.rs, crates/hst/src/play/main_menu.rs
- [ ] **B839** Challenge opened to online: the lobby shows seats 3 and 4 filled with the chosen match's computer players (a singles match's one computer player in both, as the team match plays it), and only seat 2 is open, so just one buddy can join (user 2026-12-02). Same as the Gauntlet lobby (B838). Check: a test that a Challenge lobby opened to online has seats 3 and 4 as the match's computer players and turns away a second joiner; --shot of the lobby. | files: crates/hst/src/play/main_menu/online/open.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/open_tests.rs, crates/hst/src/play/main_menu/online.rs | after: B838 | test: open_tests
- [~] **B836** Aloha Beach: the plane that flies over after a game or set is won makes no engine sound (user 2026-12-02). B261 ported the plane (court 2, trigger type 6, sound 30, volume from its z, re-panned each tick) but never checked it by ear against the game. Find why it is silent: the play never starts, the volume/pan is wrong (e.g. 0 or the mixer's falloff), the sound id/bank is wrong, or the plane doesn't trigger at all (B261 noted its trigger misses named-point kind 4). Check: win a game on Aloha Beach with PCSX2's audio next to ours (tools/screenshot.sh for timing), hear the plane in both; a test pins that the flyover's play starts with a non-zero volume. | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-base/src/audio.rs, crates/hst-play/src/play/heard.rs, crates/hst-sim/tests/npc.rs BLOCKED: DECIDE: Should the Aloha Beach plane's engine follow the Sound Effects slider, so it's heard over the applause? [Yes (recommended) / No, keep Ambience] (asked 2026-12-02 09:45)
- [ ] **B833** Character select: a computer teammate set to Random at a chosen difficulty (for example King) goes into the match as Kaito in costume 1 instead of a random character at that difficulty. Reported by the user 2026-12-02 for a computer teammate in doubles. Find where the Random card's pick gets lost or falls back to the first tile (when the computer player readies or joins, when a human picks for it, the Gauntlet partner, or the match start), fix it, and add a test that a computer teammate on Random at King readies as a character and costume that play at King. | files: crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu/com_cursor.rs, crates/hst/src/play/main_menu/com_join.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/gauntlet/partner.rs, crates/hst/src/play/main_menu/setup.rs, crates/hst/src/play/main_menu/tests/com_picks.rs | test: com_picks
- [~] **B830** (follow-up, high) Daily challenge: after quitting a match back to the Daily challenge page, the row cursor (hand/arrow) draws as a stretched pink sliver across the rows instead of its normal shape (user screenshot context/notes/uploads/20261202-084652-image.png). Likely the Tex::Cursor quad or its texture/mesh is stale or overwritten after the match tears down. Reproduce with a --shot run that plays a daily match, quits, returns; fix; check whether other menu pages show the same after a quit; add a test that the cursor quad keeps its size/UVs after returning from a match. | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu.rs BLOCKED: BLOCKED: Tell me how you got the Daily challenge hand to turn pink after a match; I can't make it happen (asked 2026-12-02 09:16)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B844** (follow-up, normal) Check the main menu's chosen tile on a true fresh start with a gamepad's Start and with a phone tap on the title screen: B843 fixed the tile vanishing around the title screen once the main menu had been shown, but its fresh-start report never reproduced with the keyboard, and shot runs read no pad or touch. If the tile is missing on the first main-menu frame on either path, find why and fix it, with a test. | files: crates/hst/src/play/main_menu/splash.rs, crates/hst/src/play/main_menu/slide.rs, crates/hst/src/play/main_menu/slide/tests_splash.rs | after: B843
- [ ] **B846** (follow-up, normal) Pause screen: a sound that follows the match (the Aloha Beach plane's engine, the flight whistle) is held at pitch 0 while paused, and re-levelling it after the pause does not give its pitch back, so it may stay silent for the rest of its play. Read in the code, not tried: pause mid-flyover and listen; restore the pitch when the match resumes; a test in audio.rs. | files: crates/hst-base/src/audio.rs
- [ ] **B847** (follow-up, normal) Aloha Beach: the plane after a won game flies on past where the original's ends: ours reaches z ≈ −637 before the post-point reset stops it, the original resets at z ≈ −406 (≈3.1 s, B261's RAM capture). Find why our reset comes later and match the original's timing; check against a PINE capture of the plane's z (research/journal/2026-12-02-b836-plane-engine/scripts/b836_plane.py). | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-sim/tests/npc.rs
- [ ] **B848** (follow-up, normal) Aloha Beach plane: it also flies after a game won on the original's fourth named-point kind (a passing or diving winner flag the swing sets), which ours never tells apart, so ours flies less often. Port that kind into the trigger's named check; check against the game over PINE (point kind 4 at the game's end). | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-sim/tests/npc.rs
- [ ] **B849** (follow-up, normal) Challenge team-up (online): the host's end-of-match menu still shows the online Rematch and Back to Lobby; give it Next Match / Try Again like an offline Challenge match while guests keep Back to Lobby | files: crates/hst-play/src/play/match_stats/next.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/online/team.rs | after: B837 | test: challenge
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
