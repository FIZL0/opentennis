# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F132** Use the monochrome UI icons from ui_icons.rs (Tex::UiIcons) across deeper menus: add crisp single-color icons to the mobile Settings pill (gear), Online Lobby top bar pills (Copy link icon, Public/Private lock/globe, Online/Settings), Character Select badges (Favorite star, Costume shirt), and Umpire picker (Voice speaker), matching context/ui-icon-concepts/07-menu-monochrome-icons.jpg. Verify with menu/lobby/settings_pill tests and HST_MENU screenshots. | files: crates/hst/src/play/main_menu/settings_pill.rs, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/umpire_picker.rs, crates/hst/src/play/main_menu/roster.rs | after: F131
- [ ] **F130** Touchscreen shot button icons (Topspin, Slice, Lob, Replay) matching in-game hit FX colors and PS Square pink in touch_pad.rs and web/touch.js; verify with touch_pad tests, webcheck, and HST_TOUCH=1 match screenshot | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/assets/touch/**, web/touch.js, web/sw.js, web/touch/** — Also add the 03-touch top-bar utility/emote icons in match mode (Pause rounded bars, Camera video cam, L1 Cheer golden smiling sparkle face, R1 Taunt coral grumpy/sweat face) to touch_pad.rs and web/touch.js — Finalized 192x192 transparent RGBA shot PNGs are ready in context/ui-icon-concepts/touch/{topspin,slice,lob,replay}.png (distinct ball positions, exact hit-FX colors: Topspin #7070FD blue-indigo, Slice #FE600F orange-red, Lob #13FD12 bright green, Replay #FF78E6 PS Square pink; neon rim at radius 83/96 so 115.6% / -7.8% offset aligns the rim cleanly on the button circle while letting outer glow feather softly). Copy them into crates/hst/assets/touch/ (embedded native-only with #[cfg(not(target_arch = "wasm32"))]) and web/touch/ (and add to SHELL in web/sw.js). Show shot art in match mode following the bound action word (and preview all 4 in Edit Touch Layout) with the bold label tucked in the lower ~12% shelf; keep classic ✕ ○ □ △ glyphs on regular menus. For the top row in match mode, render crisp icon-only frosted pills matching context/ui-icon-concepts/03-touch-hud-mockup.jpg (Pause bars, Camera camcorder, L1 golden smiling Cheer face with sparkles, R1 coral grumpy Taunt face with sweat drop) via tiny_skia in touch_pad.rs and inline SVG in web/touch.js; keep text labels on menus/pause. Note Bevy's 16-param limit on touch_pad::draw (group queries into a SystemParam if needed).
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
- [ ] **B1076** (follow-up, normal) Find a lobby tile's online lines (No open lobbies right now, Looking for open lobbies...) shortened so they fit beside the tile icon on one line at desktop and phone sizes, like F131's taglines (extend clubhouse taglines_fit_beside_their_icons to cover them) | files: crates/hst/src/play/main_menu/clubhouse/lobby_count.rs, crates/hst/src/play/main_menu/clubhouse/tests_find_kept.rs | after: F131
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
