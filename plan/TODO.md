# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B819** Ready to play? screen (confirm): user 2026-12-01 says it doesn't have our menu style, and its < button (the picked-cell / back arrow) is off. Bring it in line with the other main-menu screens' style (lobby frame, buttons, fonts, colours) and fix the < button's look and behaviour to match our arrow buttons elsewhere. Check: --shot of the confirm screen next to the lobby/char-select shots at 16:9 and 4:3, same style; < works by mouse, touch and pad. | files: crates/hst/src/play/main_menu/confirm.rs, crates/hst/src/play/main_menu/frame.rs
- [ ] **B817** Main menu: the Start button (Enter/Start on pads, the legend shows it) opens Settings from the main menu, and back returns to the main menu on the tile that was highlighted. Rename the main menu's Extras tile to Donate (the page it opens keeps its Support my work row and Ko-fi link; its title says Donate too; wording per the donate rule: support my work, never the game). Check: tests for Start → Settings → back, and the tile name; shot of the main menu at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/extras.rs, crates/hst/src/play/main_menu/menu_main_step.rs | after: B816c
- [ ] **B816** Menu look fixes (split into B816a, B816b, B816c) | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/render.rs | after: B815
- [ ] **B816a** The 'Singles' word on its pink pill/band (purple grid background, the Match page's Singles/Doubles choice) sticks out: the g's descender crosses the pill's bottom edge. Fit or centre the text so every pill label stays inside its pill, at any window size. Check: shots at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/frame.rs
- [ ] **B816b** Hover highlight cleanup: the highlighted main menu tile's pulse shows a faint extra outline that flickers; remove it, one clean highlight border. The Just me / Friends here / Online switch (L1/R1) puts a yellow band behind the whole strip when hovered; remove that band and make the chosen pill itself stand out more instead (bigger/brighter border or a lift). Check: shots of both, including a frame mid-pulse, at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/render.rs | after: B815
- [ ] **B816c** Main menu tile order: Match goes top left and Continue bottom right (now Continue is top left, Match top right); the rest keep their order. Cursor start, back-out return and pointer hit areas follow. Check: test of the new order; shot at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/home.rs | after: B816b
- [ ] **B815** Main menu: backing out of a page always returns with the cursor on the tile that opened it (backing out of Tournament now highlights Match instead of Tournament); check every home tile (Continue, Match, Tournament, Challenge, Gauntlet, Daily, Online and the rest). Also remove the '< Title Screen' tab at the top right of the main menu. Check: a test per tile that back returns to it; shot of the main menu without the tab at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/menu_main_step.rs, crates/hst/src/play/main_menu/step_sys.rs — User 2026-12-01: also, arriving on the main menu from the title screen (pressing start), and backing out of a page to it, shows no highlighted tile; a tile must always be highlighted (the first tile on arrival from the title, the opening tile on back). Same check: a shot right after arriving shows the highlight.
- [ ] **F60** Tournament: the player can quit the cup in progress. The Standings page's quit button (now 'Save & quit') opens the same pop-up as the in-match quit: Quit and save (keeps the cup to continue later, as today) or Quit without saving (ends the cup and deletes its save, so Continue no longer lists it). Check: a test that quit without saving removes the saved cup; shot of the pop-up at 16:9 and 4:3. | files: crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/pause.rs, crates/hst/src/play/main_menu/confirm.rs, crates/hst-play/src/play/save_game.rs
- [ ] **F59** Daily challenge rework, part 2: the day's opponents (singles and doubles) can be any character from the mod store too, not only stock ones. The UTC date picks them from the store's catalog, so every player gets the same ones. A player who doesn't have a picked mod gets it downloaded from the store before the tier starts, with a loading note; if the store can't be reached, fall back to a stock pick that is also seeded by the date. Board entries name the player's character and partner by an id that works for mod characters too (today Entry.character is a stock u8), and old entries still read. Check: a test that one date gives the same picks from a fixed catalog, a test that old entries still read, and a shot of a Daily page showing a mod opponent. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst-base/src/net/daily.rs, crates/hst/src/play/main_menu/mods_screen.rs, crates/hst/src/play/main_menu/mods_screen/** | after: F58
- [ ] **F58** Daily challenge rework, part 1: the Daily page looks like the rest of the menus (Challenge and Gauntlet pages: title bar, match cards on the left, Match conditions panel with the opponent's 3D preview and full stat bars on the right, button legend), and the player picks their character on our normal roster (any character, stock or an installed mod, any costume) instead of a fixed one. Add a Doubles daily beside the Singles one (offline, the player plus a CPU partner, or a second local human), its own run per day and its own board entries; the other team's two players both shown with full stats, like the roster's other team. Keep Team up's Daily (TEAM_DAILY) working. Check: shots of the Daily page singles and doubles at 16:9 and 4:3; tests of the day seed staying the same for singles; check.sh -p hst daily. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst-base/src/net/daily.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/previews.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/**, crates/hst-play/src/play/save_game.rs | after: B814
- [ ] **B814** (follow-up, high) 3D character previews broken everywhere: the character select's preview box (1P card) is empty, showing only the faint 1P watermark; the Challenge page's opponent box is empty light blue; and pressing Challenge on the home menu shows Carol's model floating over the Daily tile during the change of page. Likely since B813 (the tile turning into its page's title tab, 42d56db4), whose page change may leave the preview camera/target on the old page; bisect if not. Fix so every preview box (character select, Challenge, Gauntlet, team lobby) shows its model, sized to its box, and none draws on the home menu. Also check that Challenge's Match conditions panel follows the highlighted row (a shot showed the cursor on No. 2 vs Jun while the panel showed No. 1 Ashley). Check: shots of the character select, Challenge page and home menu mid-change of page, at 16:9 and 4:3; a test that would have caught it if one fits. | files: crates/hst/src/play/main_menu/previews.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_cards.rs, crates/hst/src/play/main_menu/home.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B826** (follow-up, normal) Gauntlet Setup's Offbeat Rules: First serve shows Random by default though 1P serves against the computer (every run); show 1P as the default and let Random really draw among the players on court, as Play's First serve does since B818 | files: crates/hst/src/play/main_menu/gauntlet/run_rules.rs, crates/hst/src/play/main_menu/gauntlet/tests_rules.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
