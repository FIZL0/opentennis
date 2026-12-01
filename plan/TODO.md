# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F29** Gauntlet: mod characters as opponents (user 2026-12-01). Mixed into the rank ladder by their AI skill so the run still gets harder each win; an option on the Gauntlet start screen turns it on. Check: a run with the option on meets at least one mod character at a rung that fits its skill. | files: crates/hst/src/play/main_menu/gauntlet.rs, RELEASE_NOTES.md | after: F28
- [ ] **F28** Gauntlet: Offbeat Rules, Handicap and mod characters (user 2026-12-01). Before a run, Gauntlet offers the same Offbeat Rules box and Handicap pills as Play's confirm screen (offbeat.rs, handicap.rs), kept for the whole run and saved with it; your pick can be any mod character, as in Play's character select. Opponents stay the disc's rank ladder. Check: start a run with an Offbeat rule, a handicap and a mod character; each rung's match gets them, and a resumed run keeps them. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/offbeat.rs, crates/hst/src/play/main_menu/handicap.rs, RELEASE_NOTES.md | after: F26 — User 2026-12-01: Gauntlet's pre-match screen gets the same bottom strip as Play's confirm screen, minus Court and Umpire (those stay random each rung): Sets and Games (Gauntlet today has only Games, one set), Handicap and Offbeat Rules, laid out the same way. Mod characters also come as opponents: see the follow-up task.
- [ ] **F27** Gauntlet and Challenge: Open to online, so a buddy joins you against the bots (user 2026-12-01). Both modes get an 'Open to online' option before a match: it opens a room (the same room code / invite as Online) and a friend who joins plays on your side as a doubles team against the CPUs; the run/progress stays the host's. Challenge doubles matches use the buddy as your partner; Gauntlet rungs (and Challenge singles matches) are played as doubles when a buddy is in. No buddy joins: play goes on as now. Check: two 'hst' instances on one machine, host opens Gauntlet to online, guest joins by code, both are on the same team vs two CPUs and the match stays in sync to the end; same for a Challenge match. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_match.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst-play/src/play/netplay.rs, RELEASE_NOTES.md | after: F25, F26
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
