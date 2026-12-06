# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B962** Settings > Save Bug Report works only once per launch: pressing it again does nothing (no new zip, no message). Make every press save a fresh report and show its outcome. Also the folder window it opens (modstore::open, xdg-open) takes focus away from the game: open it without raising/focusing it (or don't open it again if already shown) so the game keeps focus. Check: an options test that two saves in a row each write a report; by hand on desktop the game window stays focused. | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst-base/src/modstore.rs, crates/hst-base/src/bug_record/report.rs
- [ ] **F93** Gauntlet and Daily challenge matches always play with shot markers off (pass --no-shot-markers whatever the player's setting), and their conditions panel lists 'Shot markers off' as Challenge's does. Check: tests that a Gauntlet and a Daily launch's args contain --no-shot-markers. | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet/run_rules.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/tests_run.rs, crates/hst/src/play/main_menu/gauntlet/tests_rules.rs
- [ ] **F92** Daily challenge locks the player's character (and costume, hand) for the whole run once the first tier is picked, as the Gauntlet run does: later tiers start straight from the locked pick instead of reopening a free character select; a new run picks again. Doubles/team runs lock each human's pick the same way. Check: a daily test that tier 2 launches with tier 1's pick and offers no change. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/pick.rs, crates/hst/src/play/main_menu/daily_challenge/page.rs, crates/hst/src/play/main_menu/daily_challenge/tests_pick.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F94** (follow-up, normal) Gauntlet team-up (online lobby) runs: once King is beaten, raise the computer pair step by step to Superstar all S like local runs do (F91). The lobby's gauntlet wire has to carry the override to every machine. | files: crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/gauntlet/climb.rs | after: F91
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
