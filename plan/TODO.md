# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F10** (follow-up, high) Tournament: players pick their character when it's their turn to play (person's decision, mockup https://claude.ai/artifact/4W48mfWshkBdimtTPn34RF). F8 landed with a random character drawn per entrant at the draw and no character select; replace that: from Standings, Next match opens the usual character select (Screen::Chars/Confirm) for just that match's two entrants, any controller, their names on the cards; a computer entrant's side is picked at random; then the match starts. Drop Cup's drawn picks (keep old saves loading). Check: tournament tests + an HST_MENU shot of the pick for a Standings next match. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu.rs, crates/hst-play/src/play/save_game.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F9a** (follow-up, normal) Play an online tournament live: two (or three) local instances over the relay, a 4-entrant cup played to a champion. Check both machines show the same bracket and standings, both entrants pick on their own select before each match, a watcher sees the match live, and nobody gets stuck on the results screen. F9 covered this only with relay, lockstep and menu tests. | files: crates/hst/src/play/main_menu/online/cup.rs, crates/hst-base/src/net.rs
- [ ] **F13** (follow-up, normal) Challenge screens: main menu row, match list by rank, conditions panel, result, rank-up and unlock messages, any aspect ratio; reuse the Gauntlet run flow. Spec: research/journal/2026-11-29-r15-challenge-mode/SPEC.md. sections 2, 8, 10 | files: crates/hst/src/play/main_menu/** | after: F14 — The loading screen's Challenge hints are ready (F15): start a Challenge match's loading screen with loading::cover_in(…, HintMode::Challenge { doubles, third_loss, rank }), and lower the progress's third-loss flag when the hint shown is loading::DONT_GIVE_UP. — Correction to the note above: loading::cover_in returns (hint shown, cover); lower the third-loss flag when that hint is loading::DONT_GIVE_UP.
- [ ] **R16** (follow-up, normal) Map the Challenge tier and per-character career stats the original updates after Challenge wins (left out of the R15 spec) | files: research/journal/**
- [ ] **F16** (follow-up, normal) Challenge tier and career stats: tier step, tier 16 and per-character career update after rank-6 matches as pure functions with tests; spec: research/journal/2026-11-30-r16-challenge-tier-career/SPEC.md | files: crates/hst/src/challenge_career.rs | after: F12
- [ ] **R17** (follow-up, normal) Port the Challenge tier step and per-character career stats from research/journal/2026-11-30-r16-challenge-tier-career/SPEC.md: pure function (tier, entries, messages) plus per-game score-sum counter; test against the spec's roster tiers and grade table | files: crates/hst-sim/src/challenge_career.rs, crates/hst-sim/src/lib.rs
- [ ] **F18** (follow-up, normal) Challenge computer players' setup words reach the match: a match flag carrying each match slot's setup word (AI row, forced-level byte, doubles formation byte), read by the match's player loading through hst_sim::ai::Choice::new instead of the costume's row, and by the first point's doubles formation pick (doubles_ai::formations passes 0 today) instead of 0; Challenge's launch (crates/hst/src/play/main_menu/challenge_match.rs, Cpu::setup from Progress::setup) passes it. Without it a Challenge match lost twice still plays the normal rows instead of the weak ones, and a doubles row's attacking/defensive opening formation is lost (every shipped normal row equals the costume's row, so only those two differ). Spec: research/journal/2026-11-29-r15-challenge-mode/SPEC.md section 4; checked over PINE in F14's journal. Test: a Challenge match lost twice loads the weak row; the formation byte reaches Team::pick. | files: crates/hst/src/main.rs, crates/hst-play/src/play.rs, crates/hst-play/src/play/doubles_ai.rs, crates/hst/src/play/main_menu/challenge_match.rs | after: F14 | test: challenge_setup
- [ ] **F19** (follow-up, normal) Challenge fixed-camera rule (Camera - same side, rows 15, 19, 26, 31, 32, 37 until the match is lost once): a match flag that keeps the match camera at the human's starting end for the whole match instead of moving it on the change of ends (change_ends.rs), passed by Challenge's launch when Setup::fixed_camera is set. Look at the original's Challenge match 15 (Temple of Olympia, camera fixed) over PINE at a change of ends to match it by eye. Spec: research/journal/2026-11-29-r15-challenge-mode/SPEC.md sections 2 and 4. | files: crates/hst/src/main.rs, crates/hst-play/src/play/change_ends.rs, crates/hst/src/play/main_menu/challenge_match.rs | after: F14
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
