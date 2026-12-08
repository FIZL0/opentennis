# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1008** Mouse/tap targets for actions only a pad button reaches (the touch pad's labelled buttons do them on a phone, a desktop mouse can't): Controllers' Start/Done and Add COM, the character tiles' Favorite, Gauntlet's Page/Select/Card, the challenge list's and tournament standings' Card/Page, Continue's Delete, the umpire picker's Hear voice, the replay prompt's chips. A pill or a tap area each, as the other menus' (B221). Check: a pointer test per screen | files: crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/tour_screen.rs, crates/hst/src/play/main_menu/continue_screen.rs, crates/hst/src/play/main_menu/umpire_picker.rs, crates/hst-play/src/play/instant_replay/hints.rs | after: B1004
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B1011** (follow-up, normal) Instant replay slow motion by shot type: spec (decompile) the replay director's choice of slow-motion row per highlighted shot. B996 matched the common row (slow from the hitter's swing over the close-up), but the original's replays 1, 4, 7 and 8 in B996's 9-replay recording (context/b996/run1/orig.txt, slot 5) slow other ticks: a different row, and twice in replay 8. Spec first (clean-room), then port in replay_pace's ramps; check by the B996 frame-loop test (feel.rs) extended with each row | files: crates/hst-play/src/play/replay_pace.rs, crates/hst-play/src/play/replay_camera/feel.rs | after: B996 BLOCKED: DECIDE: B1011 landed only part of its work "Instant replay slow motion by shot type: spec (decompile) the replay…" (what landed: spec: Instant replay slow motion by kind of point: spec of t), and nothing is filed for what it left undone. What now? [File the rest as a task (recommended) / Start it again / Tick it done] (asked 2026-12-08 13:54)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
