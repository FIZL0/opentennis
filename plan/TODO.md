# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **B961** (follow-up, high) Online matches ignore the fps cap: B958 saw an online match log 'fps cap 120' yet run at 240 fps, while offline honours --fps 120 (journal research/journal/2026-12-06-b958-online-frame-cost). On phones running uncapped wastes battery and can heat-throttle into frame drops. Find why the frame limiter is skipped or overridden in online matches and make it apply exactly as offline. Check: local host+join (hst net host doubles --bots --relay off --play, hst net join) with the cap at 60 and 120 and HST_FPS on both: measured fps sits at the cap; netplay and rollback tests still pass. | files: crates/hst-base/src/graphics.rs, crates/hst-play/src/play/netplay.rs, crates/hst-play/src/play/rollback.rs | after: B958 BLOCKED: DECIDE: B961 landed only part of its work "Online matches ignore the fps cap: B958 saw an online match log 'fps…" (what landed: repair the merge into main: clippy's manual_chunks lint on t), and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done] (asked 2026-12-06 10:49)
- [ ] **V8** Release: bump the version where the project keeps it, per its versioning rules (agent-runner's: docs/SETUP.md#versions), move CHANGELOG.md's Unreleased entries under the new version heading, commit to main so the release workflow tags and publishes it. Check: the release workflow passed (gh run list) and gh release view shows the new tag | after: all | held: yes
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B960** (follow-up, normal) Online desync check formats the whole match state as text every 30 ticks (~130 us on desktop, a spike on phones): hash the state without building the text, keeping desync reports (B958 journal) | files: crates/hst-play/src/play/rollback.rs, crates/hst-play/src/play/snapshot.rs | test: rollback
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
