# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F63** Build the option a person approves on concept K14's page: Menu scene change: original-style zoom/blur fade between menu screens instead of the slide | files: crates/hst/src/play/main_menu/slide.rs, crates/hst/src/play/main_menu/slide/zoom.rs — approved (https://claude.ai/artifact/5A8VJQMxaKjhHmU2wUxfRS): option A: dissolve like the original. Between points, court view to player close-up and back: a plain ~14-frame alpha blend (about 1/4 s) both ways, both cameras still drawing and animating; the score board and pop-ups fade with the shot they belong to. No blur, no zoom, no dip to black. Presentation only: no sim RNG or match-timing change, replay tests stay exact. The build is the in-match cutaway camera (crates/hst-play/src/play/alt_camera.rs and its renderer), not main_menu/slide.rs. Original frames: context/k-blurfade/orig/point_out, orig/point_in
- [ ] **B862** Match end: a white flash shows for a moment when the match ends (user video 2026-12-02), on the way into the Game, Set, Match board / ceremony. Find what draws it (a fade, a cleared frame, a texture shown before it loads, a camera cut) and remove it so the cut is clean. Check: --shot frames across the match-end moment show no all-white or bright frame. | files: crates/hst-play/src/play/match_stats/**, crates/hst-play/src/play.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B850** (follow-up, normal) Menu hand pink sliver after an early match quit: check the GPU side the mode switch keeps (skin buffers, mesh slabs, uploaded textures). B830a ruled out every main-world cause: the menu builds a new hand after each match. Capture with the renderer on: quit mid court flyover (no start-key skip), then a page change inside the menu frame by frame | files: crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/mode.rs | after: B830a BLOCKED: not reproduced: a per-frame capture after a quit about 3 s into a daily and a page walk show a normal hand; quitting mid-flyover not reached (intro ends under the loading cover); a standalone Bevy probe rules out a stale vertex slab. Unblocks with a user capture/screenshot of the sliver plus platform, renderer, settings and the steps (mode, when quit, which page) (asked 2026-12-02 11:29)
- [ ] **B869** (follow-up, normal) Doubles lobs: app test of a lob at a human + CPU team: the CPU partner gives way to a chasing human, except when it is over 1 m nearer the net with a run under 2.5 m, where both lock on and the CPU hits first (seen twice in the original, journal 2026-12-02-b861-doubles-lob 2-B861A) | files: crates/hst-play/src/play/doubles_lob.rs | after: B861a
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
