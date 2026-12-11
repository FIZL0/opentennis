# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **B1093a1** Check on a phone (iOS or Android) that the first point, first smash…: the rest of B1093a | files: crates/hst-play/src/play/touch_pad.rs, crates/hst-play/src/play/ceremony.rs, crates/hst-base/src/mid_match_load.rs BLOCKED: shelved: Done and committed on task/B1093a1 (reproduced and fixed on desktop with the touch pad on); the gate only fails on F135's clippy lint (touch_back_tests.rs:69): waits on F135 (asked 2026-12-10 17:21)
- [ ] **B1092** (follow-up, high) Instant replays: the moving tracking cameras (0x6, 0x8/0x9, 0x15 and the rest of the tracking pairs) jerk at every hit (user 2026-12-10, bug report context/notes/uploads/20261210-105410-bug-report-20261210-155403.zip, replays 1-3). Likely cause: show() frames the shot on reference frames that change subject at each hit with no blend: rc.roles (frames 19/20, last hitter and the one before) swap, and the coming record (frame 23, rc.next) moves on, so the aim snaps from one player to the other. Confirm by a --shot frame sheet across a hit, then smooth it: when a referenced frame's subject changes inside one shot, ease the camera's eye and aim from the old to the new over ~0.3-0.5 s (or ease the frame itself), drawn frames not ticks so slow motion stays smooth. Cuts between shots stay cuts. Presentation only: no sim RNG or match timing change; replay tests stay as they are. Check: a test that the replay camera's aim moves less than a set angle per drawn frame within one shot, and a --shot sheet across a hit shows no jump. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-sim/src/cutaway.rs | after: B1086
- [ ] **B1090** (follow-up, high) Tournament setup screen broken at Menu Size 150% (split into B1090a, B1090b) | files: crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu.rs
- [ ] **B1090a** (follow-up, high) Tournament setup at Menu Size 150%: the Courts dropdown lists 'Review the match conditions on...' x4 and '1 set, 2 sets,' instead of court names, and the Courts value is cut to 'Random each ro...' though the row has room (photo: context/notes/uploads/20261210-104850-image.png). Fix both for every menu size; check the other Settings-style dropdowns at 150%. Check: --shot of tour setup with menu_size = 150 at 1080p, plus a test that the Courts choices are court names. | files: crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/options.rs
- [ ] **B1086** (follow-up, high) Instant replays: stop using the fixed tracking cameras 0xe, 0xf and 0x10 (user 2026-12-10: bug reports 20261210-153355 and -153449, replay 4 held 0x10 and replay 7 held 0xf for ~7 s, missing the play, then jerked to the close-up 0x26 at the winning hit). Where ReplayPicks::tracking would pick one, use the pair's other camera, or the moving tracking camera 0x8 (0x9 with more than two players) when both are fixed. Remove the fixed-shot special cases that then go dead (pick_starts' tracking_fixed hold-off, the feel test's skip). Presentation only: no sim RNG or match timing change. Check: the replay feel/hold tests pass, and a --shot sheet of a replay that used to open on 0xf now tracks the ball and cuts to the close-up without a hard jump. | files: crates/hst-sim/src/cutaway.rs, crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/replay_camera/hold.rs, crates/hst-play/src/play/replay_camera/feel.rs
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
