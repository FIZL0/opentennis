# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B976a** Controllers / Match lobby backdrop with the safe zone on: dark shaded bars down the left and right inside the frame (context/notes/uploads/20261207-100832-image.png, 20261207-100722-image.png). B976 could not reproduce it: the wall reached the window's edges on desktop with safe area 10%, HST_SAFE, aspect 4:3 / 16:9 + margin, Menu Size 50%, a live Safe Area change and the in-match pause Controllers (journal 2026-12-07-b976-controllers-header). Needs from the human: which build and platform, the window size, and settings.txt (aspect, safe_area, menu_size). Then reproduce with --shot and make the wall reach the window's edges like the other menus. Check: before/after --shot in that setup. | files: crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/safe_reach.rs, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/online/draw.rs — you said, on stuck needs the human: build/platform, window size and settings.txt from the machine that showed the side bars: do this instead: Human 2026-12-07: desktop Linux, fullscreen on a 4K display (screenshot 3840x2140, build v2.2.0-4fad89a): context/notes/uploads/20261207-145059-image.png. The menus are scaled wrong in 4K fullscreen; they should be at 100% scale. Reproduce with --shot at 3840x2160 fullscreen, fix the scaling so menus sit at 100% and the Controllers / Match lobby wall reaches the window's edges, check with before/after --shot at that size.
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
