# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F108** Pause shows who paused, and guards the other players' buttons. In matches with more than one human (local multi-pad and online), the pause screen names the player who paused: their player-colored hand cursor with a 'P1' (etc.) label, laid out at any aspect ratio. For a short moment after opening (about 0.5 s), ignore every other player's buttons on the pause menu so nobody's mid-rally presses act on it; the pauser can navigate at once. Local: per-pad. Online: the remote side sees who paused (the pause already reaches it as net_pause) and its own inputs are held for the same moment. Single-human matches unchanged. No sim RNG or match-timing change. Check: unit tests for the input guard (other pad blocked inside the window, pauser not, all free after), and a --shot of a 2-human pause showing the P2 hand label. | files: crates/hst/src/play/main_menu/pause.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu/cursor.rs, crates/hst-play/src/play/netplay.rs, crates/hst-play/src/play.rs
- [ ] **B984** Replay-only bounce effects: port what research/journal/2026-10-26-b680-bounce-court-fx/SPEC.md left 'deferred to B72' (grass blades and clay clods on a replay's first bounce, marks put back at replay start, smaller smash burst in the replay close-up cameras, the grass burst's rand() draws), and check whether a replay leaves rand()'s state as it found it (rand() before/after a forced grass-court replay). Must not touch the sim RNG or match timing; by eye vs the original. | files: crates/hst-play/src/play/foot_fx.rs, crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_camera.rs | after: B982
- [ ] **F107** Instant replay settings, so players can't spam replays: in Settings → Match add 'Instant replays' (On / Asked only / Off: Off also turns auto replays off) and 'Replays per point' (1, 2, 3, unlimited; default 1): how many times □ may replay the same point; once used up the □ hint hides. With the defaults a match still plays exactly as the original (replay tests bit-exact). Online: the host's settings apply to both sides, and □ asks for at most one replay of a point (no replaying again and again), whatever the setting; auto replays play in lockstep on both machines; a guest's □ does nothing beyond that. Check: tests for the per-point cap and the online cap (rollback/lockstep stay in sync with a replay asked for), and the settings page at any aspect ratio. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/netplay.rs, crates/hst-play/src/play/rollback.rs, crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu.rs | after: B982
- [ ] **B983** Instant replay hints with our button prompts: show the original's on-screen replay marker during a replay and its button hints (after a point: □ replays the last point; during a replay: ✕ skips to the next shot, ○ ends it), drawn with our own glyphs for the player's device (key_hints/glyph_sheet: pad, keyboard, touch). Take wording, placement and timing from the original (tools/screenshot.sh after a point and mid-replay), no guesses. The on-screen touch pad shows □ after the point and hides it during serve and rally; Settings → Controls names □ 'Replay last point / menu delete'. Lays out at any aspect ratio. Check: --shot captures next to the original's at the same moments, 4:3 and 21:9. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/key_hints.rs, crates/hst-play/src/play/glyph_sheet.rs, crates/hst-play/src/play/touch_pad.rs, web/touch.js, crates/hst/src/play/main_menu/options.rs | after: B982
- [ ] **T148** (follow-up, high) Clear the RustSec advisories (GitHub #6, #7, #8): cargo deny check advisories reports chrono 0.4.45 unmaintained (RUSTSEC-2026-0543), url 2.5.8 (RUSTSEC-2026-0592), curve25519-dalek 5.0.0 AVX-512 (RUSTSEC-2026-0620) and serde_json 1.0.151 (RUSTSEC-2026-0649, -0650), plus yanked async-executor, clipboard-win, pin-project-lite. For each: cargo update -p first; else bump the crate that pulls it in (cargo tree -i); only when no fixed release exists, add it to deny.toml ignore with a one-line reason (e.g. curve25519-dalek: we never build the avx512 backend). Then close #6, #7, #8 with gh issue close -c naming the commit. Check: cargo deny check advisories passes, gate green. | files: Cargo.lock, Cargo.toml, deny.toml, crates/*/Cargo.toml
- [ ] **B982** (follow-up, high) Turn instant replays back on (they were switched off after B127: a won game went back to deuce during its replay). Remove the REPLAYS off switch in instant_replay.rs, find and fix why a replay could touch the score (stale snapshot restore, point-end scoring re-run, replay state leaking into the live match), and keep auto replays on the points the original picks (hst_sim::instant::decide). Check: a test that a game-winning point plus its replay keeps the game won and the score unchanged, the bot-match replay tests stay bit-exact, and --shot captures of an ace replay and a match-point replay look like the original's (tools/screenshot.sh). | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play.rs, crates/hst-sim/src/score.rs, crates/hst-sim/src/flow.rs | test: instant_replay
- [ ] **B981** Profile pop-up (home's name chip): choosing the Name row (it shows Set your name) does nothing; it should open the name keys, with a tap, a click and ✕ alike, on desktop, phone and in the Steam Deck/controller path. Reproduce each way first (keys path: profile_step NAME -> name_keys_from_home; pointer path: pointer/point.rs only moves the pop-up's selection, a tap may never press ✕; also check the keys aren't drawn under the pop-up or closed at once). Fix every path, and the Daily challenge's 'Set your name for the leaderboard' line too if it has the same fault. Test: a tap and ✕ on Name both leave the name keys open. | files: crates/hst/src/play/main_menu/clubhouse/profile.rs, crates/hst/src/play/main_menu/clubhouse/tests_profile.rs, crates/hst/src/play/main_menu/pointer/**, crates/hst/src/play/main_menu/online/settings.rs, crates/hst/src/play/main_menu/daily_challenge/name.rs | test: tests_profile
- [ ] **B980** Phone home screen (iOS/Android): the chosen tile's description line under the tiles is missing, and the tiles sit lower than on desktop. It stays that way with a controller in hand (user screenshot 2026-12-07, iPhone landscape, 1 pad). Wanted: lay out the Clubhouse home like desktop (tiles at the desktop height, the description shown) whenever a controller is driving the menu; keep the touch layout only while playing by touch. Check: phone-sized --shot with a pad seat shows the description and matches desktop's layout; touch-only still lays out as now; clubhouse layout tests pass at every aspect. | files: crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst/src/play/main_menu/step_sys.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/osk.rs | test: clubhouse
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
