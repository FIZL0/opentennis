# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F23** Career stats on the Clubhouse player card from the end-of-match stats: when a match ends, add each human player's numbers from the match stats screen (hst_sim::stats: fastest serve, points won, missed shots, double faults, aces, sweet-spot hits, net play, forehand shots, plus matches played/won) to a saved total per player name, kept as counts so the rates stay right; the main menu player card shows them (matches played, service game wins or points won, sweet spot hits %, net play rate %, forehand shots %, missed shots, double faults, fastest serve with who hit it) in place of the 'not tracked yet' rows. Off the sim path: replay tests stay exact. Check: a test adds two matches' stats and gets the summed rates; --shot of the main menu shows the numbers. | files: crates/hst-play/src/play/player_stats.rs, crates/hst-play/src/play/match_stats.rs, crates/hst/src/play/main_menu/home.rs | after: F22
- [ ] **D3** Beta release for issue 4: once B793 (Android reads debug.txt) is on main, publish a beta with tools/release.sh, then reply on GitHub issue 4 asking the Adreno 740 player to retry uniform_skins = on, then uniform_skins = on plus gpu_preprocess = off, on the new version and attach hst-log.txt from each (its first lines now show a debug.txt line). | files: RELEASE_NOTES.md | after: B793
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **F20** (follow-up, normal) Control session 2 asked the person: "In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there]" Carry on from their answer (the session, closed while it waited: resume it with `claude --resume 7fc612fc-4136-4099-b8e4-d661ac189be0`). When the answer is to queue work in another project the question names, run `plan add` in that project's own checkout: the answer allows that one command there BLOCKED: DECIDE: In opentennis local play, Player 1 can already swap players' seats on the Controllers screen (✕ picks up, left/right moves). What's missing? [It doesn't work when I try it: queue a bug fix / Computer players should move during a match too: queue that change / I meant the character select screen: queue moving players there] (asked 2026-11-30 00:47)
- [ ] **F24** (follow-up, normal) (follow-up, normal) Challenge Special Class cards, groundwork: the Special Class's 14 Singles/Doubles cards grouped from the match table, and each match's best Match Rating carried back from the match and kept in the Challenge progress (R19 SPEC, research/journal/2026-11-30-r19-challenge-format-choice/SPEC.md); the cards list and choice page are F24a | files: crates/hst/src/play/main_menu/challenge_cards.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/challenge.rs, crates/hst-play/src/play/save_game.rs, crates/hst/src/play/main_menu.rs | test: challenge_cards
- [ ] **F24a** (follow-up, normal) Challenge Special Class cards UI (rest of F24, R19 SPEC research/journal/2026-11-30-r19-challenge-format-choice/SPEC.md): in the Special Class the match list shows the 14 cards from challenge_cards::cards (card number, opponent, each format's best rating from Progress::best_rating as 'NN pts' or a no-rating mark, cleared/locked/new tags) instead of 28 rows; ✕ on a card opens a choice page with 'Challenge at Singles' and 'Challenge at Doubles' buttons, each with its rating, the conditions panel showing the highlighted button's match; a locked Doubles button is dim and refuses ✕; a button goes to the roster pick (contest_challenge) for its match, and ○ from the roster comes back to the card's page. Layout at every aspect (narrow/tall/short as F21's panel test), legend for the new page, HST_MENU sample shots. Check: challenge_cards tests step the list to a card, choose each button and find the right match id launched; locked Doubles refused; legend test covers the page; panel-on-every-shape test includes the page. | files: crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_cards.rs, crates/hst/src/play/main_menu.rs | test: challenge_cards
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
