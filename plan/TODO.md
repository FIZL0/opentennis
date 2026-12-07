# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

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

- [ ] **T123** (follow-up, normal) keep the hst-play test binary under about 1.5 GB when the gate runs it: its heavy tests (netplay match tests, fifty_hz recording tests, save_game, each 500 MB to 1.2 GB when run alone) overlap and reach 2.6-3 GB, which made the merge's memory watch end the run (T48-T59 found no single test growing); let at most one or two of them run at once through a shared test lock (like fifty_hz's existing EU_DISC lock) in a new heavy_tests module; measured per-test peaks are in T58's journal | files: crates/hst-play/src/play/netplay.rs, crates/hst-play/src/play/fifty_hz.rs, crates/hst-play/src/play/save_game.rs, crates/hst-play/src/play/heavy_tests.rs
- [ ] **T124** (follow-up, normal) make the test net::thread::merge::tests::two_lone_quickplay_lobbies_merge robust: it failed once in T60's full hst-base run (still two lobbies of one after 30 s, both hosted) and passed alone and in two more full runs. Find what it races (other tests' lobbies, shared statics, wall-clock) and remove that rather than widening the 30 s | files: crates/hst-base/src/net/thread/merge/tests.rs, crates/hst-base/src/net/thread/merge.rs | test: two_lone_quickplay_lobbies_merge
- [ ] **T127** (follow-up, normal) make play::netplay::tests::matches::four_peers_on_a_bad_network stop failing now and then in full hst-play runs (2 of about 13 runs, also with one test thread; always passes alone): its rounds are paced on real time (sleep to 16.7 ms), so a slow round under load may change what the peers see; find the failing assert and make it independent of wall time | files: crates/hst-play/src/play/netplay.rs | test: play::netplay::tests::matches::four_peers_on_a_bad_network
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
