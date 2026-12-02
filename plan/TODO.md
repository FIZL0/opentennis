# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B825** (follow-up, high) Online Tournament uses the offline Tournament menu (user 2026-12-01): with the who's-playing switch on Online, the Tournament tile now opens the online lobby (Singles/Doubles/Tournament pill, seat cards) and the host only reaches the cup's Who's playing? page on Start. Make it open the same Tournament setup page as offline (names list, rules, draw) with the lobby's code and relay status shown on it; each guest who joins appears as an entrant (by lobby name), the host can still type extra names, and the host's Draw starts the cup as today (online/cup.rs). Guests see the same page read-only, filling in as people join. Online tournament itself already works (F9/F9b); this is its entry and setup screen. Lays out at any aspect ratio. Check: menu tests that Online + Tournament opens the setup page with the code, a joined guest adds an entrant on both machines, and Draw reaches the Standings on both; a shot of host and guest pages at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/online/cup.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs | after: B823
- [ ] **B824** Going from the main menu into the Online lobby stutters: the slide-in animation is choppy and the 3D character preview in the lobby is laggy (user 2026-12-01, video context/notes/uploads/20261201-220606-Video_2026-12-01_22-05-10.mkv). Other lobbies slide in smoothly. Likely the network start (Net::start, maybe three of them per B823) or preview loading runs on the main thread during the transition; move it off the frame or start it after the slide. Check: frame-time log over the Online lobby entry stays at 60 fps (no frame over ~20 ms), same as the local lobby; the 3D preview animates smoothly. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/previews.rs | after: B814, B823, B819
- [ ] **B821** Main menu: remove the Rematch tile; the last match played this session shows instead as the first entry on the Continue page (Rematch: singles/doubles, court, the players), which replays it with the same setup as the tile did. Continue's tile line counts it with the saved games. Check: tests that the main menu has no Rematch row and Continue lists the last match first and starts it; shots of the main menu and Continue page at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/continue_screen.rs | after: B817
- [ ] **B817** Main menu: the Start button (Enter/Start on pads, the legend shows it) opens Settings from the main menu, and back returns to the main menu on the tile that was highlighted. Rename the main menu's Extras tile to Donate (the page it opens keeps its Support my work row and Ko-fi link; its title says Donate too; wording per the donate rule: support my work, never the game). Check: tests for Start → Settings → back, and the tile name; shot of the main menu at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/extras.rs, crates/hst/src/play/main_menu/menu_main_step.rs | after: B816c
- [ ] **B816** Menu look fixes (split into B816a, B816b, B816c) | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/render.rs | after: B815
- [ ] **B816a** The 'Singles' word on its pink pill/band (purple grid background, the Match page's Singles/Doubles choice) sticks out: the g's descender crosses the pill's bottom edge. Fit or centre the text so every pill label stays inside its pill, at any window size. Check: shots at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/frame.rs
- [ ] **B816b** Hover highlight cleanup: the highlighted main menu tile's pulse shows a faint extra outline that flickers; remove it, one clean highlight border. The Just me / Friends here / Online switch (L1/R1) puts a yellow band behind the whole strip when hovered; remove that band and make the chosen pill itself stand out more instead (bigger/brighter border or a lift). Check: shots of both, including a frame mid-pulse, at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/render.rs | after: B815
- [ ] **B816c** Main menu tile order: Match goes top left and Continue bottom right (now Continue is top left, Match top right); the rest keep their order. Cursor start, back-out return and pointer hit areas follow. Check: test of the new order; shot at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/home.rs | after: B816b
- [ ] **F59** Daily challenge rework, part 2: the day's opponents (singles and doubles) can be any character from the mod store too, not only stock ones. The UTC date picks them from the store's catalog, so every player gets the same ones. A player who doesn't have a picked mod gets it downloaded from the store before the tier starts, with a loading note; if the store can't be reached, fall back to a stock pick that is also seeded by the date. Board entries name the player's character and partner by an id that works for mod characters too (today Entry.character is a stock u8), and old entries still read. Check: a test that one date gives the same picks from a fixed catalog, a test that old entries still read, and a shot of a Daily page showing a mod opponent. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst-base/src/net/daily.rs, crates/hst/src/play/main_menu/mods_screen.rs, crates/hst/src/play/main_menu/mods_screen/** | after: F58
- [ ] **F58** Daily challenge rework, part 1: the Daily page looks like the rest of the menus (Challenge and Gauntlet pages: title bar, match cards on the left, Match conditions panel with the opponent's 3D preview and full stat bars on the right, button legend), and the player picks their character on our normal roster (any character, stock or an installed mod, any costume) instead of a fixed one. Add a Doubles daily beside the Singles one (offline, the player plus a CPU partner, or a second local human), its own run per day and its own board entries; the other team's two players both shown with full stats, like the roster's other team. Keep Team up's Daily (TEAM_DAILY) working. Check: shots of the Daily page singles and doubles at 16:9 and 4:3; tests of the day seed staying the same for singles; check.sh -p hst daily. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst-base/src/net/daily.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/previews.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/**, crates/hst-play/src/play/save_game.rs | after: B814
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B827** (follow-up, normal) Fields Club court: check in Get a Grip (PPSSPP, court 06) when and how often the salmon leaps out of the river and whether it travels along its route; set the court export's leap interval (now 12 s, a guess from B820) and path to match, re-export, bump the mod's version | files: ../opentennis-mods/tools/psp2gltf/export_getagrip_courts.py, research/journal/** | after: B820
- [ ] **B826** (follow-up, normal) Gauntlet Setup's Offbeat Rules: First serve shows Random by default though 1P serves against the computer (every run); show 1P as the default and let Random really draw among the players on court, as Play's First serve does since B818 | files: crates/hst/src/play/main_menu/gauntlet/run_rules.rs, crates/hst/src/play/main_menu/gauntlet/tests_rules.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
