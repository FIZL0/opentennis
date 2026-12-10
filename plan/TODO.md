# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F132** Use the monochrome UI icons from ui_icons.rs (Tex::UiIcons) across deeper menus: add crisp single-color icons to the mobile Settings pill (gear), Online Lobby top bar pills (Copy link icon, Public/Private lock/globe, Online/Settings), Character Select badges (Favorite star, Costume shirt), and Umpire picker (Voice speaker), matching context/ui-icon-concepts/07-menu-monochrome-icons.jpg. Verify with menu/lobby/settings_pill tests and HST_MENU screenshots. | files: crates/hst/src/play/main_menu/settings_pill.rs, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/umpire_picker.rs, crates/hst/src/play/main_menu/roster.rs | after: F131
- [ ] **F131** Simple single-color white monochrome UI icons on the Clubhouse tiles and top-bar pills, plus shorter non-truncated Clubhouse tile descriptions: add a tiny_skia monochrome vector icon atlas (ui_icons.rs + Tex::UiIcons) matching context/ui-icon-concepts/07-menu-monochrome-icons.jpg and 08-main-menu-monochrome-icons.jpg (Match crossed rackets, Tournament trophy, Challenge star-medal, Gauntlet flame, Daily calendar, Continue play-bookmark, Find a lobby globe-signal, Mods wrench-sparkle, Update arrow, Settings gear, Profile user, Online wifi, Donate heart, Quit exit door, plus Copy Link, Favorite star, Voice speaker, Costume shirt for deeper menus); draw crisp single-color translucent-white (~38-42% alpha) icons on the right of each Clubhouse tile (keeping clear of the title/tagline text) and crisp white/ink icons left of each Clubhouse top-bar pill label; rewrite Clubhouse tile taglines in clubhouse/tiles.rs to be shorter and simpler so none clip or truncate with ellipses at desktop or phone widths. Verify with clubhouse tests and HST_MENU=main screenshots at 16:9 and phone sizes. | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/render.rs, crates/hst/src/play/main_menu/ui_icons.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/clubhouse/switch.rs, crates/hst/src/play/main_menu/clubhouse/profile.rs, crates/hst/src/play/main_menu/clubhouse/layout.rs, crates/hst/src/play/main_menu/clubhouse/tests.rs
- [ ] **F130** Touchscreen shot button icons (Topspin, Slice, Lob, Replay) matching in-game hit FX colors and PS Square pink in touch_pad.rs and web/touch.js; verify with touch_pad tests, webcheck, and HST_TOUCH=1 match screenshot | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/assets/touch/**, web/touch.js, web/sw.js, web/touch/** — Also add the 03-touch top-bar utility/emote icons in match mode (Pause rounded bars, Camera video cam, L1 Cheer golden smiling sparkle face, R1 Taunt coral grumpy/sweat face) to touch_pad.rs and web/touch.js
- [ ] **V11a1** Release 2.5.0: the rest of V11: the rest of V11a | held: yes — cancelled after 1 min: its work is on wip/V11a1, go on from there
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
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
