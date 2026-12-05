# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B949** Pause menu Controllers: switching a player to computer only takes effect next round and the label still says P4. Make it apply at once with the label updated, and also let a real player take over a computer seat there (remove the COM). With no switch made a match must play exactly as before. Check: tests that a switch applies on resume both ways and the label follows. | files: crates/hst/src/play/main_menu/pause.rs, crates/hst/src/play/menu.rs, crates/hst-play/src/play/controls.rs
- [ ] **F90** Tournament player select uses the normal roster: before each cup match the players pick on the same roster screen as a normal match (focus and move work), each card showing its entrant's name so who is who is clear. A computer entrant's character can be picked too (not only random), and between cup matches an entrant can be switched between computer and a real player. Today you can't focus/move, can't pick a bot's character, and a bot added for one cup can't be made a real player in the next. Check: tests that a cup match opens the roster with entrant names, a bot's card takes a pick, and a bot entrant can become human for the next match. | files: crates/hst/src/play/tournament.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/tests/tour_setup.rs
- [ ] **B948** Love Tennis Training Court (Get a Grip court mod): poles block the view of play, remove them; and the skybox behind the globe can't be seen properly from the match camera. Compare with the PSP map and make the backdrop match it. The build lives in ../opentennis-mods (tools/psp2gltf/export_getagrip_courts.py); fix there, rebuild, bump the mod version, push. Check: --shot of the court from the match camera vs a PSP screenshot. | files: crates/hst-base/src/court_mod.rs
- [ ] **B947** Local match setup still shows '1P serves' when nothing should be shown (no First serve rule chosen). Show the server only when the player picked a First serve rule other than the default. Check: a test that the default setup shows no serve line. | files: crates/hst/src/play/main_menu/first_serve.rs, crates/hst/src/play/main_menu/rules_note.rs
- [ ] **B946** Tournament: after a match the result screen offers Rematch; it should offer Next Match (the cup's next match), and never Rematch while a cup is on. Check: a test on the result screen's choices in a tournament match. | files: crates/hst-play/src/play/match_stats/next.rs, crates/hst/src/play/main_menu/home_flow.rs
- [ ] **F89** Redo the trophy icon: the current drawn trophy looks poor. Draw a cleaner cup (bowl, two handles, stem, base) that reads at small sizes. Check: --shot of every screen that draws it, before/after in the journal. | files: crates/hst/src/play/main_menu/arena.rs
- [ ] **B945** Spamming emotes in the online lobby restarts them: a new emote must wait until the current one has finished, as in a match. Check: a test that a second flick during an emote is ignored (or queued) until it ends. | files: crates/hst/src/play/main_menu/plate_emote.rs, crates/hst/src/play/main_menu/previews.rs
- [ ] **B944** Instant replays cull the umpire stand, so the umpire floats in the air. Never cull the umpire stand while a replay plays (it goes with the umpire). Check: a test that the stand stays visible through a replay camera, plus a --shot of a replay. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-base/src/cull.rs
- [ ] **B943** Lob sound keeps going after a lob is hit following a fault: it repeats and plays oddly. Make the lob cue play once per lob and stop when the point ends or a new serve starts. Check: a test that a lob after a fault fires the cue once and nothing after the point ends. | files: crates/hst-play/src/play/smash_marker.rs, crates/hst-base/src/audio.rs
- [ ] **C51** (follow-up, critical) (alone) Split `crates/hst/src/play/main_menu/daily_challenge.rs` by area: 3 ready tasks waited for it (F87, F85, F84) while slots were free. Move its areas and its test, if it has one, into files of their own, by what the open tasks change, with no behaviour change. Then narrow the open tasks' files: `plan edit <ID> --files …` on each that names it, to the new files it needs. Check: the gate passes. (filed 2026-12-05) | files: crates/hst/src/play/main_menu/daily_challenge.rs
- [ ] **F87** Online mode pages flow like offline: with Online on, a mode tile (Daily, Gauntlet, Challenge, Local, Tournament) opens its options page first, as it does offline; the lobby roster with the invite code, seats and join bars shows only once players reach character select. On those pages, the who's-playing chip on the title band says 'Joinable: CODE' (the session's code) instead of 'Just me' / 'Online'. Check: tests that Online + each mode tile lands on its options page, not the lobby roster, and that the chip shows the code when Online is on. | files: crates/hst/src/play/main_menu/clubhouse/switch.rs, crates/hst/src/play/main_menu/clubhouse/contest.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/online/mode_menu.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/daily_challenge.rs
- [~] **F88** Build the option a person approves on concept K20's page: The new home menu lost the player name and the online settings (they used to be reachable from the old Online menu, online/settings.rs). Sketch 2-3 ways to bring them back on the home screen: e.g. a profile chip in a corner (name, flag, tap to edit) plus an Online settings row/link, an Online settings section inside Settings, or a profile card above the list. Mock each at phone and widescreen; recommend one. Keep it in step with F85's name prompt (one place to edit the name). | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/online/settings.rs, crates/hst/src/play/main_menu/names.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/GDWS4HvbZ1B2dch3YRNHmf (asked 2026-12-05 16:02)
- [ ] **F85** Daily challenge name: when the player's name is still the default 'Player', ask them to set a name (on-screen keyboard/typing) before their run goes on the leaderboard, and let them change it any time from the Daily page; the new name is saved and used for later posts (a re-post replaces their entry, same id). Check: a test that a default name prompts and a changed name is what gets posted. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/**, crates/hst/src/play/main_menu/names.rs
- [ ] **F84** Daily challenge: winning every tier opens a celebration screen (trophy, confetti, the run's results: tiers, games won/lost, rank on today's board) instead of dropping back to the main menu; from it go to the leaderboard or the menu. Lays out at any aspect ratio. Check: a test that finishing the last tier goes to the celebration screen, not the main menu. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/**, crates/hst/src/play/main_menu/home_flow.rs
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
