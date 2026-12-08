# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B997** (follow-up, high) Instant replay starts partway into the point (user 2026-12-08): it should start where the original's does (the serve set-up). Find where the replay's saved state/pads begin vs the point's start, compare the first replay frame with the original in PCSX2, and fix so it starts at the same moment; a test checks the replay's first tick is the point's serve set-up. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play/replay_pace.rs | after: B994
- [ ] **B998** (follow-up, high) (follow-up to B973, high) Android Mali-G57 (XT2575-1, driver r38p1, Android 16) now gets to the main menu, then dies ~5 s in: wgpu 'Caught DeviceLost error: Unknown Out of memory' right after a gamepad connects and new UI pipelines/images arrive, then a wgpu-hal panic on exit (swapchain/native.rs:400 SwapchainAcquireSemaphore still in use). Suspect the B973 descriptor-pool patch: when a FRESH pool refuses with ERROR_FRAGMENTED_POOL/OUT_OF_POOL_MEMORY, alloc_set returns DeviceError::OutOfMemory silently, which wgpu turns into device lost. The Mali blob may refuse even a fresh pool (pool sizing: count*capacity per type, or a per-type limit). Fix: on a fresh-pool refusal retry with a smaller capacity (down to 1 set) and/or one pool per allocation before giving up; log every refusal at error level so it shows with Bevy's default wgpu=error filter (the B973 warn! never reaches the Android log). Also make the exit after a device loss not panic (or at least not mask the real error). Menu was GPU-bound too (graph+submit ~60 ms every frame at Phone preset 67%/msaa 2x): note it in the journal, separate task if it isn't the cause. Check: unit test in descriptor.rs for fresh-pool refusal -> smaller pool succeeds, refusal at capacity 1 -> OutOfMemory (no spin); Android build compiles. Log: context/notes/uploads/20261208-082052-hst-log_1.txt; previous: context/notes/uploads/20261207-093338-hst-log.txt | files: third_party/wgpu-hal/src/vulkan/descriptor.rs, third_party/wgpu-hal/src/vulkan/swapchain/native.rs, crates/hst/src/main.rs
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

### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
