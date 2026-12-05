# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **C51** (follow-up, critical) (alone) Split `crates/hst/src/play/main_menu/daily_challenge.rs` by area: 3 ready tasks waited for it (F87, F85, F84) while slots were free. Move its areas and its test, if it has one, into files of their own, by what the open tasks change, with no behaviour change. Then narrow the open tasks' files: `plan edit <ID> --files …` on each that names it, to the new files it needs. Check: the gate passes. (filed 2026-12-05) | files: crates/hst/src/play/main_menu/daily_challenge.rs
- [ ] **F87** Online mode pages flow like offline: with Online on, a mode tile (Daily, Gauntlet, Challenge, Local, Tournament) opens its options page first, as it does offline; the lobby roster with the invite code, seats and join bars shows only once players reach character select. On those pages, the who's-playing chip on the title band says 'Joinable: CODE' (the session's code) instead of 'Just me' / 'Online'. Check: tests that Online + each mode tile lands on its options page, not the lobby roster, and that the chip shows the code when Online is on. | files: crates/hst/src/play/main_menu/clubhouse/switch.rs, crates/hst/src/play/main_menu/clubhouse/contest.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/online/mode_menu.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/daily_challenge.rs
- [~] **F88** Build the option a person approves on concept K20's page: The new home menu lost the player name and the online settings (they used to be reachable from the old Online menu, online/settings.rs). Sketch 2-3 ways to bring them back on the home screen: e.g. a profile chip in a corner (name, flag, tap to edit) plus an Online settings row/link, an Online settings section inside Settings, or a profile card above the list. Mock each at phone and widescreen; recommend one. Keep it in step with F85's name prompt (one place to edit the name). | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/online/settings.rs, crates/hst/src/play/main_menu/names.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/GDWS4HvbZ1B2dch3YRNHmf (asked 2026-12-05 16:02)
- [ ] **F86** Daily leaderboard is plain and missing info: make it lively and complete: top 3 with gold/silver/bronze, each row's character face(s) (both for Doubles), name, tiers reached as a bar, games won-lost, rating, the player's own row highlighted and their rank shown even when off the visible list, entry count and time to reset. Use what Entry already carries; add fields only if they still fit a record (daily_board_slot_fits_a_record). Any aspect ratio. Check: daily tests pass; side-by-side shot before/after in the journal (context/). | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst-base/src/net/daily.rs
- [ ] **F85** Daily challenge name: when the player's name is still the default 'Player', ask them to set a name (on-screen keyboard/typing) before their run goes on the leaderboard, and let them change it any time from the Daily page; the new name is saved and used for later posts (a re-post replaces their entry, same id). Check: a test that a default name prompts and a changed name is what gets posted. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/**, crates/hst/src/play/main_menu/names.rs
- [ ] **F84** Daily challenge: winning every tier opens a celebration screen (trophy, confetti, the run's results: tiers, games won/lost, rank on today's board) instead of dropping back to the main menu; from it go to the leaderboard or the menu. Lays out at any aspect ratio. Check: a test that finishing the last tier goes to the celebration screen, not the main menu. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/**, crates/hst/src/play/main_menu/home_flow.rs
- [ ] **B942** (follow-up, high) Character select shows the wrong stats for buffed characters in the Daily challenge (and wherever stats are changed, e.g. Everyone's stats): the card/roster grades come from the disc's original grades (main_menu.rs grades_of reads text.grades[c] for disc characters), not the grades the character actually plays at. Show the grades the player really gets (re-grade the changed row with hst_base::grades::grades_of, as mod cards do). Check: a test that a buffed/Everyone's-stats pick shows its new grades, not the stock ones. | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/card.rs, crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/clubhouse/player_card.rs, crates/hst/src/play/main_menu/daily_challenge/**
- [ ] **B941** Sakuragaoka: the stage's soccer ball (the passing/rolling ball prop, likely npc.rs type 15 'passing ball' and its routes) has a broken shadow and bounces off in the wrong direction compared with the original (user 2026-12-05). Find the prop, compare side by side with PCSX2 on the same court (tools/screenshot.sh vs --shot, several frames through a pass), fix its route/heading so it travels and bounces the way the original does, and fix its shadow (shape, place, follows the ball through bounces). Check: side-by-side shots in context/, journal notes; replay tests stay bit-exact. | files: crates/hst-sim/src/npc.rs, crates/hst-play/src/stage.rs, crates/hst-base/src/shadow.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
