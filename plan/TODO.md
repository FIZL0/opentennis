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

- [~] **B1037** (follow-up, normal) Cloud colours write only when they change, and the mesh bind-group cache (PortMaster bind-groups patch) runs on GL ES only; compare a match's frames with and without it and its frame time on desktop and Android (R23 journal, patch 2) | files: crates/hst/src/main.rs, third_party/bevy_pbr/src/render/mesh.rs BLOCKED: DECIDE: B1037 landed only part of its work "Cloud colours write only when they change, and the mesh bind-group…", and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done] (asked 2026-12-09 04:30)
- [ ] **B1045** (follow-up, normal) Audit trimming Bevy features and fat LTO with one codegen unit for release builds on desktop, Android and iOS: size and speed A/B, full menu and match run; panic=abort stays out because mods run under catch_unwind (R23 journal, build.sh) | files: Cargo.toml, crates/hst/Cargo.toml
- [ ] **F117** (follow-up, normal) Net-lob defence for the bot playstyles: a bot that comes in at the net chases lobs (concept/human-bot, after F112). A lob over its head reads as no meet and it stands still at the net, so the stock CPU lobs it every time (Serve-and-volley Ace 18–170 in 12 matches). Read a ball that will pass over its reach before bouncing, turn and run back to meet it after the bounce (or smash it when it can reach); a first try in F112 that only moved it toward the post-bounce meet spot didn't help (hands still wait for a volley at the contact line). Check: Serve-and-volley Ace wins at least 40% of its points against the stock CPU over 12 seeded matches; the other styles don't lose ground. Concept: code only on concept/human-bot. | files: crates/hst-sim/src/bot/**, crates/hst-play/tests/bot_style.rs | after: F112 | test: bot_
- [ ] **B1051** (follow-up, normal) Post-point reactions with the game's own replay coming: the original (PCSX2 slot 4, replay forced at the point's end) runs no live reactions and skips the doubles team-reaction draw while its replay flag is set; ours reacts live (motions + shared-generator draws) and B1034 only mutes the voice. Port the original's behaviour (sim: reaction start, team_reaction draw, replay's post-point camera at the reactions' 5th frame is still replay_camera's, and reaction_voices::step is unordered against cutaway::step) and prove it against a recording. | files: crates/hst-play/src/play.rs, crates/hst-play/src/play/reaction_voices.rs, crates/hst-play/src/play/cutaway.rs | after: B1034 — Also: the replay's frame-5 view test reuses the live verdict (LiveViews, B1034); once the live post-point stops reacting, run the view test in the replay against the camera the original uses there and drop LiveViews.
- [ ] **B1052** (follow-up, normal) Instant replay start cuts all sounds like the original: it keys off every sounding voice (crowd, court, emotes, umpire) and drops pending sequences 5 frames (□) / 15 frames (own replay) after the replay's set-up; ours (B1034) cuts only reaction lines, at start. Compare on PCSX2 slot 4 (context/b1034/probe.py). | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/reaction_voices.rs, crates/hst-base/src/audio.rs | after: B1034
- [ ] **B1053** (follow-up, low) Leave the built-in SDL3 out of the system-sdl2 build: a default sdl3 feature in hst-base, with hst and hst-play passing it through, so PortMaster builds skip compiling SDL3 (B1042 still builds it) | files: crates/hst-base/Cargo.toml, crates/hst-base/src/sdl_pad.rs, crates/hst/Cargo.toml, crates/hst-play/Cargo.toml | after: B1042
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
