# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1072a** Menu buttons drawn as plain pills (e.g. Continue's Delete tab on the…: the rest of B1072 | files: crates/hst/src/play/main_menu/look.rs, crates/hst/src/play/main_menu/continue_screen.rs, crates/hst/src/play/main_menu/names.rs, crates/hst/src/play/main_menu/osk.rs, crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/online/code_page.rs, crates/hst/src/play/main_menu/legend.rs
- [ ] **B1070** Continue cards show the wrong costume on player faces: save_faces/save_who in continue_screen.rs bake each player's character but ignore the save's setup.outfits, so a player who picked a costume shows the default one. Bake and draw each face with its saved outfit (previews.rs), as character select does. Check: a test in continue_list_tests.rs that a save with outfits [2,1] asks previews for those outfits; shot of the Continue screen matches the costumes picked. | files: crates/hst/src/play/main_menu/continue_screen.rs, crates/hst/src/play/main_menu/previews.rs, crates/hst/src/play/main_menu/continue_list_tests.rs | test: continue
- [ ] **B1069** Save and Quit leaves a long black screen (user 2026-12-09): after picking Save and Quit in a match, the screen stayed black for a long time before the menu came back. Find what takes the time between the pick and the menu (the save write itself, or tearing down the match and loading the menu), and time each step in the log. Make it quick: write the save off the main thread and get back to the menu at once. Whatever wait is left gets an animated Saving... indicator, laid out for any aspect ratio, never a bare black screen. Check: a test or log timing showing the menu is back within about a second of the pick, and a --shot of the indicator | files: crates/hst-play/src/play/save_game.rs, crates/hst/src/play/main_menu/pause.rs, crates/hst/src/play/menu.rs
- [ ] **B1068** Pause menu: only the player who paused controls it, for the whole pause (user 2026-12-09: today other players take over after F108's half-second guard). The menu's own pointing hand is drawn in the pauser's colour (1P pink, 2P orange, 3P blue, 4P green); drop the second hand and the 'P2 paused' pill over the dialog; the top bar's 'Paused' becomes 'P2 paused' in that colour. Other seats' presses (pads, and keyboard/pointer when they belong to another seat) do nothing while paused; online the same seat lock. One person in the match: unchanged ('Paused', plain hand). Check: test that a non-pauser's ✕/up/down after 1 s don't move or choose; --shot with HST_PAUSE_BY=2 shows the orange hand and 'P2 paused' top left, no pill | files: crates/hst/src/play/menu.rs, crates/hst/src/play/menu/pauser.rs | test: pauser
- [ ] **F125** Build the option a person approves on concept K29's page: Pause screen shows match conditions: court banner (gold name, cyan surface, speed/bounce meters) and chips for every non-default rule (shot markers off, handicap, Offbeat rules) | files: crates/hst/src/play/menu.rs, crates/hst/src/play/menu/rules_tab.rs, crates/hst/src/play/main_menu/court_picker.rs — approved (https://claude.ai/artifact/Db166UdFcQvNxdoBuPsmtB): 1 · Banner above the menu, chips below it Recommended — Keep the top bar's sets/games as they are today (the original game's lettering, T1); the person hasn't picked T2/T3 yet. B1068 (pauser-coloured hand, 'P2 paused' corner) is separate; don't touch the corner text or the hand here. — Top bar: T2 (person 2026-12-09) replaces the earlier keep-T1 note. Redraw '1 set 4 games' in the court picker's lettering: the sets count and word in the banner's gold gradient, games in its cyan, dark outline, replacing the original sheet's red/yellow digits (see the concept page's T2 mock). Singular/plural as now; any aspect ratio.
- [~] **F112** Human-like CPU revival, concept round 3 (concept K15 option A, concept/human-bot; user 2026-12-08 brought it back after the 2026-12-03 drop): merge main into concept/human-bot (1000+ commits behind), then fix positioning, which the user says looks like running almost at random. Give the bot playstyles that set where it stands: Baseliner (recovers behind the baseline middle, rarely comes in), Serve-and-volley / net rusher (follows serve and approach shots to a proper net spot, splits there), All-court (baseline by default, comes in behind a deep or short-forcing ball), Counterpuncher (deep and central, gets everything back). Each style has a home spot per phase (serving, returning, rally, at net) that bisects the opponent's possible angles from where they are hitting. After every shot the bot heads back to its home spot, and it only leaves for the ball once its eyes have a read. No drifting toward noisy early guesses: the read error may change where it runs to, never send it wandering; memory may only nudge the home spot. Pick the style from the character (or a sensible default per character) and show it on the computer player's card at character select. Check: a headless test runs matches per style and asserts the bot sits near its home spot at each opponent contact (median distance under a threshold), baseliners stay deep and net rushers reach the net after approaching, and distance run per point is no more than about 1.3x the stock CPU's; journal the numbers. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end --blocked waiting on the user to play it. Stock CPU and the replay tests stay exact. | files: crates/hst-sim/src/bot/**, crates/hst-sim/tests/bot_*.rs, crates/hst/src/play/main_menu/brain.rs, crates/hst/src/play/main_menu/roster.rs | test: bot_ BLOCKED: concept round 3 on concept/human-bot: waiting on the user (asked 2026-12-09 02:37)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F117** (follow-up, normal) Net-lob defence for the bot playstyles: a bot that comes in at the net chases lobs (concept/human-bot, after F112). A lob over its head reads as no meet and it stands still at the net, so the stock CPU lobs it every time (Serve-and-volley Ace 18–170 in 12 matches). Read a ball that will pass over its reach before bouncing, turn and run back to meet it after the bounce (or smash it when it can reach); a first try in F112 that only moved it toward the post-bounce meet spot didn't help (hands still wait for a volley at the contact line). Check: Serve-and-volley Ace wins at least 40% of its points against the stock CPU over 12 seeded matches; the other styles don't lose ground. Concept: code only on concept/human-bot. | files: crates/hst-sim/src/bot/**, crates/hst-play/tests/bot_style.rs | after: F112 | test: bot_
- [ ] **F128** (follow-up, normal) Cloud save server: require a signature on uploads too (like the website's Wipe), so nobody who knows an account's public ID can overwrite its cloud save; the game signs each upload with the account key and the server checks it | files: tools/cloud-save/worker.js, tools/cloud-save/test.mjs, crates/hst-base/src/net/cloud_save.rs, crates/hst-base/src/net/cloud_save_tests.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
