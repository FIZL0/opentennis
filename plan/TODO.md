# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B907** (follow-up, high) Online: the lobby is ready the moment the player presses Online: connect to the relay and fetch the lobby list in the background when the main menu shows (or when the Online card gets focus), keep it warm, and if no open lobby of the picked mode is found quickly, host one at once instead of waiting; a lobby found later can still be joined. Apply the fixes R21's journal names. Check: pressing Online after the menu has been up a few seconds shows a lobby (hosted or joined) in under 1 s; timings in the journal; online tests pass. | files: crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | after: R21, B906 | test: online — R21 numbers (research/journal/2026-12-04-r21-online-stage-timing): join waits ~3 s for ep.online() before the code lookup; host joinable only 5-7 s after Host (3 s relay wait + 2-4 s code roll). Fix = lookup in parallel with the relay; publish a direct ticket at once, republish with the relay.
- [ ] **B906** (follow-up, high) Online: pressing Online on the main menu first asks Singles or Doubles (the same pick offline Match shows), and the lobby then opens already set to that mode. Today Match/Find a lobby always starts as Singles and the mode pill can't be changed while 'Finding a lobby... / Joining...' shows. The pill must stay changeable while searching: changing it searches again for that mode (or hosts one). Check: --shot of the pick after Online; picking Doubles opens a lobby whose pill reads Doubles and a 4-seat layout; pill toggles during Finding; online tests updated. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/find_page.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/hosts.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/** | test: online
- [ ] **M209** Main menu: the bottom-right card 'Join by code' becomes 'Mods' (opens the same Mods page the top-right Mods pill opens now), and the top-right Mods pill is removed. Join by code stays reachable from Find a lobby. Why: the card's open animation is broken (the code page's content snaps in over the still-visible menu), and Join by code duplicates Find a lobby. Check: --shot of the home menu shows a Mods card with a fitting subtitle, no Mods pill top right; choosing it opens Mods and Back returns to the card; clubhouse order/back/settle tests updated. | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/match_card.rs | test: clubhouse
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
- [ ] **B910** (follow-up, normal) Online: 'No open lobbies found' appears after the slots answer (~4 s) instead of the slowest lookup (8-17 s) | files: crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online.rs
- [ ] **R22** (follow-up, normal) Online: time the mod and court wire warm-up and first sync in a lobby with a mod character, and a none-found Find on an empty network | files: research/journal/**
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
