# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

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
- [ ] **M201** (follow-up, normal) Friends-here co-op without the old switch: since F77 dropped Just me / Friends here / Online, local co-op modes (two people on one side vs the computer) have no way in; give Match/Challenge/Daily a 'friends here' choice inside their own setup instead | files: crates/hst/src/play/main_menu/clubhouse/co_op.rs, crates/hst/src/play/main_menu/clubhouse/contest.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/daily_challenge.rs | after: F77
- [ ] **M202** (follow-up, normal) Join by code looks the lobby up only when online is already running: start the network for the peek when the page opens offline, so the match card shows before Join | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/code_page.rs | after: F77
- [ ] **M203** (follow-up, normal) Find a lobby tile shows a live count of open lobbies, and lobby match cards show the host's face, ping and mods like the concept page | files: crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/match_card.rs, crates/hst/src/play/main_menu/online/find_page.rs, crates/hst-base/src/net.rs | after: F77
- [ ] **M204** (follow-up, normal) Join by code fixes from F77's review: on narrow views (phones, 4:3 at big Menu Size) the found card hides the letter keys but the cursor still walks them (hand vanishes, a hidden 5th letter can be typed) and on touch it covers Paste/Delete/Clear; a lookup cut by another command never answers so the page spins on Looking up; a failed lookup (network down) shows as no lobby instead of saying the network failed. Check: code_page tests walking the cursor with a found card at 9:19.5 and 4:3 Menu Size 1.5, and a net test that a cut Peek still answers | files: crates/hst/src/play/main_menu/online/code_page.rs, crates/hst/src/play/main_menu/online.rs, crates/hst-base/src/net.rs | after: F77
- [ ] **M205** (follow-up, normal) Find a lobby page fixes from F77's review: going up to the pills from page 2+ jumps back to page 1; off-page cards placed with this page's column count so up from the top row can land on a previous page's card; the Page N of M line can overlap the bottom row of cards; a chosen match card draws 3 units up without moving its tap area. Check: a find_page test walking pages 2+ and asserting the page line clears the cards | files: crates/hst/src/play/main_menu/online/find_page.rs, crates/hst/src/play/main_menu/match_card.rs | after: F77
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
