# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1146** Camera on the receiver is wrong right after a game ends (user: 'right after that the game receiver camera is not right'), iOS 2.5.0, stage 9 / court 9 singles. Bug report context/notes/uploads/20261211-172920-bug-report-20261211-222909.zip (recordings + log, ~22:28-22:29 UTC). Replay the last recording, find the shot after the game ends that frames the receiver (cutaway or match camera), compare it with the original at the same moment over PINE, fix it to match by eye. Check: --shot at that moment next to tools/screenshot.sh of the original. | files: crates/hst-play/src/play/cutaway.rs, crates/hst-play/src/play/cutaway/**, crates/hst-play/src/play/camera.rs, crates/hst-play/src/play/alt_camera.rs
- [ ] **B1145** Ball looks dim in a match on iOS 2.5.0 (stage 9 / court 9, hst_hd pack on, shading off, shadows low, 67% scale; bug report context/notes/uploads/20261211-172832-bug-report-20261211-222819.zip has the recordings). Find why the ball draws darker than the original on that court (lighting/shade map or the hst_hd ball texture), fix it. Check: --shot of a rally on court 9 next to tools/screenshot.sh of the original, ball brightness matches by eye. | files: crates/hst-base/src/gs.rs, crates/hst-play/src/play/**
- [ ] **B1144** Pause menu's settings pages show the touch-controls options; hide them there (they only belong in the main menu's Settings). Seen on iOS 2.5.0, bug report context/notes/uploads/20261211-172832-bug-report-20261211-222819.zip. Check: open pause → settings on a touch build, no touch-controls rows; main menu Settings still has them. | files: crates/hst/src/play/menu.rs, crates/hst/src/play/main_menu/options.rs
- [ ] **F147** Touch roster: the grid shows no character info until a face is tapped. Today a phone's card shows the hovered/first character's band (thumbnail, stats, pills) even with the grid at the top, so it reads as already picked. Change: on touch, the card's top band stays folded (slim strip, empty/'Tap a player') until the player taps a face; the tap shows that character's band and a Confirm button on the card; only Confirm picks (taps on another face just preview it). Pad/keyboard flow unchanged. Check: roster touch tests (tap shows info + Confirm, no pick until Confirm, nothing shown before a tap at scroll top), a phone-size --shot before/after. | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/** | test: roster
- [~] **B1093a1** Check on a phone (iOS or Android) that the first point, first smash…: the rest of B1093a | files: crates/hst-play/src/play/touch_pad.rs, crates/hst-play/src/play/ceremony.rs, crates/hst-base/src/mid_match_load.rs BLOCKED: shelved: Done and committed on task/B1093a1 (reproduced and fixed on desktop with the touch pad on); the gate only fails on F135's clippy lint (touch_back_tests.rs:69): waits on F135 (asked 2026-12-10 17:21)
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
- [~] **F129** (follow-up, normal) Deploy the cloud save server's signed-uploads check (`npx wrangler deploy` in tools/cloud-save) once a release after 2.3.0 that signs uploads is out; deploying earlier stops older game versions saving to the cloud | files: tools/cloud-save/wrangler.toml | after: F128 BLOCKED: (until version:2.3.1) Waits for a game release after 2.3.0 that signs cloud saves; deploying earlier stops 2.3.0 players saving to the cloud
- [~] **F137** (follow-up, normal) Drop the Classic touch layout (the diamond of face buttons) entirely, decided by the user 2026-12-10: Standard (the curve) becomes the only on-screen pad layout with no setting to go back. Remove the Touch Layout row from Settings > Touch Controls (options.rs TouchLayout: label, help text, Standard/Classic words), the touch_classic setting, the touch_pad::CLASSIC flag and Layout::of's classic branch, and the tests' classic loops. An old settings.txt line touch_layout = classic is read and ignored (loads as Standard) and is no longer written. The browser pad (web/touch.js) is not part of this task. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/step_sys.rs | after: F133a | test: touch_pad BLOCKED: (after B1093a1) Done and committed on task/B1093a1; the gate only fails on F135's clippy lint (touch_back_tests.rs:69): waits on F135
- [ ] **V11a1** Release 2.5.0: the rest of V11: the rest of V11a — cancelled after 1 min: its work is on wip/V11a1, go on from there | after: all | held: yes | moved: yes
- [ ] **B1140** (follow-up, normal) Key legend's first showing in a match draws its new key pictures a frame late: the very first pause of a match shows the bottom key strip with faded/missing keys for one frame (later pauses are fine, the pictures are cached). Make the legend's chips show on the frame they are first made. Found in B1139's frame captures (context/B1139/after5). | files: crates/hst-play/src/play/legend.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
