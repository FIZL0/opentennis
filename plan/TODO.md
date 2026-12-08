# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B984** Replay-only bounce effects: port what research/journal/2026-10-26-b680-bounce-court-fx/SPEC.md left 'deferred to B72' (grass blades and clay clods on a replay's first bounce, marks put back at replay start, smaller smash burst in the replay close-up cameras, the grass burst's rand() draws), and check whether a replay leaves rand()'s state as it found it (rand() before/after a forced grass-court replay). Must not touch the sim RNG or match timing; by eye vs the original. | files: crates/hst-play/src/play/foot_fx.rs, crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_camera.rs | after: B982
- [ ] **B983** Instant replay hints with our button prompts: show the original's on-screen replay marker during a replay and its button hints (after a point: □ replays the last point; during a replay: ✕ skips to the next shot, ○ ends it), drawn with our own glyphs for the player's device (key_hints/glyph_sheet: pad, keyboard, touch). Take wording, placement and timing from the original (tools/screenshot.sh after a point and mid-replay), no guesses. The on-screen touch pad shows □ after the point and hides it during serve and rally; Settings → Controls names □ 'Replay last point / menu delete'. Lays out at any aspect ratio. Check: --shot captures next to the original's at the same moments, 4:3 and 21:9. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/key_hints.rs, crates/hst-play/src/play/glyph_sheet.rs, crates/hst-play/src/play/touch_pad.rs, web/touch.js, crates/hst/src/play/main_menu/options.rs | after: B982
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B985** (follow-up, normal) Touch pad: show □ (Replay) in a match while an instant replay can still be asked for (replay_choice cap, instant_replay::askable), hide it once used up; today B765 hides □ in matches so touch players can't ask for a replay | files: crates/hst-play/src/play/touch_pad.rs, web/touch.js
- [ ] **B989** (follow-up, normal) An instant replay lets rand() run on as the original does (no restore at replay start, plus the original's fast-forward draws at replay start), so points after a replay get the same seeds as the original; B984 found the original never rewinds rand() and the next point's seed differs after a replay (research/b984_rand_replay.py) | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs | after: B984
- [ ] **B990** (follow-up, normal) Check which replay cameras count as far for the replay smash burst's 0.5 smaller clods: the spec says camera modes 6..10 (five close-ups) but ReplayCamera::close_up covers four shots; B984 uses !close_up() | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/bounce_debris.rs | after: B984
- [ ] **B991** (follow-up, normal) Record a forced grass replay's first-bounce blades (size, spins, motion, aging) and clay clods from PCSX2 and make the replay bounce debris pool bit-exact against it; B984 ported it from the spec and checked only draw counts | files: crates/hst-sim/src/effect.rs, crates/hst-sim/tests/bounce_debris.rs | after: B984
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
