# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F134** (follow-up, high) Pause screen layout fixes (user phone shot context/notes/uploads/20261210-102605-IMG_2934.PNG): (1) court banner's Speed/Bounce dots are tiny and the strip stops short: scale the condition row up and stretch Speed/Bounce to the banner's right edge; (2) the black strip behind it looks scuffed: clean edges, same width as the banner; (3) move the court banner + menu box + match-condition chips higher on screen; (4) 'Match conditions' label and chips are tiny: bigger; (5) stats board header: '1P'/'COM'/tier text and player names are tiny, make them readable; (6) stats numbers not centered in their columns: center them; (7) player names in the top score panel not centered under their portraits: center them; (8) top-left pill draws 'Paused' over 'Resume': show one. Check: --shot of the pause screen at 19.5:9 and 16:9, side by side with the upload, all eight fixed, nothing overlapping. | files: crates/hst-play/src/play/conditions_art.rs, crates/hst-play/src/play/match_stats/pause_board.rs, crates/hst-play/src/play/match_stats/board.rs, crates/hst-play/src/play/match_stats/cells.rs, crates/hst/src/play/menu.rs, crates/hst/src/play/main_menu/pause.rs
- [ ] **F134a** (follow-up, high) Pause screen left side (shot context/notes/uploads/20261210-102605-IMG_2934.PNG): court banner's Speed/Bounce dots bigger and reaching the banner's right edge; clean the scuffed black strip behind them; move banner + menu + chips higher; bigger 'Match conditions' label and chips; top-left pill shows 'Paused' over 'Resume', show one. Check: --shot at 19.5:9 and 16:9 vs the upload. | files: crates/hst-play/src/play/conditions_art.rs, crates/hst/src/play/menu.rs, crates/hst/src/play/main_menu/pause.rs
- [ ] **F133** Glossy PNG top-row pills, virtual joystick, and touch menu buttons (split into F133a, F133b) | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/assets/touch/**, web/touch.js, web/sw.js, web/touch/**
- [ ] **F133a** Use the finalized glossy PNG top-row pills and virtual joystick from context/ui-icon-concepts/touch/ in touch_pad.rs, web/touch.js and web/sw.js (preview: context/ui-icon-concepts/09-touch-full-pack-preview.png): copy pill_pause.png, pill_camera.png, pill_cheer.png, pill_taunt.png, pill_chat.png (208x96, ~6px outer glow margin), stick_base.png (256x256 frosted 8-notch ring) and stick_knob.png (128x128 glossy dome) into crates/hst/assets/touch/ (embedded native-only) and web/touch/ (and add to SHELL in web/sw.js); replace the flat match top-row pill icons, web chat button, and plain white StickNode/stick circles with these PNGs (keep text labels on pause/menu rows). Verify with touch_pad tests, tools/webcheck.sh, and HST_TOUCH=1 match and edit screenshots. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/assets/touch/**, web/touch.js, web/sw.js, web/touch/** — Updated pill_*.png in context/ui-icon-concepts/touch/ to the crystal-glass 03-touch-hud-mockup style (208x96, 3px outer shadow margin).
- [ ] **F133b** Use the finalized glossy PNG touch menu face buttons from context/ui-icon-concepts/touch/ in touch_pad.rs, web/touch.js and web/sw.js (preview: context/ui-icon-concepts/09-touch-full-pack-preview.png): copy menu_ok.png, menu_back.png, menu_page.png, menu_card.png, menu_favorite.png, menu_voice.png, menu_cpu.png, menu_delete.png and menu_reset.png (192x192, same 83/96 -> 115.6% / -7.8% rim alignment and lower ~12% label shelf as topspin/slice/lob/replay) into crates/hst/assets/touch/ (embedded native-only) and web/touch/ (and add to SHELL in web/sw.js); in menu mode (!play && !editing), when a face button has a non-empty action label, show its matching PNG (South -> menu_ok, East -> menu_back, West -> menu_delete for Remove else menu_page, North -> menu_favorite for Favorite, menu_voice for Hear voice, menu_delete for Delete, menu_cpu for Add COM/Open Seat/To COM, menu_reset for Reset to defaults, else menu_card; keep classic symbol when empty). Verify with touch_pad tests, tools/webcheck.sh, and HST_TOUCH=1 menu screenshots. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/assets/touch/**, web/touch.js, web/sw.js, web/touch/** | after: F133a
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
- [ ] **V11a1** Release 2.5.0: the rest of V11: the rest of V11a — cancelled after 1 min: its work is on wip/V11a1, go on from there | after: all | held: yes | moved: yes
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
