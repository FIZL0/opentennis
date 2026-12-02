# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B836** Aloha Beach: the plane that flies over after a game or set is won makes no engine sound (user 2026-12-02). B261 ported the plane (court 2, trigger type 6, sound 30, volume from its z, re-panned each tick) but never checked it by ear against the game. Find why it is silent: the play never starts, the volume/pan is wrong (e.g. 0 or the mixer's falloff), the sound id/bank is wrong, or the plane doesn't trigger at all (B261 noted its trigger misses named-point kind 4). Check: win a game on Aloha Beach with PCSX2's audio next to ours (tools/screenshot.sh for timing), hear the plane in both; a test pins that the flyover's play starts with a non-zero volume. | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-base/src/audio.rs, crates/hst-play/src/play/heard.rs, crates/hst-sim/tests/npc.rs — your answer (DECIDE Should the Aloha Beach plane's engine follow the Sound Effects slider, so it's heard over the applause? [Yes (recommended) / No, keep Ambience]): Yes
- [ ] **B830a** (follow-up, high) Find the cause of the pink hand sliver after an early match quit (B830 only added a reset on page open; never reproduced). Follow the B693-style lead: fade/alpha or mirror state left on a shared mesh/material by the intro. Walk match/tournament select and settings after an early quit. Check that the reset on page open causes no one-frame hand flicker. Ideally replace the hand-spoiled test with one that really quits a match during the intro. | files: crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/play/intro.rs, crates/hst-base/src/effects.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B847** (follow-up, normal) Aloha Beach: the plane after a won game flies on past where the original's ends: ours reaches z ≈ −637 before the post-point reset stops it, the original resets at z ≈ −406 (≈3.1 s, B261's RAM capture). Find why our reset comes later and match the original's timing; check against a PINE capture of the plane's z (research/journal/2026-12-02-b836-plane-engine/scripts/b836_plane.py). | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-sim/tests/npc.rs
- [ ] **B848** (follow-up, normal) Aloha Beach plane: it also flies after a game won on the original's fourth named-point kind (a passing or diving winner flag the swing sets), which ours never tells apart, so ours flies less often. Port that kind into the trigger's named check; check against the game over PINE (point kind 4 at the game's end). | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-sim/tests/npc.rs
- [ ] **B849** (follow-up, normal) Challenge team-up (online): the host's end-of-match menu still shows the online Rematch and Back to Lobby; give it Next Match / Try Again like an offline Challenge match while guests keep Back to Lobby | files: crates/hst-play/src/play/match_stats/next.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/online/team.rs | after: B837 | test: challenge
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
