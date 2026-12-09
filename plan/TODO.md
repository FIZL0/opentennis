# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **F112** Human-like CPU revival, concept round 3 (concept K15 option A, concept/human-bot; user 2026-12-08 brought it back after the 2026-12-03 drop): merge main into concept/human-bot (1000+ commits behind), then fix positioning, which the user says looks like running almost at random. Give the bot playstyles that set where it stands: Baseliner (recovers behind the baseline middle, rarely comes in), Serve-and-volley / net rusher (follows serve and approach shots to a proper net spot, splits there), All-court (baseline by default, comes in behind a deep or short-forcing ball), Counterpuncher (deep and central, gets everything back). Each style has a home spot per phase (serving, returning, rally, at net) that bisects the opponent's possible angles from where they are hitting. After every shot the bot heads back to its home spot, and it only leaves for the ball once its eyes have a read. No drifting toward noisy early guesses: the read error may change where it runs to, never send it wandering; memory may only nudge the home spot. Pick the style from the character (or a sensible default per character) and show it on the computer player's card at character select. Check: a headless test runs matches per style and asserts the bot sits near its home spot at each opponent contact (median distance under a threshold), baseliners stay deep and net rushers reach the net after approaching, and distance run per point is no more than about 1.3x the stock CPU's; journal the numbers. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end --blocked waiting on the user to play it. Stock CPU and the replay tests stay exact. | files: crates/hst-sim/src/bot/**, crates/hst-sim/tests/bot_*.rs, crates/hst/src/play/main_menu/brain.rs, crates/hst/src/play/main_menu/roster.rs | test: bot_ BLOCKED: concept round 3 on concept/human-bot: waiting on the user (asked 2026-12-09 02:37)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation
- [ ] **B1057** (follow-up, normal) Instant replay camera choice, part 2 (black-box over PINE, the rest of B1047): analyse the slot-4 □ capture (context/b1029/orig_ask4.txt, never analysed) and re-check asked (□/△) replays against the original after B1029b (rule from journal 2026-12-09-b1029-replay-camera-choice: serve shot from the toss to ~10 ticks after the serve, then straight to the closing shot); confirm on the original the inferred 0x5b→0x5c first-shot hand-over and whether its fast-forward advances the shot pick counters like our instant skip does; spot-check lets, double faults and a doubles point. Fit any difference into the director and add a test for asked replays. Presentation only: close, not 1:1 (user 2026-12-09). | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/replay_camera/asked_tests.rs | after: B1029b | test: asked_replay_opens_on_serve_then_closes

### Confirmations

### Follow-ups

- [ ] **F117** (follow-up, normal) Net-lob defence for the bot playstyles: a bot that comes in at the net chases lobs (concept/human-bot, after F112). A lob over its head reads as no meet and it stands still at the net, so the stock CPU lobs it every time (Serve-and-volley Ace 18–170 in 12 matches). Read a ball that will pass over its reach before bouncing, turn and run back to meet it after the bounce (or smash it when it can reach); a first try in F112 that only moved it toward the post-bounce meet spot didn't help (hands still wait for a volley at the contact line). Check: Serve-and-volley Ace wins at least 40% of its points against the stock CPU over 12 seeded matches; the other styles don't lose ground. Concept: code only on concept/human-bot. | files: crates/hst-sim/src/bot/**, crates/hst-play/tests/bot_style.rs | after: F112 | test: bot_
- [ ] **B1051** (follow-up, normal) Post-point reactions with the game's own replay coming: the original (PCSX2 slot 4, replay forced at the point's end) runs no live reactions and skips the doubles team-reaction draw while its replay flag is set; ours reacts live (motions + shared-generator draws) and B1034 only mutes the voice. Port the original's behaviour (sim: reaction start, team_reaction draw, replay's post-point camera at the reactions' 5th frame is still replay_camera's, and reaction_voices::step is unordered against cutaway::step) and prove it against a recording. | files: crates/hst-play/src/play.rs, crates/hst-play/src/play/reaction_voices.rs, crates/hst-play/src/play/cutaway.rs | after: B1034 — Also: the replay's frame-5 view test reuses the live verdict (LiveViews, B1034); once the live post-point stops reacting, run the view test in the replay against the camera the original uses there and drop LiveViews. — The spec is in research/journal/2026-12-09-b1051-own-replay-reactions/SPEC.md (measured on PCSX2 slot 4). The port also needs crates/hst-play/src/play/instant_replay/resume.rs and its replay-ends-where-live-left tests, because after the game's own replay the match must resume from the replay's post-point instead of the live one, or the players would react twice. — your answer (DECIDE B1051 landed only part of its work "Post-point reactions with the game's own replay coming: the original…" (what landed: spec: Spec for post-point reactions around the game's own in), and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done]): File the rest as a task
- [ ] **B1058** (follow-up, normal) Instant replays: □ while the game's own replay is coming is taken only on the tick the scoreboard's pause runs out, as the original does. The replay it starts then keeps the own-replay point's skips: no doubles team-reaction pick, and the instant-replay voice keys. Ours takes □ for all 7 ticks of the delay and drops the decision, so that replay draws the team pick and uses the plain keys. Spec: research/journal/2026-12-09-b1051-own-replay-reactions/SPEC.md R6, measured on PCSX2 slot 4 (context/b1051/run2/forcesq2.txt). | files: crates/hst-play/src/play/instant_replay.rs | after: B1051
- [ ] **B1059** (follow-up, normal) Instant replays: the finish banner ("Service Ace", "Return Ace", "Smash Ace", "Counter") and its sound show only in the game's own replay, not also in the live post-point before it, as the original does. Presentation, so check it by eye. Spec: research/journal/2026-12-09-b1051-own-replay-reactions/SPEC.md R1 (read from the original's logic; not yet seen in a capture). | files: crates/hst-play/src/play/popups.rs, crates/hst-play/src/play.rs | after: B1051
- [ ] **B1055** (follow-up, low) Measure fat LTO with one codegen unit for the release build on a machine with memory to spare: size and CPU ms/frame against the trimmed-features build (B1045's link was killed at ~8-9 GB) | files: Cargo.toml | after: B1045 — your answer (DECIDE Let opentennis runner programs use 16 GB each, so the fat-LTO build test can finish? [Yes (recommended) / No, drop it]): Yes: proc_max_gb raised to 16 in runner.local.toml; rerun the fat-LTO vs trimmed release build measurement — your answer (DECIDE Pause all agent runs ~15 min so the opentennis fat-LTO test build can finish (needs 11+ GB free)? [Yes, reopen when paused (recommended) / No, drop the measurement]): Yes, reopen when paused
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
