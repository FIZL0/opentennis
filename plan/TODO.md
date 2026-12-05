# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F82** Build the option a person approves on concept K19's page: How the Mode menu looks (two rows of mode tiles then choices, a list with a preview, or today's menu tidied) | files: crates/hst/src/play/main_menu/online/mode_menu.rs, crates/hst/src/play/main_menu/online/draw.rs — approved (https://claude.ai/artifact/GoqKNgbk51hgngT3ysRAHL#look): option C: today's menu tidied: smaller equal pills, left-aligned group headings, Daily challenge fits, the Cancel button removed (○ cancels, shown in the button bar), the dot for the mode now kept
- [ ] **F81** Build the option a person approves on concept K18's page: Which button opens the Mode menu on the local Match roster and the Online lobby (△ on both, Start on both, or a Mode pill) | files: crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst/src/play/main_menu/online.rs — approved (https://claude.ai/artifact/GoqKNgbk51hgngT3ysRAHL#button): custom: L3 (keyboard: a free key, shown in the button bar) opens the Mode menu on both the local Match roster and the Online lobby, plus a Mode button on screen you can press or tap; △ stays Favorite on the roster. Locally the Mode menu replaces today's instant Singles/Doubles swap on □: Match Singles/Doubles keeps the swap (picks follow seats), another mode goes to its setup with the players kept, ○ leaves the roster as it was. □ stays Remove everywhere. Online, the host's △ no longer opens Mode (a guest's △ still swaps team). Same menu module for both screens; tests for L3 and the button on both.
- [~] **B939** Local Match roster: □ / Tab (and a tap on the mode pill) opens the Mode menu, the same one the Online lobby's mode button opens (B938: Match Singles/Doubles, Tournament Singles/Doubles, Team up Gauntlet/Challenge/Daily challenge, Cancel; the mode now carries the dot), instead of swapping Singles/Doubles at once. Same button on both for consistency (user 2026-12-05). Picking Match Singles/Doubles keeps today's swap (picks follow their seats); picking another mode goes to that mode's setup with the players kept; Cancel or ○ leaves the roster as it was. Move the menu to a shared module so local and online use one menu. Check: a test that 1P's □ on a local Match roster opens the menu on the current mode and changes nothing until a pick; the legend/help line says □ Mode. | files: crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/online/mode_menu.rs, crates/hst/src/play/main_menu/mode_menu.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/tests/com_picks.rs | test: mode_menu BLOCKED: Which button opens Mode is being chosen in concept K18 (not □, which is Remove). Unblock with the picked button once K18 is approved. (asked 2026-12-05 14:39)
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
