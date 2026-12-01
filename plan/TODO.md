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
- [ ] **B796** (follow-up, normal) Online: the controller takeover prompt (Controller detected, use it for 1P?) pops up in a game window that isn't in front, where a controller's buttons no longer reach (B795). Don't ask while online and the window isn't focused. | files: crates/hst/src/play/main_menu/takeover.rs | after: B795
- [ ] **B797** (follow-up, normal) Online: lobby emotes (L1/R1, plate_emote.rs input) still read a controller while the window isn't in front; B795 made the menus' step drop those presses online. Drop them the same way (main_menu.rs pad_heard). | files: crates/hst/src/play/main_menu/plate_emote.rs | after: B795
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
