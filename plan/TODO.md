# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **R19** Challenge Singles/Doubles choice: the original offers both Singles and Doubles against each Challenge opponent (seen in its conditions screens, concept K3), ours plays each match row in one format. Map how the original picks the format per match (the choice screen, what the doubles version's partner/opponents and rewards are, whether progress is shared) as a clean-room spec; port as a follow-up F task. | files: crates/hst-data/src/challenge.rs, crates/hst/src/play/main_menu/challenge.rs
- [ ] **F23** Career stats on the Clubhouse player card from the end-of-match stats: when a match ends, add each human player's numbers from the match stats screen (hst_sim::stats: fastest serve, points won, missed shots, double faults, aces, sweet-spot hits, net play, forehand shots, plus matches played/won) to a saved total per player name, kept as counts so the rates stay right; the main menu player card shows them (matches played, service game wins or points won, sweet spot hits %, net play rate %, forehand shots %, missed shots, double faults, fastest serve with who hit it) in place of the 'not tracked yet' rows. Off the sim path: replay tests stay exact. Check: a test adds two matches' stats and gets the summed rates; --shot of the main menu shows the numbers. | files: crates/hst-play/src/play/player_stats.rs, crates/hst-play/src/play/match_stats.rs, crates/hst/src/play/main_menu/home.rs | after: F22
- [ ] **D3** Beta release for issue 4: once B793 (Android reads debug.txt) is on main, publish a beta with tools/release.sh, then reply on GitHub issue 4 asking the Adreno 740 player to retry uniform_skins = on, then uniform_skins = on plus gpu_preprocess = off, on the new version and attach hst-log.txt from each (its first lines now show a debug.txt line). | files: RELEASE_NOTES.md | after: B793
- [ ] **F22** Build the option a person approves on concept K3's page: Main menu with charm (Park or Clubhouse) and Challenge/Gauntlet on the normal character select, singles and doubles; rough build on concept/menu-charm | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/roster.rs — approved (https://claude.ai/artifact/3JLvDgjihUHU2YG1KAMQPo): Clubhouse round 2 for the main menu (player card with name, live 3D character and real Challenge/Gauntlet numbers, mascot greeting, hopping ball, time-of-day sky, wrapped taglines; fix its rough edges: favourite character not slot 1, local time not UTC, ball arcs between tiles, tile squash on press), plus section 2 (Challenge on the normal 1P/2P character select, singles and doubles) and section 3 (Gauntlet on the normal roster); fix the rough spots listed on the page (roster values cut off, legend still says Tab Singles/Doubles, disallowed characters not greyed, opponent header says Computer)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **F20** (follow-up, normal) Control session 2 asked the person: "In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there]" Carry on from their answer (the session, closed while it waited: resume it with `claude --resume 7fc612fc-4136-4099-b8e4-d661ac189be0`). When the answer is to queue work in another project the question names, run `plan add` in that project's own checkout: the answer allows that one command there BLOCKED: DECIDE: In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there] (asked 2026-11-30 00:47)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
