# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B997** (follow-up, high) Instant replay starts partway into the point (user 2026-12-08): it should start where the original's does (the serve set-up). Find where the replay's saved state/pads begin vs the point's start, compare the first replay frame with the original in PCSX2, and fix so it starts at the same moment; a test checks the replay's first tick is the point's serve set-up. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play/replay_pace.rs | after: B994
- [ ] **B996** Instant replays don't feel like the original (user 2026-12-08): play several replays in ours and the original in PCSX2 side by side and list every difference in when they trigger, pacing/slow-motion, cuts, hints/marker, sound and how they end and hand back to play; fix each so it matches by eye (in-match presentation rule), without touching sim RNG or match timing. Journal the comparison with the context/ screenshots named. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_pace.rs, crates/hst-play/src/play/instant_replay/hints.rs, crates/hst-play/src/play/replay_camera.rs — after: B994, B995 (same files; do the feel pass once score and camera are fixed) — user 2026-12-08: no culling and no anti-blocking (hiding or moving things that block the view of the court) during replays; not a difference to fix.
- [ ] **B994** (follow-up, high) Point isn't scored after an instant replay (user 2026-12-08): after a replay plays out the score doesn't count the point. Reproduce (CPU match, let a decision replay run and press □ for one), compare the scoreboard before/during/after the replay with the original in PCSX2 at the same moment, and fix so the point lands exactly once at the same time the original awards it; a test plays a point with a replay and checks the score after it matches the run without one. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play.rs
- [ ] **B995** (follow-up, high) Instant replay camera sometimes sits under the court (user 2026-12-08): during a replay some shots put the eye in the ground. Find which replay shot (serve, marked shot, closing) and which points cause it, compare with the original's replay camera at the same point in PCSX2 (screenshots side by side in context/), and fix the shot placement so it matches the original by eye and never goes below the court; a test runs the replay picks over recorded points and checks the eye height stays above the ground. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-sim/src/cutaway.rs, crates/hst-sim/tests/replay_camera.rs — user 2026-12-08: the replay cameras aren't in the right spots in general, not only under the court: match every replay shot's placement and cut timing to the original by eye, side-by-side screenshots per shot. — user 2026-12-08: no culling and no anti-blocking (hiding or moving things that block the view of the court) during replays; don't build or keep any for replay cameras.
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
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
