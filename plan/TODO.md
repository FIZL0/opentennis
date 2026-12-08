# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **T148** (follow-up, high) Clear the RustSec advisories (GitHub #6, #7, #8): cargo deny check advisories reports chrono 0.4.45 unmaintained (RUSTSEC-2026-0543), url 2.5.8 (RUSTSEC-2026-0592), curve25519-dalek 5.0.0 AVX-512 (RUSTSEC-2026-0620) and serde_json 1.0.151 (RUSTSEC-2026-0649, -0650), plus yanked async-executor, clipboard-win, pin-project-lite. For each: cargo update -p first; else bump the crate that pulls it in (cargo tree -i); only when no fixed release exists, add it to deny.toml ignore with a one-line reason (e.g. curve25519-dalek: we never build the avx512 backend). Then close #6, #7, #8 with gh issue close -c naming the commit. Check: cargo deny check advisories passes, gate green. | files: Cargo.lock, Cargo.toml, deny.toml, crates/*/Cargo.toml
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
