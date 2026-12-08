# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1017** (follow-up, high) Online lobby: cancel mod downloads no seat still picks. With Online Mod Downloads on Always, every pick the host locks in starts a download (settle_to adds to net.wanted), and repicking leaves the old one in wanted, so fetching() averages stale downloads (Discord: stuck at 9%, looked like it pulled all the host's mods, ping 80000 ms over a VPN). Fix: each frame drop from wanted/progress any hash no current seat pick or court mod uses (and stop its fetch if possible); setting Online Mod Downloads to Never drops all wanted ones to stand-ins. Check: a test where the host repicks a mod and the old hash leaves wanted and the progress bar; a test where switching to Never clears wanted. | files: crates/hst/src/play/main_menu/online/mod_fetch.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/tests.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B1015** (follow-up, normal) Instant replay close-ups 0x37, 0x3d, 0x41 (and 0x3e/0x43/0x45/0x47/0x4d less) sit 0.3-1.3 m off the original's eye on its own recorded frames (median, every_replay_shot_on_the_games_frames); find which channel or frame differs and match by eye. | files: crates/hst-sim/src/cutaway.rs, crates/hst-sim/tests/replay_camera.rs | after: B1014
- [ ] **B1016** (follow-up, normal) Instant replay still shot (0x52): draw the original's radial speed lines over the picture while it holds (B1014 saw them on every still shot; ours has none). Presentation: match by eye beside a PCSX2 screenshot. | files: crates/hst-play/src/play/replay_camera.rs, crates/hst-base/** | after: B1014
- [ ] **B1020** (follow-up, normal) Online lobby: actually stop a mod download nobody needs any more. B1017 drops a repicked or Never'd mod from the wait, but the mod store fetch or the peer transfer keeps running to its end (no cancel command in the network thread), using bandwidth (Discord: ping 80000 ms over a VPN while downloads ran). Add a cancel for a wanted pack (store fetch and peer/host relay), sent when the menu drops it. Check: a test that a dropped hash sends the cancel and the network thread stops forwarding it. | files: crates/hst-base/src/net.rs, crates/hst-base/src/net/thread.rs, crates/hst-base/src/modstore.rs, crates/hst/src/play/main_menu/online/mod_fetch.rs | after: B1017
- [ ] **B1021** (follow-up, normal) Main menu: the arrows still can't reach Set your name / Settings / Donate / Quit on some homes after B1018's fix: wide windows (21:9, 19.5:9) at Menu Size 1.25, and 16:9 at 1.25 with a Continue tile. There → from the Online toggle goes to a tile instead of along to the pills, and no move leads to them. Fix: ←→ from the toggle or a pill keep to their line, and the pills are a stop between the toggle and the top tiles; widen B1018's test to Menu Size 1.25/1.75 and 19.5:9. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/reach.rs, crates/hst/src/play/main_menu/clubhouse/tests_reach.rs | test: arrows_reach_every_row_on_home — A finished fix is parked on branch wip/B1021 (one commit on top of main 448374a9: new clubhouse/reach.rs called from club_step, test widened). It failed on main (16:9 at Menu Size 1.25 with a Continue tile: Set your name never reached) and passes with the fix; all 57 Clubhouse tests pass. Cherry-pick it, run tools/check.sh -p hst clubhouse, write the journal, done.
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
