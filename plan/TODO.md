# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **T137** (follow-up, critical) make the test `play::snapshot::tests::a_rollback_with_other_cosmetics_keeps_the_hash` stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-07) | test: play::snapshot::tests::a_rollback_with_other_cosmetics_keeps_the_hash
- [ ] **T138** (follow-up, critical) make the test `play::snapshot::tests::approach_runs_its_frames_then_locks` stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-07) | test: play::snapshot::tests::approach_runs_its_frames_then_locks
- [ ] **T141** (follow-up, critical) make the test `play::snapshot::tests::run_restarts_after_a_whiff` stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-07) | test: play::snapshot::tests::run_restarts_after_a_whiff
- [ ] **T142** (follow-up, critical) make the test `play::snapshot::tests::save_run_restore_rerun` stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-07) | test: play::snapshot::tests::save_run_restore_rerun
- [ ] **T143** (follow-up, critical) make the test `play::snapshot::tests::state_hash_follows_the_text` stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-07) | test: play::snapshot::tests::state_hash_follows_the_text
- [ ] **T144** (follow-up, critical) make the test `play::snapshot::tests::tiebreak_points_sound` stop growing: it held 1 GB in merge2 until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-07) | test: play::snapshot::tests::tiebreak_points_sound
- [ ] **T147** (follow-up, critical) make the test `hst-play --lib` robust: it failed under load in M213's merge gate and passed alone. Find what it races (wall-clock time, shared ports or files, other processes) and remove that, rather than widening a timeout (filed 2026-12-07) | test: hst-play --lib
- [~] **B976a** Controllers / Match lobby backdrop with the safe zone on: dark shaded bars down the left and right inside the frame (context/notes/uploads/20261207-100832-image.png, 20261207-100722-image.png). B976 could not reproduce it: the wall reached the window's edges on desktop with safe area 10%, HST_SAFE, aspect 4:3 / 16:9 + margin, Menu Size 50%, a live Safe Area change and the in-match pause Controllers (journal 2026-12-07-b976-controllers-header). Needs from the human: which build and platform, the window size, and settings.txt (aspect, safe_area, menu_size). Then reproduce with --shot and make the wall reach the window's edges like the other menus. Check: before/after --shot in that setup. | files: crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/safe_reach.rs, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/online/draw.rs BLOCKED: needs the human: build/platform, window size and settings.txt from the machine that showed the side bars (asked 2026-12-07 10:59)
- [ ] **B975a** Online lobby rows area scrolls when the rows don't fit at the window's size (B975 fixed the size to the window alone but added no scroll): follow the selected row with pad/keys, wheel/drag on mouse/touch, header and key legend fixed. Cases left where it can overflow: the relay notice band or a doubles cup's team line over the cards, or the touch pad lane at its 0.6 floor (online/lobby_scale.rs fits() leaves these out). Check: --shot HST_MENU=lobby-relay at Menu Size 150% and 200%, 16:9 and 800x450, cards keep a row of tiles or scroll. | files: crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/lobby_scale.rs, crates/hst/src/play/main_menu/online/lobby_scroll.rs, crates/hst/src/play/main_menu/online/lobby_scroll_tests.rs
- [ ] **F105** Build the option a person approves on concept K23's page: Handicap as F-S stat grades per player (split into F105a, F105b) | files: crates/hst-play/src/play/handicap.rs, crates/hst/src/play/main_menu/handicap.rs, crates/hst-sim/src/player.rs, crates/hst-play/src/play/offbeat/stats.rs, crates/hst-base/src/grades.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/roster/stats.rs, crates/hst-base/src/net.rs, crates/hst-play/src/play/netplay.rs | size: complex
- [ ] **F105b** Handicap sheet UI (K23, page https://claude.ai/artifact/5KY1mnEC4qoWafnwcJ9ceD): only 1P sets handicaps locally and only the host online, other cards read-only with a 'Set by 1P'/'Set by host' pill. △ (keyboard L) opens the sheet on the card: on the Ready to play? screen, and for the host on a hovered lobby seat (replaces L2/R2). Sheet: five grade steppers in the roster meter style (6 steps, grades.png letters, S gold glow), a changed row shows a faded own-grade letter and pale ghost steps, an All-five row, □ resets the player to default (own grades, assist off; the sheet is modal so □ never removes the player), sweet-spot assist toggle; the card pill says what changed. Lays out at any aspect ratio, including the narrow four-seat lobby cards; the end stats screen marks a handicapped player. Check: HST_MENU shots of the sheet on confirm and lobby. | files: crates/hst/src/play/main_menu/handicap.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/roster/stats.rs | after: F105a | test: handicap — Sheet buttons (user 2026-12-07): △ opens the sheet; inside it ✕ or △ saves the changes and closes; ○ closes without saving (back to what it was before opening); □ resets the player to default (own grades, assist off), still unsaved until ✕/△. Keyboard: L opens, Enter/L save, Esc cancel, the legend shows them.
- [~] **B967** (follow-up, high) Back from the post-point celebration shot to the court, one stale frame from an earlier dissolve flashes before the fade (seen by the user in a debug build): the cut back must dissolve straight from the celebration's last frame to the next point's set-up, never showing an older held picture. Likely the held image (Rig) still holds a previous point's frame when the cut back starts, or the composite quad shows before the copy pass has written this shot's frame. Check: a test or --shot sequence over two points in a row showing the frame shown at the cut back is the current shot's last frame, not the previous point's. | files: crates/hst-play/src/play/cutaway_dissolve.rs, crates/hst-base/src/dissolve.rs — User wants to approve before it lands: once the fix works, publish an Artifact page (labels above each picture) with BEFORE (main) and AFTER (fix) frame strips over the cut back from the celebration shot, same point, same frames, cropped to the screen; then end with tools/done.sh B967 '<msg>' --blocked 'CONFIRM: approve the before/after page <URL> to land the fix' so the fix waits on wip/B967 for the OK, not merged. BLOCKED: CONFIRM: approve the before/after page https://claude.ai/artifact/7fV7qW6AHUMnE7ZsXidbWe to land the fix (asked 2026-12-07 10:13)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B977** (follow-up, normal) Find a lobby: the bottom info line (e.g. "Lobby 0's lobby: OK joins, then you pick your characters.") is drawn over the navy lobby bar and Join at 16:9, 4:3 and 21:9; move the bar and Join above the info line, or the line below them, so both read clearly at any aspect | files: crates/hst/src/play/main_menu/online/find_page.rs
- [ ] **T145** (follow-up, normal) play::match_stats::tests::singles fails only beside other tests (the 12:34 match-time digits assertion at its line ~933; it passed 3 of 3 alone, failed once in a parallel play:: run on 2026-12-07). Find the shared state it reads and make it pass in any company. | files: crates/hst-play/src/play/match_stats.rs | test: play::match_stats::tests::singles
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
