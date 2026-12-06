# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **T52** (follow-up, critical) make the test `play::fifty_hz::tests::the_european_first_point_ends_as_recorded` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::fifty_hz::tests::the_european_first_point_ends_as_recorded
- [ ] **T53** (follow-up, critical) make the test `play::fifty_hz::tests::the_european_first_serve_set_up_plays_as_recorded` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::fifty_hz::tests::the_european_first_serve_set_up_plays_as_recorded
- [ ] **T54** (follow-up, critical) make the test `play::fifty_hz::tests::the_european_generators_play_as_recorded` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::fifty_hz::tests::the_european_generators_play_as_recorded
- [ ] **T55** (follow-up, critical) make the test `play::fifty_hz::tests::the_us_bot_match_plays_as_recorded` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::fifty_hz::tests::the_us_bot_match_plays_as_recorded
- [ ] **T56** (follow-up, critical) make the test `play::fifty_hz::tests::the_us_first_serve_set_up_plays_as_recorded` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::fifty_hz::tests::the_us_first_serve_set_up_plays_as_recorded
- [ ] **T57** (follow-up, critical) make the test `play::first_server::tests::offbeat_first_server_comes_from_the_hosts_room` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::first_server::tests::offbeat_first_server_comes_from_the_hosts_room
- [ ] **T58** (follow-up, critical) make the test `play::first_server::tests::offbeat_first_server_flag_round_trips` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::first_server::tests::offbeat_first_server_flag_round_trips
- [ ] **T59** (follow-up, critical) make the test `play::first_server::tests::offbeat_first_server_reaches_the_match` stop growing: it held 3 GB in merge until the run's memory watch ended it. Find what it allocates without bound (a walk that loops, a list grown per case) and bound it (filed 2026-12-06) | test: play::first_server::tests::offbeat_first_server_reaches_the_match
- [ ] **T60** (follow-up, critical) make the test `net::thread::warm::tests::a_warmed_host_is_joinable_at_once` robust: it failed under load in F95's merge gate and passed alone. Find what it races (wall-clock time, shared ports or files, other processes) and remove that, rather than widening a timeout (filed 2026-12-06) | test: net::thread::warm::tests::a_warmed_host_is_joinable_at_once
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

### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
