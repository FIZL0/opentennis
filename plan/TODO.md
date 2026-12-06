# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B958** (follow-up, high) Online matches run at a lower frame rate than offline ones on the same PC (user 2026-12-06; 9070 XT, 1080p, 120 fps cap, vsync off, doubles, 1 human + 3 CPU, match report ~/.local/share/hst/match-debug/2026-12-05_19-37-41.txt; that session's full log was pruned from logs/). Reproduce with a local host+join online match (as in context/r21), run with HST_FPS on both, compare frame times to the same setup offline; find what costs the time per frame (rollback resims, snapshot save/restore, net polling on the main thread, per-frame allocations) and cut it so an online match holds the same fps as offline. Sim results must stay bit-exact (replay and netplay tests). Journal before/after frame-time numbers. Also keep more launch logs in logs/ (or never prune a log of a session that played an online match) so the next report has its full log. | files: crates/hst-play/src/play/netplay.rs, crates/hst-play/src/play/rollback.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-base/src/net.rs, crates/hst-base/src/net/**, crates/hst-base/src/logfile.rs, crates/hst-base/src/stall.rs
- [ ] **C52** Remove chat entirely (split into C52a, C52b) | files: crates/hst-base/src/chat.rs, crates/hst-base/src/lib.rs, crates/hst-base/src/net.rs, crates/hst-base/src/net/thread.rs, crates/hst-base/src/net/tests.rs, crates/hst-base/src/seats.rs, crates/hst-base/src/web.rs, crates/hst-play/src/play/touch_pad.rs, crates/hst-play/src/play/legend.rs, crates/hst/src/main.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/**
- [ ] **C52b** Remove chat from hst-base once the menus no longer use it: delete chat.rs, its lib.rs export, chat net messages and handlers in net/thread/seats/web and their tests. Check: tools/check.sh -p hst-base -p hst; grep -rniw chat crates finds nothing left. | files: crates/hst-base/src/chat.rs, crates/hst-base/src/lib.rs, crates/hst-base/src/net.rs, crates/hst-base/src/net/thread.rs, crates/hst-base/src/net/tests.rs, crates/hst-base/src/seats.rs, crates/hst-base/src/web.rs | after: C52a — Retry: the merge failed only on main's own breakage (clippy field_reassign_with_default in menu tests, then wasm unused touch_act); T45 fixed main 2026-12-06 00:34. Rebase your wip branch on main and re-run the gate.
- [ ] **B950** (follow-up, high) Find a lobby with Online on doesn't show the open lobbies: on iPhone (build 2.0.1) the Find a lobby page shows the player's own hosted lobby (roster cards, code S4AK, 'Online, joinable') under the 'Find a lobby' title instead of the list of lobbies to join. Find a lobby must always open the lobby list (Screen::Lobbies), Online on or off; hosting your own lobby must not replace it. Screenshot: context/notes/uploads/20261205-211110-IMG_6987.PNG. Check: a main_menu test that turns Online on (hosting), opens Find a lobby from the clubhouse and asserts the lobby list shows the found lobbies; --shot of that state. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/hosts.rs, crates/hst/src/play/main_menu/step_sys.rs, crates/hst/src/play/main_menu.rs — Retry: the merge failed only on main's own breakage (clippy field_reassign_with_default in menu tests, then wasm unused touch_act); T45 fixed main 2026-12-06 00:34. Rebase your wip branch on main and re-run the gate.
- [ ] **B951** (follow-up, high) iPhone keeps saying it can't connect to the relay while Online is on (build 2.0.1, relay setting n0 public, other players connect Direct fine). Find why the relay connection fails or flaps on iOS (iroh relay/net_report; app backgrounding, IPv6-only cellular, ATS/TLS, retry loop) and fix it; if the relay really is unreachable, say so once and keep trying quietly instead of repeating the message. Also: the in-game bug reports (Settings > report) from iOS carry no log at all (only mods + settings), so this couldn't be diagnosed from them: include the recent log lines (net/iroh at least) in the bug report zip. Check: net tests for the retry/message behaviour, a bug_record report test that the zip has a log file. | files: crates/hst-base/src/net.rs, crates/hst-base/src/net/thread.rs, crates/hst-base/src/net/tests.rs, crates/hst/src/play/main_menu/online/events.rs, crates/hst-base/src/bug_record/report.rs, crates/hst/src/main.rs — Retry: the merge failed only on main's own breakage (clippy field_reassign_with_default in menu tests, then wasm unused touch_act); T45 fixed main 2026-12-06 00:34. Rebase your wip branch on main and re-run the gate.
- [ ] **B945** Spamming emotes in the online lobby restarts them: a new emote must wait until the current one has finished, as in a match. Check: a test that a second flick during an emote is ignored (or queued) until it ends. | files: crates/hst/src/play/main_menu/plate_emote.rs, crates/hst/src/play/main_menu/previews.rs — Retry: the merge failed only on main's own breakage (clippy field_reassign_with_default in menu tests, then wasm unused touch_act); T45 fixed main 2026-12-06 00:34. Rebase your wip branch on main and re-run the gate.
- [ ] **V8** Release: bump the version where the project keeps it, per its versioning rules (agent-runner's: docs/SETUP.md#versions), move CHANGELOG.md's Unreleased entries under the new version heading, commit to main so the release workflow tags and publishes it. Check: the release workflow passed (gh run list) and gh release view shows the new tag | after: all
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
