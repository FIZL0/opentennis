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
- [ ] **R16** (follow-up, normal) Map the Challenge tier and per-character career stats the original updates after Challenge wins (left out of the R15 spec) | files: research/journal/**
- [ ] **F14** (follow-up, normal) Challenge match setup: from a match row and progress build the match (opponents, costumes, setup word with weak swap, court/umpire bag draws, sets/games, rules); tests for every row and the bag draws. Spec: research/journal/2026-11-29-r15-challenge-mode/SPEC.md. sections 4-6 | files: crates/hst/src/play/challenge.rs, crates/hst/src/play/main_menu/** | after: F12 | test: challenge_setup — Also check over PINE the doubles slot-to-team layout and that the forced-level byte stays 0 (spec Open questions). Do not run in parallel with F13: both touch main_menu.
- [ ] **F16** (follow-up, normal) Challenge tier and career stats: tier step, tier 16 and per-character career update after rank-6 matches as pure functions with tests; spec: research/journal/2026-11-30-r16-challenge-tier-career/SPEC.md | files: crates/hst/src/challenge_career.rs | after: F12
- [ ] **R17** (follow-up, normal) Port the Challenge tier step and per-character career stats from research/journal/2026-11-30-r16-challenge-tier-career/SPEC.md: pure function (tier, entries, messages) plus per-game score-sum counter; test against the spec's roster tiers and grade table | files: crates/hst-sim/src/challenge_career.rs, crates/hst-sim/src/lib.rs
- [ ] **B792** (follow-up, normal) Online lobby: the host's Tab (□) on its own character select only swaps Singles and Doubles, and is refused with three or four seated, so it can't reach Tournament there; it works only from the lobby view (Back, Cancel, then Tab). Make the select's Tab go Singles, Doubles, Tournament like the lobby's mode pill (Menu::mode_cmd), refused only where the lobby's pill is. Check: host a doubles lobby, two guests join, host presses Tab on its select: the pill reads Tournament on all three machines. | files: crates/hst/src/play/main_menu/online.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
