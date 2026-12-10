# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F133** Use the finalized glossy transparent PNG assets in context/ui-icon-concepts/touch/ for the touchscreen top-row pills, virtual joystick, and every touch menu button in touch_pad.rs, web/touch.js and web/sw.js (preview: context/ui-icon-concepts/09-touch-full-pack-preview.png). Copy all 16 new PNGs into crates/hst/assets/touch/ (embedded native-only with #[cfg(not(target_arch = "wasm32"))]) and web/touch/ (and add to SHELL in web/sw.js): (1) Top-row pills (208x96, ~6px outer glow margin): pill_pause.png, pill_camera.png, pill_cheer.png (L1), pill_taunt.png (R1) replace the flat tiny_skia/SVG match top-row icons, and pill_chat.png styles web/touch.js [data-chat]; keep text pills on pause/menu rows. (2) Virtual joystick: stick_base.png (256x256 frosted 8-notch ring) and stick_knob.png (128x128 glossy glass dome) replace the plain white StickNode::Base/Knob and .base/.knob circles in match, menu, and Edit Touch Layout. (3) Touch menu face buttons (192x192, exact same 83/96 -> 115.6% / -7.8% rim alignment & lower ~12% label shelf as topspin/slice/lob/replay): in menu mode (!play && !editing), when a face button has a non-empty action label, show its matching glossy PNG with the dynamic label underneath: k=0 (South) -> menu_ok.png; k=1 (East) -> menu_back.png; k=2 (West) -> menu_delete.png for Remove else menu_page.png; k=3 (North) -> menu_favorite.png for Favorite, menu_voice.png for Hear voice, menu_delete.png for Delete, menu_cpu.png for Add COM/Open Seat/To COM, menu_reset.png for Reset to defaults, else menu_card.png (keep classic subtle symbol when a face button has an empty menu label so touch_pad_blank_tests stays intact). Verify with touch_pad tests (mapping + PNG decode checks), tools/webcheck.sh, and HST_TOUCH=1 screenshots of a match, Edit Touch Layout, Clubhouse main menu, Character Select, and Umpire picker. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/assets/touch/**, web/touch.js, web/sw.js, web/touch/**
- [ ] **F133a** Use the finalized glossy PNG top-row pills and virtual joystick from context/ui-icon-concepts/touch/ in touch_pad.rs, web/touch.js and web/sw.js (preview: context/ui-icon-concepts/09-touch-full-pack-preview.png): copy pill_pause.png, pill_camera.png, pill_cheer.png, pill_taunt.png, pill_chat.png (208x96, ~6px outer glow margin), stick_base.png (256x256 frosted 8-notch ring) and stick_knob.png (128x128 glossy dome) into crates/hst/assets/touch/ (embedded native-only) and web/touch/ (and add to SHELL in web/sw.js); replace the flat match top-row pill icons, web chat button, and plain white StickNode/stick circles with these PNGs (keep text labels on pause/menu rows). Verify with touch_pad tests, tools/webcheck.sh, and HST_TOUCH=1 match and edit screenshots. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/assets/touch/**, web/touch.js, web/sw.js, web/touch/**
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
