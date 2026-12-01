# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F26** Gauntlet: don't lock your character for the whole run (user 2026-12-01). Before each rung's match, Play opens the normal character select with the last pick chosen, so you can keep it or change it. The saved run keeps the latest pick. The computer opponent still avoids your character. Check: a test that wins a rung, picks a different character, and has the next match use it; plus a shot of the ladder page. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/roster.rs | after: F25 | test: gauntlet
- [ ] **B795** Online Singles puts players in a doubles match (user report on the concept/menu-r3 build, 2026-12-01). Checked so far: the menu step sends Quick with a singles room (test online_singles_quickplays_singles on concept/menu-r3), and two 'hst net quick --relay off' CLI peers meet in a singles room. So the doubles comes later in the GUI flow: a guest joining by Quick, the lobby's mode pill or roster switch, align_to/heard, or the match launch. Reproduce with two hst windows (Online > Singles on both), find where doubles flips, fix, and add a test that covers that step. | files: crates/hst/src/play/main_menu/online.rs, crates/hst-base/src/net.rs, crates/hst/src/play/main_menu.rs | after: F25 | test: online_singles
- [ ] **F25** Build the option a person approves on concept K4's page: Main menu round 3 (plain tiles, Online top right, card on player 1 with L1/R1), Online with Play's options, no square doubles switch, Challenge and Gauntlet orbit look, Support my work wording; rough build on concept/menu-r3 | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu.rs — approved (https://claude.ai/artifact/3JLvDgjihUHU2YG1KAMQPo): Build round 3 as shown on the concept page (version 5): everything on concept/menu-r3 including round 3b fixes and 3c big 3D Challenge/Gauntlet cards
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F24** (follow-up, normal) Challenge Special Class cards: group the 28 Special matches into 14 opponent cards, each with a Singles and a Doubles button and a match rating per format, as in research/journal/2026-11-30-r19-challenge-format-choice/SPEC.md | files: crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_cards.rs | test: challenge_cards
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
