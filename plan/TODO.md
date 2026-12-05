# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F82** Build the option a person approves on concept K19's page: How the Mode menu looks (two rows of mode tiles then choices, a list with a preview, or today's menu tidied) | files: crates/hst/src/play/main_menu/online/mode_menu.rs, crates/hst/src/play/main_menu/online/draw.rs — approved (https://claude.ai/artifact/GoqKNgbk51hgngT3ysRAHL#look): option C: today's menu tidied: smaller equal pills, left-aligned group headings, Daily challenge fits, the Cancel button removed (○ cancels, shown in the button bar), the dot for the mode now kept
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
