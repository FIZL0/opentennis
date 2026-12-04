# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **C50** (follow-up, critical) (alone) Split `crates/hst/src/play/main_menu/home.rs` by area: 3 ready tasks waited for it (B915a, B915b, B915c) while slots were free. Move its areas and its test, if it has one, into files of their own, by what the open tasks change, with no behaviour change. Then narrow the open tasks' files: `plan edit <ID> --files …` on each that names it, to the new files it needs. Check: the gate passes. (filed 2026-12-04) | files: crates/hst/src/play/main_menu/home.rs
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
- [ ] **B912** (follow-up, normal) Online lobby: a mod or court pack sent through the relay (no direct path) crawls at ~0.12 MB/s, so a typical 20 MB character takes ~170 s and a 40-80 MB court never finishes in a lobby wait; fetch it from the mod store first or only stream packs over a direct path, show the wait, and say so when the lobby can't get there (measured in research/journal/2026-12-04-r22-mod-wire-and-none-found/README-FINAL.md) | files: crates/hst-base/src/net/thread.rs, crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online/mod_fetch.rs
- [ ] **B915** (follow-up, normal) Online kept lobby (B908) follow-ups (split into B915a, B915b, B915c) | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | after: B908 | test: online
- [ ] **B915a** (follow-up, normal) Kept lobby: a second Keep open after reopening from the list menu goes home on Online (today Match: online_prep clears hosts); reopening from another pad takes that pad as 1P. Check: kept_tests. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | test: online
- [ ] **B915b** (follow-up, normal) Kept lobby: a host Start while a guest is away must not pull the guest into the match from another menu (block the start or ask the guest). Check: a kept_tests case through poll. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | test: online
- [ ] **B915c** (follow-up, normal) Kept lobby tests through poll/apply: Fx::Off, Event::Start while away, online_open's Leave, set_away/in_room off. Check: kept_tests cover each. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | test: online
- [ ] **B916** (follow-up, normal) A guest whose kept lobby's host starts the match while the guest plays a local match: the guest's machine reads the start only after its local match ends (the network thread keeps the lobby's connections up, the menu doesn't read them). Decide: refuse Start while a guest is away, or tell the host the guest is busy. | files: crates/hst/src/play/main_menu/online/kept.rs, crates/hst/src/play/main_menu/online/events.rs | after: B914
- [ ] **B917** (follow-up, normal) Join by code: a guest's code lookup takes 3-20 s on the real DHT (B907 timings) because it waits for the whole most-recent DHT query; take the first fresh answer (and the code server's) instead, so joining by code is about as fast as the dial (0.05 s once found). | files: crates/hst-base/src/net.rs | after: B907
- [ ] **B918** (follow-up, normal) Quickplay: two players pressing Online about the same time with no open lobby each open their own lobby and wait alone (B907 hosts at once and a hosting machine doesn't search). A lone Quickplay host should keep looking for another lone Quickplay lobby of its mode and merge with it (one side by a fixed rule, e.g. the lower endpoint ID, leaves its own lobby and joins); the menu turns a host into a guest without the player seeing a failure. | files: crates/hst-base/src/net/thread.rs, crates/hst/src/play/main_menu/online/quick_mode.rs, crates/hst/src/play/main_menu/online/events.rs | after: B907
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
