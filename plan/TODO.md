# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1142** (follow-up, high) Instant replay static camera shot still looks wrong after B1014 (user 2026-12-11). Record the original's replays in PCSX2 until the still/static shot shows up several times (both ends, different courts); screenshot each beside ours at the same moment into context/ and fix our static shot's eye, aim, framing and when it is chosen until it matches by eye. Journal the pairs. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/replay_camera/**, crates/hst-play/src/play/instant_replay.rs
- [ ] **F147** Touch roster: the grid shows no character info until a face is tapped. Today a phone's card shows the hovered/first character's band (thumbnail, stats, pills) even with the grid at the top, so it reads as already picked. Change: on touch, the card's top band stays folded (slim strip, empty/'Tap a player') until the player taps a face; the tap shows that character's band and a Confirm button on the card; only Confirm picks (taps on another face just preview it). Pad/keyboard flow unchanged. Check: roster touch tests (tap shows info + Confirm, no pick until Confirm, nothing shown before a tap at scroll top), a phone-size --shot before/after. | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/** | test: roster
- [ ] **B1141** (follow-up, high) Match screen top bar still changes size when switching Singles/Doubles (or another submenu choice) — user 2026-12-11, after B1116 was ticked. The top bar's height and the title plaque's size must stay identical across every submenu of a screen; only content changes. Find why B1116's fix didn't hold (read its journal; its layout test likely measures the wrong node or only the settled state, not the frames during the switch). Fix for Match first, then recheck the other screens B1116 listed. Check: a layout test that samples the top bar rect on every frame through a Singles→Doubles switch and fails on any change; phone-size and 16:9 --shot sequences of the switch. | files: crates/hst/src/play/main_menu/match_panel.rs, crates/hst/src/play/main_menu/title_bar.rs, crates/hst/src/play/main_menu/tabs.rs, crates/hst/src/play/main_menu/slide.rs, crates/hst/src/play/main_menu/settings_pill.rs, crates/hst/src/play/main_menu/tests/layout.rs
- [ ] **F145a** Android: mark the app as a game so launchers and frontends file it…: the rest of F145 | files: tools/apk.sh
- [ ] **B1139** Pause menu flashes a stale picture for one frame when opened: the first frame after pausing shows an old version of the pause menu (likely last pause's leftover board/box or pooled UI not yet rebuilt) before the current one. Make the first drawn frame the current pause menu only: build or hide everything before it shows, never draw last time's. Check: pause, resume, change score/state, pause again; frame-step a --shot capture of the first paused frame and compare with the second (must match); add a test that the pause UI's first frame comes from this pause's state. | files: crates/hst/src/play/menu.rs, crates/hst/src/play/menu/**, crates/hst-play/src/play/match_stats/pause_board.rs, crates/hst-play/src/play/match_stats/board.rs, crates/hst-base/src/ui_pool.rs
- [ ] **T164a1** Test runs of hst (HST_BG or --shot) are silent (HST_AUDIO=1 turns…: the rest of T164a | files: crates/hst/src/main.rs, tools/shot.sh, tools/bench.sh
- [ ] **T164** Test game windows open hidden, muted and small (split into T164a, T164b) | files: crates/hst/src/main.rs, tools/shot.sh, tools/pcsx2-hst.sh, tools/bench.sh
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
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
