# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B853** Court intro: spectators don't clap while the intro's applause plays (user 2026-12-02). In the original, the NPC crowd plays its clap animation (and clap marks) during the pre-match court intro while the clapping sound runs; ours stands still. Find what the original starts at the intro (which figures, which motion, start/stop frames, tied to the applause cue) and match it, spec first (clean-room) then port. Check side by side vs tools/screenshot.sh during the intro; must not touch the sim RNG or match timing unless the original draws from them | files: crates/hst-sim/src/npc.rs, crates/hst-sim/src/cutaway.rs, crates/hst-play/src/play/npcs.rs, crates/hst-play/src/play/npcs/**, crates/hst-play/src/play/intro.rs, crates/hst-sim/tests/npc_intro.rs | test: walkers_cheer_through_the_intro | journal: research/journal/2026-12-02-b853-intro-clap
- [ ] **B852** Ball model never rotates: the original turns the ball as it flies (watch a serve and a hit: topspin, slice, flat, lob, smash). Find how the original turns ball1.mdl (axis from the shot's spin or flight, rate, reset on serve toss/hit/bounce) spec first, then turn our ball in play.rs draw() the same way. Presentation only: match by eye, side-by-side tools/screenshot.sh vs --shot (or a short clip) of a serve and a rally hit; must not touch sim state or RNG (replay tests stay bit-exact). | files: crates/hst-play/src/play.rs
- [ ] **B851** Match intro: the 'Start the Match!' banner shows a texture pack's picture (the HD pack's disc art) instead of our sharp banner (B835's dress_start lets a pack win). Make ours win unless --original, as B845 did for the Game, Set, Match! zoom-in. Check: match_stats/intro tests pass. | files: crates/hst-play/src/play/match_stats/banner_art.rs, crates/hst-play/src/play/intro.rs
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
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
