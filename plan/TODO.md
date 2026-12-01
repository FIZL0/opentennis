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
- [ ] **F56** (follow-up, normal) Clubhouse home follow-ups from F53 review: clear Club::came when an online page is left other than by Back (match launch, pause quit) so F27 open-to-online returns stay right; the who chip on deeper mode pages (select, confirm), not only the first; header at the foot pinned to the view's foot on tall/short views; check the chip never pushes top-bar pills off narrow views | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/bar.rs, crates/hst/src/play/main_menu/title_bar.rs, crates/hst/src/play/main_menu/render.rs, crates/hst/src/play/main_menu/online.rs | after: F53
- [ ] **F57** (follow-up, normal) List-style main menu (HST_MAIN_STYLE=list): its Online row only opens Find a lobby since F55 dropped the Online list; give it a way to Quick play, host Singles/Doubles/Tournament and Team up (e.g. a small host list or the Clubhouse's online tiles as rows); check: tools/check.sh -p hst main_menu with a list-style test | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/online.rs | after: F55
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
