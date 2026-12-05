# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B924** (follow-up, high) Phone main menu UI is cut off and doubled with Safe Area on (user screenshot context/notes/uploads/20261204-214730-IMG_2750.png, after F80). The whole picture shrinks with grey bars at the left, right and bottom, yet the menu's top buttons (Online, Settings, Donate) still sit right at the picture's edges. The touch overlay's top buttons don't line up with the menu's, so labels appear twice and overlap. The version/disc text sits under the X button. Fix: the background stays full screen and only the UI moves inward by the margin; the touch overlay uses the same inset so its buttons sit exactly on the menu's; the version text stays clear of the touch buttons. Check: phone-size --shot with HST_SAFE set, Safe Area at Auto and at 20%: nothing clipped, doubled or overlapping. | files: crates/hst-base/src/widescreen.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/**, crates/hst-base/src/web.rs, crates/hst-base/src/android.rs, crates/hst-base/src/ios.rs
- [ ] **V5** Release 2.0.0 (v2) with the default release brief. Keep the release notes simple: a short plain list of what players see, no internals. | after: B924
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
