# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **T125** (follow-up, critical) make the test `play::main_menu::mods_screen::tests::a_listing_elsewhere_keeps_the_cursor` robust: it failed under load in T60's merge gate and passed alone. Find what it races (wall-clock time, shared ports or files, other processes) and remove that, rather than widening a timeout (filed 2026-12-06) | test: play::main_menu::mods_screen::tests::a_listing_elsewhere_keeps_the_cursor
- [ ] **B962** Settings > Save Bug Report works only once per launch: pressing it again does nothing (no new zip, no message). Make every press save a fresh report and show its outcome. Also the folder window it opens (modstore::open, xdg-open) takes focus away from the game: open it without raising/focusing it (or don't open it again if already shown) so the game keeps focus. Check: an options test that two saves in a row each write a report; by hand on desktop the game window stays focused. | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst-base/src/modstore.rs, crates/hst-base/src/bug_record/report.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **T61** (follow-up, normal) Take the disc turn before reading match_s05.bin in the US 60 Hz test helper, so the US tests waiting on it don't each hold the 220 MB recording (T54 found the same in the European helper) | files: crates/hst-play/src/play/fifty_hz.rs | after: T54
- [ ] **T123** (follow-up, normal) keep the hst-play test binary under about 1.5 GB when the gate runs it: its heavy tests (netplay match tests, fifty_hz recording tests, save_game, each 500 MB to 1.2 GB when run alone) overlap and reach 2.6-3 GB, which made the merge's memory watch end the run (T48-T59 found no single test growing); let at most one or two of them run at once through a shared test lock (like fifty_hz's existing EU_DISC lock) in a new heavy_tests module; measured per-test peaks are in T58's journal | files: crates/hst-play/src/play/netplay.rs, crates/hst-play/src/play/fifty_hz.rs, crates/hst-play/src/play/save_game.rs, crates/hst-play/src/play/heavy_tests.rs
- [ ] **T124** (follow-up, normal) make the test net::thread::merge::tests::two_lone_quickplay_lobbies_merge robust: it failed once in T60's full hst-base run (still two lobbies of one after 30 s, both hosted) and passed alone and in two more full runs. Find what it races (other tests' lobbies, shared statics, wall-clock) and remove that rather than widening the 30 s | files: crates/hst-base/src/net/thread/merge/tests.rs, crates/hst-base/src/net/thread/merge.rs | test: two_lone_quickplay_lobbies_merge
- [ ] **T126** (follow-up, normal) cap how many netplay match tests build their peers' worlds at once (a shared turn counter in the `matches` test module, e.g. at most 4), so a run of `play::netplay::` stays well under 8 GB at any thread count. Today 16 threads peak at 7.4 GB and the memory watch ended one run at 7.6 GB (T63's journal has the per-test peaks). Leave the wall time about the same at the gate's thread count. | files: crates/hst-play/src/play/netplay.rs | after: T63
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
