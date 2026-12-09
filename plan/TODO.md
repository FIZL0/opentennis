# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **B1047** (follow-up, high) Instant replay camera choice, part 1 (black-box over PINE): probed the original's replay cameras on slot 5 (forced) and slot 4 (□), fitted the rules (journal 2026-12-09-b1029-replay-camera-choice), added the hold/close test (ignored until B1029a ports the rules) and the probe scripts. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/replay_camera/hold_tests.rs | after: B1025 BLOCKED: DECIDE: B1047 landed only part of its work "Instant replay camera choice, part 1 (black-box over PINE): probed…" (what landed: Replay camera probes, fitted rules and the hold/close test (), and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done] (asked 2026-12-09 02:41)
- [~] **F116** Build the option a person approves on concept K25's page: Concept page from R23's review of MonkeyX's 14 PortMaster patches (GitHub issue 10): one card per patch saying what it did, what it gains, the risk, and the recommendation (take / rework / advanced setting that can be turned off / skip), with an overall recommendation. The person picks which to implement; the build tasks wait for that OK. BLOCKED: waiting for your OK on https://claude.ai/artifact/XvdkgjgE7XszjYPKz8Wcez (asked 2026-12-09 01:24)
- [~] **F112** Human-like CPU revival, concept round 3 (concept K15 option A, concept/human-bot; user 2026-12-08 brought it back after the 2026-12-03 drop): merge main into concept/human-bot (1000+ commits behind), then fix positioning, which the user says looks like running almost at random. Give the bot playstyles that set where it stands: Baseliner (recovers behind the baseline middle, rarely comes in), Serve-and-volley / net rusher (follows serve and approach shots to a proper net spot, splits there), All-court (baseline by default, comes in behind a deep or short-forcing ball), Counterpuncher (deep and central, gets everything back). Each style has a home spot per phase (serving, returning, rally, at net) that bisects the opponent's possible angles from where they are hitting. After every shot the bot heads back to its home spot, and it only leaves for the ball once its eyes have a read. No drifting toward noisy early guesses: the read error may change where it runs to, never send it wandering; memory may only nudge the home spot. Pick the style from the character (or a sensible default per character) and show it on the computer player's card at character select. Check: a headless test runs matches per style and asserts the bot sits near its home spot at each opponent contact (median distance under a threshold), baseliners stay deep and net rushers reach the net after approaching, and distance run per point is no more than about 1.3x the stock CPU's; journal the numbers. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end --blocked waiting on the user to play it. Stock CPU and the replay tests stay exact. | files: crates/hst-sim/src/bot/**, crates/hst-sim/tests/bot_*.rs, crates/hst/src/play/main_menu/brain.rs, crates/hst/src/play/main_menu/roster.rs | test: bot_ BLOCKED: concept round 3 on concept/human-bot: waiting on the user (asked 2026-12-09 02:37)
- [~] **F111** Build the option a person approves on concept K24's page: Gauntlet: one consistent page for Singles and Doubles, clear run in progress, no Characters pill | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/legend.rs — approved (https://claude.ai/artifact/GgcdWni25CnduysYXgWRoK): A BLOCKED: DECIDE: F111 landed only part of its work "Build the option a person approves on concept K24's page: Gauntlet…" (what landed: Gauntlet: Singles and Doubles are tabs on one page, ladder b; repair the merge into main: main's new Gauntlet COM-partner ), and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done] (asked 2026-12-09 03:06)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B1034** (follow-up, normal) Instant replay: the server's celebration voice plays twice (user 2026-12-09, follow-up of B1025): once live and again in the replay's post-point, or twice within the replay. Compare the replay's sound cues (reaction voices, crowd) with the original's □ replay on PCSX2 slot 4 and play each cue as the original does. Presentation only: no sim RNG or match timing change. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/reaction_voices.rs
- [ ] **B1037** (follow-up, normal) Cloud colours write only when they change, and the mesh bind-group cache (PortMaster bind-groups patch) runs on GL ES only; compare a match's frames with and without it and its frame time on desktop and Android (R23 journal, patch 2) | files: crates/hst/src/main.rs, third_party/bevy_pbr/src/render/mesh.rs
- [ ] **B1039** (follow-up, normal) Keep linked GL programs on disk by default on the GL ES path (game data folder), delete other builds' files, so the first match of a launch stops freezing on Mali (R23 journal, patch 4) | files: third_party/wgpu-hal/src/gles/device.rs, crates/hst/src/main.rs
- [ ] **B1042** (follow-up, normal) Read pads through the system's SDL2 behind a system-sdl2 Cargo feature, SDL3 stays the default (PortMaster sdl2-pads; R23 journal, patch 11) | files: crates/hst-base/src/sdl_pad.rs, crates/hst-base/Cargo.toml
- [ ] **B1044** (follow-up, normal) Keep the European disc's 60 Hz shot tables on disk: in the game data folder, keyed by archive, disc hash and solver version, checked for length and checksum, with a test that a cache hit equals a fresh rebuild (PortMaster traj-cache; R23 journal, patch 13) | files: crates/hst-sim/src/shot/powered/regen.rs
- [ ] **B1045** (follow-up, normal) Audit trimming Bevy features and fat LTO with one codegen unit for release builds on desktop, Android and iOS: size and speed A/B, full menu and match run; panic=abort stays out because mods run under catch_unwind (R23 journal, build.sh) | files: Cargo.toml, crates/hst/Cargo.toml
- [ ] **B1046** (follow-up, normal) Take MonkeyX's audio-frames (AUDIO_FRAMES sets the audio buffer), loading-screen (10 s real-time cap) and mali-wayland (EGL 1.4 Wayland) patches as they are (R23 journal, patches 1, 6, 8) | files: third_party/bevy_audio/src/audio_output.rs, crates/hst-play/src/mode.rs, third_party/wgpu-hal/src/gles/egl.rs | after: B1041 — Also waits on B1040 (mali-wayland needs kms-display's code first)
- [ ] **B1048** (follow-up, normal) A lone Quickplay lobby's look passes another lone lobby over for good after one unanswered ping (meant for listings whose host already left), so on a slow network two players who pressed Match together can stay in separate lobbies: skip it for that look only and try again on later looks (keep passing over for good only lobbies whose join failed); found in T153 | files: crates/hst-base/src/net/thread/merge.rs, crates/hst-base/src/net/thread/merge/tests.rs
- [ ] **F117** (follow-up, normal) Net-lob defence for the bot playstyles: a bot that comes in at the net chases lobs (concept/human-bot, after F112). A lob over its head reads as no meet and it stands still at the net, so the stock CPU lobs it every time (Serve-and-volley Ace 18–170 in 12 matches). Read a ball that will pass over its reach before bouncing, turn and run back to meet it after the bounce (or smash it when it can reach); a first try in F112 that only moved it toward the post-bounce meet spot didn't help (hands still wait for a volley at the contact line). Check: Serve-and-volley Ace wins at least 40% of its points against the stock CPU over 12 seeded matches; the other styles don't lose ground. Concept: code only on concept/human-bot. | files: crates/hst-sim/src/bot/**, crates/hst-play/tests/bot_style.rs | after: F112 | test: bot_
- [ ] **B1049** (follow-up, normal) Challenge and Daily Challenge: the orbit stage and photo stop at the safe zone like Gauntlet's did (B1032); draw them over m.grid.reach.out_to_window(m.grid.view) so they fill the window to its edges, content inside the view. Check: --shot on a phone-shaped window with HST_SAFE insets and at 21:9 | files: crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/daily_challenge/draw.rs
- [ ] **B1050** (follow-up, normal) At the first serve the change-camera hint, now at the instant replay hint's top-right spot (B1030), lies over the score panel's Sets/Games strip when that panel is on the right (4:3 and 21:9). Keep it in the replay hint's row style but clear of the panel: left of the strip, or under the panel's top block. Check with --shot at the first serve, 4:3 and 21:9. | files: crates/hst-play/src/play/camera_hint.rs, crates/hst-play/src/play/instant_replay/hints.rs | after: B1030
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
