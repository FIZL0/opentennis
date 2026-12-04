# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **C48** (follow-up, critical) (alone) Split `crates/hst-base/src/net.rs` by area: 4 ready tasks waited for it (B907, B910, B912, B913) while slots were free. Move its areas and its test, if it has one, into files of their own, by what the open tasks change, with no behaviour change. Then narrow the open tasks' files: `plan edit <ID> --files …` on each that names it, to the new files it needs. Check: the gate passes. (filed 2026-12-04) | files: crates/hst-base/src/net.rs
- [ ] **C49** (follow-up, critical) (alone) Split `crates/hst/src/play/main_menu/online/events.rs` by area: 3 ready tasks waited for it (B910, B912, B913) while slots were free. Move its areas and its test, if it has one, into files of their own, by what the open tasks change, with no behaviour change. Then narrow the open tasks' files: `plan edit <ID> --files …` on each that names it, to the new files it needs. Check: the gate passes. (filed 2026-12-04) | files: crates/hst/src/play/main_menu/online/events.rs
- [ ] **B907** (follow-up, high) Online: the lobby is ready the moment the player presses Online: connect to the relay and fetch the lobby list in the background when the main menu shows (or when the Online card gets focus), keep it warm, and if no open lobby of the picked mode is found quickly, host one at once instead of waiting; a lobby found later can still be joined. Apply the fixes R21's journal names. Check: pressing Online after the menu has been up a few seconds shows a lobby (hosted or joined) in under 1 s; timings in the journal; online tests pass. | files: crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | after: R21, B906 | test: online — Hosting must be fast too: cut the hosting delays R21 names, so a hosted lobby is up and joinable by others in under 1 s from pressing Online (relay connection already warm). — Builds on B908 (lobby kept across menus): keep that lobby warm, don't re-search. — R21 numbers (research/journal/2026-12-04-r21-online-stage-timing): join waits ~3 s for ep.online() before the code lookup; host joinable only 5-7 s after Host (3 s relay wait + 2-4 s code roll). Fix = lookup in parallel with the relay; publish a direct ticket at once, republish with the relay.
- [ ] **B911** (follow-up, high) Online menus get the shared top bar (title_bar.rs, the band and title tab the other menu pages use) in place of their own 'Back / Online lobby' header: the online lobby, Find a lobby, Join by code and the online select. Why: without it the Clubhouse zoom and page slides into and out of the online pages break and look bad, because they morph a tile into that tab. Check: --shot of each online page shows the top bar; going from the main menu into Online and back plays the same zoom as other modes, no snap; works at 4:3, 16:9 and 21:9; online/clubhouse tests pass. | files: crates/hst/src/play/main_menu/title_bar.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/slide.rs, crates/hst/src/play/main_menu/slide/** | test: online
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 BLOCKED: Waits for the next release with the Adreno fix, then reply on issue 4 (asked 2026-12-03 17:58) BLOCKED: (until version:1.11.0) Reply on issue 4 once a release with the Adreno fix is out
- [ ] **B909** (follow-up, normal) Online: a hosted lobby is joinable within 1-2 s with a direct ticket, republished with the relay once it connects (now 5-7 s) | files: crates/hst-base/src/net.rs
- [ ] **B912** (follow-up, normal) Online lobby: a mod or court pack sent through the relay (no direct path) crawls at ~0.12 MB/s, so a typical 20 MB character takes ~170 s and a 40-80 MB court never finishes in a lobby wait; fetch it from the mod store first or only stream packs over a direct path, show the wait, and say so when the lobby can't get there (measured in research/journal/2026-12-04-r22-mod-wire-and-none-found/README-FINAL.md) | files: crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online/events.rs
- [ ] **B914** (follow-up, normal) Online: a kept lobby (B908) survives a local match. Today starting a local match removes Net and the poll drops the kept lobby. Check: Keep open, play a local exhibition, open Match: same lobby code. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/step_sys.rs | after: B908 | test: online
- [ ] **B915** (follow-up, normal) Online kept lobby (B908) follow-ups (split into B915a, B915b, B915c) | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | after: B908 | test: online
- [ ] **B915a** (follow-up, normal) Kept lobby: a second Keep open after reopening from the list menu goes home on Online (today Match: online_prep clears hosts); reopening from another pad takes that pad as 1P. Check: kept_tests. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | test: online
- [ ] **B915b** (follow-up, normal) Kept lobby: a host Start while a guest is away must not pull the guest into the match from another menu (block the start or ask the guest). Check: a kept_tests case through poll. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | test: online
- [ ] **B915c** (follow-up, normal) Kept lobby tests through poll/apply: Fx::Off, Event::Start while away, online_open's Leave, set_away/in_room off. Check: kept_tests cover each. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | test: online
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
