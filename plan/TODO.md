# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F33** Local: 1P removes a player with □, like the online host (user 2026-12-01). On the local character select / Ready to play?, 1P hovering another player's card (human or computer) presses □ (keyboard/mouse/touch: the same ✕ button the online host's cards show) to remove that player: the slot goes back to open (a removed human's controller is freed and can press Start/✕ to join again; a removed computer leaves the slot free). Same rules, look and code as the online host's remove, shared not copied; 1P can't remove itself; legend shows □ Remove on a hovered card. □ is free locally since Singles/Doubles moved to Play's list. Check: main_menu test that 1P □ on 3P's card in doubles empties the slot and frees its device, and that a COM can be removed; --shot of the hover with the remove hint. Release note line. | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/card.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst/src/play/main_menu/pointer/point.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/tests.rs | after: F31 | test: main_menu
- [ ] **F29** Gauntlet: mod characters as opponents (user 2026-12-01). Mixed into the rank ladder by their AI skill so the run still gets harder each win; an option on the Gauntlet start screen turns it on. Check: a run with the option on meets at least one mod character at a rung that fits its skill. | files: crates/hst/src/play/main_menu/gauntlet/step.rs | after: F28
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
- [ ] **B813a** (follow-up, normal) Follow-up checks from B813's spec review. (1) Wide windows: the morph's layers are Centre-anchored, but the landed tab's corner strips are Span. Check that the tab's band and strips don't jump at the edge on the last frame with HST_SIZE '2560 800' and HST_SLIDE_SLOW=10, and bring back bleed strips in the morph if they do. (2) Slide::label's fallback (on home → tile label) may label pages left from home without a zoom (Continue's saved page). Check that Continue's page title reads its own name. (3) A test where the page's tab hue differs from the tile's, to prove there is no colour jump on landing. | files: crates/hst/src/play/main_menu/slide/zoom.rs, crates/hst/src/play/main_menu/slide.rs | test: slide
- [ ] **F54** (follow-up, normal) Friends here co-op on Challenge, Gauntlet and Daily (concept K10 option 1): with Friends here on the Clubhouse's who's-playing switch, player 2 takes the partner's seat against the computer (doubles), as the online team-up does; the tiles' taglines say so (today they open the solo pages) | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/gauntlet/**, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs | after: F53
- [ ] **F55** (follow-up, normal) Name and Relay move to Settings › Online & Mods (concept K10 option 1); then drop the old Online list, the Team up pop-up, the Mode screen's Tournament row and the Clubhouse's Name & Relay pill (F53 kept them reachable as a bridge) | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/tour.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/layout.rs, crates/hst/src/play/main_menu/home.rs | after: F53
- [ ] **F56** (follow-up, normal) Clubhouse home follow-ups from F53 review: clear Club::came when an online page is left other than by Back (match launch, pause quit) so F27 open-to-online returns stay right; the who chip on deeper mode pages (select, confirm), not only the first; header at the foot pinned to the view's foot on tall/short views; check the chip never pushes top-bar pills off narrow views | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/bar.rs, crates/hst/src/play/main_menu/title_bar.rs, crates/hst/src/play/main_menu/render.rs, crates/hst/src/play/main_menu/online.rs | after: F53
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
