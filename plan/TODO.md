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

- [ ] **B1001** (follow-up, normal) (follow-up to B999) Main menu still slow on Mali-G57 after the soft pictures? Measure on the XT2575-1 (HST_PASSES=1 / HST_FPS=1 log at the Phone preset). If graph+submit is still well over 16 ms, idle the menu process's empty scene Camera3d while calm is asked (clear once, then is_active=false; wake on target size or clear colour change), without breaking mode.rs warm/unwarm. Also mix court mods' photos into soft pictures (soft_backdrop.rs keeps disc courts only). | files: crates/hst-base/src/graphics.rs, crates/hst-base/src/calm.rs, crates/hst/src/play/main_menu/soft_backdrop.rs | after: B999
- [ ] **B1003** (follow-up, normal) Find what moves the instant replay's closing shot 0x54's eye per point (0.00–2.35 m off the game's over slot 5's forced replays; it follows its target's yaw at 9 m), and 0x53 (up to 1.3 m) and 0x58 (up to 1.8 m on some points). Fixtures and the shot_sides analysis: research/journal/2026-12-08-b995-replay-camera-ground/2-B1000-REPLAY-SIDES-FINAL.md. | files: crates/hst-sim/src/cutaway.rs, crates/hst-sim/tests/replay_camera.rs | after: B1000
- [ ] **B1011** (follow-up, normal) Instant replay slow motion by shot type: spec (decompile) the replay director's choice of slow-motion row per highlighted shot. B996 matched the common row (slow from the hitter's swing over the close-up), but the original's replays 1, 4, 7 and 8 in B996's 9-replay recording (context/b996/run1/orig.txt, slot 5) slow other ticks: a different row, and twice in replay 8. Spec first (clean-room), then port in replay_pace's ramps; check by the B996 frame-loop test (feel.rs) extended with each row | files: crates/hst-play/src/play/replay_pace.rs, crates/hst-play/src/play/replay_camera/feel.rs | after: B996
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
