# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B997** (follow-up, high) Instant replay starts partway into the point (user 2026-12-08): it should start where the original's does (the serve set-up). Find where the replay's saved state/pads begin vs the point's start, compare the first replay frame with the original in PCSX2, and fix so it starts at the same moment; a test checks the replay's first tick is the point's serve set-up. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play/replay_pace.rs | after: B994
- [ ] **B1002** (follow-up, high) Make GPU memory trouble survivable on any device, not just one phone model (follow-up to B998, Mali-G57 dies ~5 s after the main menu with wgpu DeviceLost 'Out of memory'; never reproduced). No model- or driver-specific branches. 1) Keep the descriptor-pool fallback driver-agnostic: any pool refusal retries smaller, logs at error level, never a silent OutOfMemory. 2) On a wgpu device loss or out-of-memory on any GPU (Android, iOS, desktop), recover instead of crashing: recreate the device/surface and drop to a lighter graphics preset (lower resolution scale, no MSAA), with a log line saying so; an exit after a device loss must not panic over the swapchain semaphore. Check: unit test for the pool fallback; a forced device loss (debug env or test hook) recovers to the menu on desktop; Android build compiles. | files: third_party/wgpu-hal/src/vulkan/descriptor.rs, third_party/wgpu-hal/src/vulkan/swapchain/native.rs, crates/hst/src/main.rs
- [ ] **B996** Instant replays don't feel like the original (user 2026-12-08): play several replays in ours and the original in PCSX2 side by side and list every difference in when they trigger, pacing/slow-motion, cuts, hints/marker, sound and how they end and hand back to play; fix each so it matches by eye (in-match presentation rule), without touching sim RNG or match timing. Journal the comparison with the context/ screenshots named. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_pace.rs, crates/hst-play/src/play/instant_replay/hints.rs, crates/hst-play/src/play/replay_camera.rs — after: B994, B995 (same files; do the feel pass once score and camera are fixed) — user 2026-12-08: no culling and no anti-blocking (hiding or moving things that block the view of the court) during replays; not a difference to fix. — From B995's recording of the original's replays (context/b995/run1/cams.bin, research/journal/2026-12-08-b995-replay-camera-ground/scripts/b995_replay_cams.py): serve shot ~4 vsyncs, tracking 0x06, stroke close-up ~80-117 vsyncs (ours are much shorter in ticks; check against replay pacing), bounce/closing shot ~100 vsyncs, then the post-point cut-away 0x61-0x68. Per-shot side-by-side screenshots weren't taken in B995.
- [ ] **B994** (follow-up, high) Point isn't scored after an instant replay (user 2026-12-08): after a replay plays out the score doesn't count the point. Reproduce (CPU match, let a decision replay run and press □ for one), compare the scoreboard before/during/after the replay with the original in PCSX2 at the same moment, and fix so the point lands exactly once at the same time the original awards it; a test plays a point with a replay and checks the score after it matches the run without one. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B1000** (follow-up, normal) Find what else decides a replay stroke close-up's orbit side. In forced replays (B995) shots 0x2d, 0x37, 0x38, 0x3d, 0x43 and 0x4d are always shown from the hitter's other side, but slot 5's natural match-point replay (B172's fixture) shows 0x38 on the scripted side. Record several natural replays in one match (no forcing) and compare. Also close the remaining eye offsets against the game's camera: 0x45 at 2.6 m, 0x5a at 2.4 m, and 0x54/0x58 vary per point in the game but are constant in ours. Journal in research/journal/2026-12-08-b995-replay-camera-ground/. | files: crates/hst-sim/src/cutaway.rs, crates/hst-play/src/play/replay_camera.rs, research/journal/2026-12-08-b995-replay-camera-ground/scripts/b995_replay_cams.py | after: B995
- [ ] **B1001** (follow-up, normal) (follow-up to B999) Main menu still slow on Mali-G57 after the soft pictures? Measure on the XT2575-1 (HST_PASSES=1 / HST_FPS=1 log at the Phone preset). If graph+submit is still well over 16 ms, idle the menu process's empty scene Camera3d while calm is asked (clear once, then is_active=false; wake on target size or clear colour change), without breaking mode.rs warm/unwarm. Also mix court mods' photos into soft pictures (soft_backdrop.rs keeps disc courts only). | files: crates/hst-base/src/graphics.rs, crates/hst-base/src/calm.rs, crates/hst/src/play/main_menu/soft_backdrop.rs | after: B999
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
