# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **D3** Beta release for issue 4: once B793 (Android reads debug.txt) is on main, publish a beta with tools/release.sh, then reply on GitHub issue 4 asking the Adreno 740 player to retry uniform_skins = on, then uniform_skins = on plus gpu_preprocess = off, on the new version and attach hst-log.txt from each (its first lines now show a debug.txt line). | files: RELEASE_NOTES.md | after: B793
- [ ] **B793** Android ignored debug.txt: android_main never called mod_debug::start, and data_dir fell back to the Linux XDG folder, so gpu_preprocess/uniform_skins never applied (issue 4, Adreno 740 logs show no debug.txt line). Read debug.txt from the app's external files dir and apply it before the renderer starts. Check: mod_debug test still passes; Android log prints the debug.txt line. | files: crates/hst/src/main.rs, crates/hst-base/src/mod_debug.rs
- [~] **F22** Build the option a person approves on concept K3's page: Main menu with charm (Park or Clubhouse) and Challenge/Gauntlet on the normal character select, singles and doubles; rough build on concept/menu-charm | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/roster.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/3JLvDgjihUHU2YG1KAMQPo (asked 2026-11-30 21:41)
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
