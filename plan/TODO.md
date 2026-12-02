# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B836** Aloha Beach: the plane that flies over after a game or set is won makes no engine sound (user 2026-12-02). B261 ported the plane (court 2, trigger type 6, sound 30, volume from its z, re-panned each tick) but never checked it by ear against the game. Find why it is silent: the play never starts, the volume/pan is wrong (e.g. 0 or the mixer's falloff), the sound id/bank is wrong, or the plane doesn't trigger at all (B261 noted its trigger misses named-point kind 4). Check: win a game on Aloha Beach with PCSX2's audio next to ours (tools/screenshot.sh for timing), hear the plane in both; a test pins that the flyover's play starts with a non-zero volume. | files: crates/hst-play/src/play/npcs.rs, crates/hst-sim/src/npc.rs, crates/hst-base/src/audio.rs, crates/hst-play/src/play/heard.rs, crates/hst-sim/tests/npc.rs — your answer (DECIDE Should the Aloha Beach plane's engine follow the Sound Effects slider, so it's heard over the applause? [Yes (recommended) / No, keep Ambience]): Yes
- [ ] **B830** (follow-up, high) Daily challenge: after quitting a match back to the Daily challenge page, the row cursor (hand/arrow) draws as a stretched pink sliver across the rows instead of its normal shape (user screenshot context/notes/uploads/20261202-084652-image.png). Likely the Tex::Cursor quad or its texture/mesh is stale or overwritten after the match tears down. Reproduce with a --shot run that plays a daily match, quits, returns; fix; check whether other menu pages show the same after a quit; add a test that the cursor quad keeps its size/UVs after returning from a match. | files: crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu.rs — you said, on BLOCKED Tell me how you got the Daily challenge hand to turn pink after a match; I can't make it happen: do this instead: User: it happened when they quit a match right after starting it (during the opening, before real play). Reproduce that way: start a Daily match, pause and quit within the first seconds (intro/walk-on/first serve), return to the Daily page. Suspect something left mid-way by the match intro (a fade/alpha, mirror or material state on a shared mesh, texture or material the menu hand also uses; compare the left-handed fade bug B693), not the hand's own box. Fix the cause; also have the menu put the hand's shared look back to normal whenever a menu page opens, so match leftovers can't reach it. Keep the existing test and add one for the early-quit path.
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
