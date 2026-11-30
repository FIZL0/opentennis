# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F13** (follow-up, normal) Challenge screens: main menu row, match list by rank, conditions panel, result, rank-up and unlock messages, any aspect ratio; reuse the Gauntlet run flow. Spec: research/journal/2026-11-29-r15-challenge-mode/SPEC.md. sections 2, 8, 10 | files: crates/hst/src/play/main_menu/** | after: F14 — The loading screen's Challenge hints are ready (F15): start a Challenge match's loading screen with loading::cover_in(…, HintMode::Challenge { doubles, third_loss, rank }), and lower the progress's third-loss flag when the hint shown is loading::DONT_GIVE_UP. — Correction to the note above: loading::cover_in returns (hint shown, cover); lower the third-loss flag when that hint is loading::DONT_GIVE_UP.
- [~] **R17** (follow-up, normal) Port the Challenge tier step and per-character career stats from research/journal/2026-11-30-r16-challenge-tier-career/SPEC.md: pure function (tier, entries, messages) plus per-game score-sum counter; test against the spec's roster tiers and grade table | files: crates/hst-sim/src/challenge_career.rs, crates/hst-sim/src/lib.rs BLOCKED: DECIDE: Challenge tier step and career stats port. This is finished, but held because R17 was research, which changes no product. "Ship them" merges it with the findings. "Queue them as their own task" keeps only the findings now and queues the rest. Ship these changes? [Ship them (recommended) / Queue them as their own task] — it changes crates/hst-sim/src/challenge_career.rs, crates/hst-sim/src/lib.rs; the work is kept on wip/R17 (asked 2026-11-30 00:45)
- [ ] **F9b** (follow-up, normal) Finish the live online cup check that F9a started: three local instances over LAN (HST_KEYS=@FILE driver, see F9a's journal), play the 4-entrant cup on to the champion. Check each machine records the result, everyone comes back from the results screen to the Standings with nobody stuck, both players of a semifinal pick at the same time, and the champion page and End cup take everyone back to the lobby. | files: crates/hst/src/play/main_menu/online/cup.rs, crates/hst-base/src/net.rs | after: F9a
- [ ] **F17** (follow-up, normal) Challenge score check: record a rank-6 Challenge match in the original (save state with one ready, play it over PINE) and compare the end-of-match percentages it shows with challenge_career::ScoreSums fed the match's game counts; add the recording as a fixture-gated test | files: crates/hst/src/challenge_career.rs | after: F16 | test: challenge_career
- [ ] **F18** (follow-up, normal) Challenge computer players' setup words reach the match: a match flag carrying each match slot's setup word (AI row, forced-level byte, doubles formation byte), read by the match's player loading through hst_sim::ai::Choice::new instead of the costume's row, and by the first point's doubles formation pick (doubles_ai::formations passes 0 today) instead of 0; Challenge's launch (crates/hst/src/play/main_menu/challenge_match.rs, Cpu::setup from Progress::setup) passes it. Without it a Challenge match lost twice still plays the normal rows instead of the weak ones, and a doubles row's attacking/defensive opening formation is lost (every shipped normal row equals the costume's row, so only those two differ). Spec: research/journal/2026-11-29-r15-challenge-mode/SPEC.md section 4; checked over PINE in F14's journal. Test: a Challenge match lost twice loads the weak row; the formation byte reaches Team::pick. | files: crates/hst/src/main.rs, crates/hst-play/src/play.rs, crates/hst-play/src/play/doubles_ai.rs, crates/hst/src/play/main_menu/challenge_match.rs | after: F14 | test: challenge_setup
- [ ] **F19** (follow-up, normal) Challenge fixed-camera rule (Camera - same side, rows 15, 19, 26, 31, 32, 37 until the match is lost once): a match flag that keeps the match camera at the human's starting end for the whole match instead of moving it on the change of ends (change_ends.rs), passed by Challenge's launch when Setup::fixed_camera is set. Look at the original's Challenge match 15 (Temple of Olympia, camera fixed) over PINE at a change of ends to match it by eye. Spec: research/journal/2026-11-29-r15-challenge-mode/SPEC.md sections 2 and 4. | files: crates/hst/src/main.rs, crates/hst-play/src/play/change_ends.rs, crates/hst/src/play/main_menu/challenge_match.rs | after: F14
- [~] **F20** (follow-up, normal) Control session 2 asked the person: "In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there]" Carry on from their answer (the session, closed while it waited: resume it with `claude --resume 7fc612fc-4136-4099-b8e4-d661ac189be0`). When the answer is to queue work in another project the question names, run `plan add` in that project's own checkout: the answer allows that one command there BLOCKED: DECIDE: In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there] (asked 2026-11-30 00:47)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
