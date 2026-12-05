# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B938** (follow-up, high) Online lobby: one mode menu for every mode change. Today there are three ways: the host's mode pill cycles Singles > Doubles and then opens a separate Tournament popup (Singles / Doubles / Back, cup_format.rs); in a team-up or Tournament lobby it opens the Team up list instead (7 rows, team.rs LOBBY_ROWS); and entering from the Clubhouse Tournament tile shows the Tournament popup over Who's playing?. User 2026-12-05: replace all of them with ONE better popup that shows every option at once, the only way to change mode. The pill (square, Tab, a tap) always opens it, with no cycling, on the lobby's current mode. Layout, grouped instead of a flat list: Match [Singles | Doubles], Tournament [Singles | Doubles], Team up [Gauntlet | Challenge | Daily challenge], then Cancel. Arrow keys move in 2D, cross picks, circle cancels, taps work, it lays out at any aspect ratio and on phones (B936b/B937 rules), and the current mode is marked. Delete the cup_format popup and the pill's cycling path; the Tournament-tile entry opens this menu on Tournament instead. Check: tests that the pill opens the menu from every mode, that every row switches to its mode, that no other mode popup is left, plus a shot at 16:9 and on a phone size. | files: crates/hst/src/play/main_menu/online/**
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
