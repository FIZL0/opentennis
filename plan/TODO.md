# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1065** (follow-up, high) Emotes: starting an emote while holding the stick back snaps the player instantly into the emote pose (and back out), no blend. User report ~/.local/share/hst/bug-reports/bug-report-20261209-191042.zip (build fbf4f94; newest recordings/*.hstrec should hold it). Reproduce from the recording, then blend the drawn body into and out of the emote over a few frames like other motion changes. Draw-side only: sim, RNG and match timing untouched, replay tests stay bit-exact. Check: side-by-side --shot frames at the emote start, holding back vs neutral, show no one-frame jump. | files: crates/hst-play/src/play/emote.rs, crates/hst-play/src/play/look.rs
- [ ] **B1064** Instant replay: the game/set-won jingle (and its BGM fade) plays at the point's verdict, so on a point that gets an instant replay it is heard before/during the replay. Hold it until the replay ends and play it then (no replay: unchanged timing). Presentation only: must not touch the sim RNG or match timing. Check: a game-winning point that replays, the jingle starts after the replay, not under it; a test in instant_replay or play covers the hold. | files: crates/hst-play/src/play.rs, crates/hst-play/src/play/instant_replay.rs
- [ ] **F118** New logos and app icons from the user's art (~/Downloads/Gemini_Generated_Image_*.png): tsad = OpenTennis wordmark logo for the splash/start page and website; l4b = the normal app icon (web, desktop window/exe, iOS, Android, macOS, Linux); 8l7 = flat one-colour icon for themed/tinted icons (Android 13+ monochrome; iOS tinted where buildable). Replace the old logo.svg/icon.svg art. Check: thumbnails of each output, cargo build of hst. | files: web/**, crates/hst/assets/**, crates/hst/icon/**, crates/hst/build.rs, crates/hst/src/main.rs, crates/hst/src/play/main_menu/splash.rs, crates/hst-base/src/start_page.rs, tools/apk.sh, tools/ios-ipa.sh, tools/macos-app.sh, tools/build.sh, tools/linux-aarch64.sh, art/** | split-by: 2026-12-09T19:14:38Z
- [ ] **B1063** Post-point dissolve into the player close-up: the court keeps playing live while it fades out, so the player's reaction animation visibly starts in the court view before the camera changes (user 2026-12-09). Freeze the court instead: hold its last frame from the cut's tick (keep the copying pass on while the court shows in the post-point phase, as the cut back to the court already does with the close-up's last frame) and fade that still picture out over TICKS. Check: a test that the dissolve out of the court uses a held frame, not a live second camera; side-by-side shot at the cut shows no reaction pose on the court picture. | files: crates/hst-play/src/play/cutaway_dissolve.rs
- [ ] **B1062** Instant replay: on mod courts, a replay camera angle can sit behind/inside scenery so the play is hidden (user bug report 2026-12-09, singles on gag_c16_tvstudio; zip /home/ryha/.local/share/hst/bug-reports/bug-report-20261209-190638.zip, match-debug 2026-12-09_19-06-07.txt; replay it with HST_REPLAY on the newest .hstrec). Find which replay pick is blocked; when the court is a mod, ray-test eye->ball (and players) against the court mesh and fall back to the next unblocked pick/the match camera. Stock courts must pick exactly as now and the sim RNG must not change. Check: before/after --shot of the blocked replay frame on the TV studio court, plus a test that a blocked eye is rejected and stock courts are untouched. | files: crates/hst-play/src/play/instant_replay/cut.rs, crates/hst-play/src/play/own_camera.rs, crates/hst-play/src/play/cutaway.rs, crates/hst-play/src/play/instant_replay/cut_tests.rs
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
- [ ] **B1055** (follow-up, low) Measure fat LTO with one codegen unit for the release build on a machine with memory to spare: size and CPU ms/frame against the trimmed-features build (B1045's link was killed at ~8-9 GB) | files: Cargo.toml | after: B1045 — your answer (DECIDE Let opentennis runner programs use 16 GB each, so the fat-LTO build test can finish? [Yes (recommended) / No, drop it]): Yes: proc_max_gb raised to 16 in runner.local.toml; rerun the fat-LTO vs trimmed release build measurement — your answer (DECIDE Pause all agent runs ~15 min so the opentennis fat-LTO test build can finish (needs 11+ GB free)? [Yes, reopen when paused (recommended) / No, drop the measurement]): Yes, reopen when paused
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
