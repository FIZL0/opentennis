# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F24** (follow-up, normal) Challenge Special Class cards: group the 28 Special matches into 14 opponent cards, each with a Singles and a Doubles button and a match rating per format, as in research/journal/2026-11-30-r19-challenge-format-choice/SPEC.md | files: crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_cards.rs | test: challenge_cards
- [ ] **F54** (follow-up, normal) Friends here co-op on Challenge, Gauntlet and Daily (concept K10 option 1): with Friends here on the Clubhouse's who's-playing switch, player 2 takes the partner's seat against the computer (doubles), as the online team-up does; the tiles' taglines say so (today they open the solo pages) | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/gauntlet/**, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs | after: F53
- [ ] **F55** (follow-up, normal) Name and Relay move to Settings › Online & Mods (concept K10 option 1); then drop the old Online list, the Team up pop-up, the Mode screen's Tournament row and the Clubhouse's Name & Relay pill (F53 kept them reachable as a bridge) | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/layout.rs, crates/hst/src/play/main_menu/home.rs | after: F53
- [ ] **F56** (follow-up, normal) Clubhouse home follow-ups from F53 review: clear Club::came when an online page is left other than by Back (match launch, pause quit) so F27 open-to-online returns stay right; the who chip on deeper mode pages (select, confirm), not only the first; header at the foot pinned to the view's foot on tall/short views; check the chip never pushes top-bar pills off narrow views | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/bar.rs, crates/hst/src/play/main_menu/title_bar.rs, crates/hst/src/play/main_menu/render.rs, crates/hst/src/play/main_menu/online.rs | after: F53
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
