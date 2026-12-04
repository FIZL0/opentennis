# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B908** (follow-up, high) Online: keep the same lobby across menus. Today Back out of the lobby and into Match again (or other menus) drops the lobby and finds a new one. The lobby (hosted or joined) and its relay connection stay alive while the player moves around the menus and after a match; returning to Online/Match reopens that same lobby with no search. It ends only when the player explicitly leaves the lobby (Back on the lobby asks 'Leave lobby?') or quits online. Check: open Online, Back to the main menu, open Match/Online again: same lobby code, no 'Finding a lobby...'; same after finishing a match; online tests cover it. | files: crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | after: B906 | test: online
- [ ] **B907** (follow-up, high) Online: the lobby is ready the moment the player presses Online: connect to the relay and fetch the lobby list in the background when the main menu shows (or when the Online card gets focus), keep it warm, and if no open lobby of the picked mode is found quickly, host one at once instead of waiting; a lobby found later can still be joined. Apply the fixes R21's journal names. Check: pressing Online after the menu has been up a few seconds shows a lobby (hosted or joined) in under 1 s; timings in the journal; online tests pass. | files: crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/home.rs | after: R21, B906 | test: online — Hosting must be fast too: cut the hosting delays R21 names, so a hosted lobby is up and joinable by others in under 1 s from pressing Online (relay connection already warm). — Builds on B908 (lobby kept across menus): keep that lobby warm, don't re-search.
- [ ] **B911** (follow-up, high) Online menus get the shared top bar (title_bar.rs, the band and title tab the other menu pages use) in place of their own 'Back / Online lobby' header: the online lobby, Find a lobby, Join by code and the online select. Why: without it the Clubhouse zoom and page slides into and out of the online pages break and look bad, because they morph a tile into that tab. Check: --shot of each online page shows the top bar; going from the main menu into Online and back plays the same zoom as other modes, no snap; works at 4:3, 16:9 and 21:9; online/clubhouse tests pass. | files: crates/hst/src/play/main_menu/title_bar.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst/src/play/main_menu/slide.rs, crates/hst/src/play/main_menu/slide/** | test: online
- [ ] **R21** Online: time each stage from pressing Online to sitting in a lobby (relay connect, lobby list fetch, join handshake, mod/court wire warm-up, first sync) on a real relay, 5+ runs, both 'a lobby exists' and 'none found'. Journal the numbers and name the biggest delays with a concrete fix for each. Why: finding and connecting to a lobby takes many seconds today. No product change. | files: crates/hst-base/src/net.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/** — Also time hosting: from 'host a lobby' to the lobby being listed and joinable (relay register, room create, mod/court wire warm-up, first broadcast). Name the biggest delays there too.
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
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
