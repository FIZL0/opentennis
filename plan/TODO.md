# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F31** Local: 1P moves players between slots like the controller screen (user 2026-12-01). On the local character select / Ready to play? screen, 1P (and the keyboard/mouse/touch) can hover any player card, press A (✕) to pick it up, move to another slot and press A again to drop it there, swapping with whoever was in it (humans and COMs, either team); B (○) cancels. Same pick-up/drop feel, look and code as the controller assignment screen (assign.rs), shared, not copied. A human's controller follows its player to the new slot. Any aspect ratio; legend shows the controls. Check: main_menu test that 1P picks up 3P's card in doubles and drops it on 2P's slot, the two swap and their devices follow; --shot of a card held. Release note line. | files: crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/confirm.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst/src/play/main_menu/pointer.rs, RELEASE_NOTES.md | test: main_menu
- [ ] **C40** (follow-up, critical) (alone) Split `crates/hst/src/play/main_menu/gauntlet.rs` by area: 3 ready tasks waited for it (F30, F28, F27) while slots were free. Move its areas and its test, if it has one, into files of their own, by what the open tasks change, with no behaviour change. Then narrow the open tasks' files: `plan edit <ID> --files …` on each that names it, to the new files it needs. Check: the gate passes. (filed 2026-12-01) | files: crates/hst/src/play/main_menu/gauntlet.rs
- [ ] **K5** Online Gauntlet and online Challenge (user 2026-12-01: 'we should be able to play gauntlet online' and 'challenge online too'). Concept: 2-3 options for how each plays online, e.g. (A) co-op: lobby players team up in doubles against the ladder's / challenge match's computer opponents, shared run progress; (B) versus race: each player runs their own ladder/class on their machine with a shared leaderboard; (C) host's run, guests join as partner or spectators. Cover: lobby entry (Online menu tile / lobby mode pill alongside Singles, Doubles, Tournament), whose save progress advances and unlocks, what happens when someone leaves mid-run, singles-only challenge matches, and reuse of the online tournament's bracket/spectate plumbing. Recommend one. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_match.rs, crates/hst/src/play/main_menu/online.rs, crates/hst-base/src/net.rs
- [ ] **F30** Gauntlet allows mod characters (user 2026-12-01): today the ladder (gauntlet.rs ladder()) is built only from the disc characters (0..CHARS x COSTUMES). Let the player pick any installed mod character on the Gauntlet character select, and put mod characters into the ladder as opponents at the rank their costume's AI data gives (com_rank, same as stock), so a mod character plays on the same code paths fed its own data. A run saved with a mod character that is later removed must still load (fall back or end the run cleanly, no crash). Check: main_menu test that with a mod installed the ladder contains it at its rank and the select doesn't grey it out; --shot gauntlet-roster with mods. Release note line. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu.rs, crates/hst-play/src/play/save_game.rs, RELEASE_NOTES.md | test: gauntlet
- [ ] **B798** (follow-up, high) Menu pills split by a thin vertical seam line (user 2026-12-01, photo context/notes/uploads/20261201-084354-image.jpg: Gauntlet 'Run over' page, the 'Try again' pill has a hairline through its right end where the middle meets the cap). Fixed per screen several times (8f05478f whole-pixel menu quads, B765 pixel-snapped end-screen pills) and it keeps coming back on new screens, so fix it forever: find every place a pill/rounded plate is drawn from more than one piece (caps + middle, 9-slice) across crates/hst/src/play/** and crates/hst-play/src/play/**, route them all through ONE shared pill draw that cannot seam at any size/scale (one piece, e.g. a single quad/SDF or the pieces computed from one snapped outer rect so edges share exact pixel coordinates and overlap by a pixel), delete the per-screen copies, and add a guard: a test that renders the pill at many fractional widths, positions and scale factors (incl. Menu Size and odd window sizes like the iPhone's) and fails on any column inside the pill lighter/darker than its neighbours; plus a check (test or tools/audit) that fails if new code draws pill pieces outside the shared helper. Check --shots of the Gauntlet run-over page, main menu, confirm, lobby, end screen at 16:9, 4:3, 21:9 and a phone size, in context/. Release note line. | files: crates/hst/src/play/**, crates/hst-play/src/play/**, RELEASE_NOTES.md
- [ ] **F29** Gauntlet: mod characters as opponents (user 2026-12-01). Mixed into the rank ladder by their AI skill so the run still gets harder each win; an option on the Gauntlet start screen turns it on. Check: a run with the option on meets at least one mod character at a rung that fits its skill. | files: crates/hst/src/play/main_menu/gauntlet.rs, RELEASE_NOTES.md | after: F28
- [ ] **F28** Gauntlet: Offbeat Rules, Handicap and mod characters (user 2026-12-01). Before a run, Gauntlet offers the same Offbeat Rules box and Handicap pills as Play's confirm screen (offbeat.rs, handicap.rs), kept for the whole run and saved with it; your pick can be any mod character, as in Play's character select. Opponents stay the disc's rank ladder. Check: start a run with an Offbeat rule, a handicap and a mod character; each rung's match gets them, and a resumed run keeps them. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/offbeat.rs, crates/hst/src/play/main_menu/handicap.rs, RELEASE_NOTES.md | after: F26 — User 2026-12-01: Gauntlet's pre-match screen gets the same bottom strip as Play's confirm screen, minus Court and Umpire (those stay random each rung): Sets and Games (Gauntlet today has only Games, one set), Handicap and Offbeat Rules, laid out the same way. Mod characters also come as opponents: see the follow-up task.
- [ ] **F27** Gauntlet and Challenge: Open to online, so a buddy joins you against the bots (user 2026-12-01). Both modes get an 'Open to online' option before a match: it opens a room (the same room code / invite as Online) and a friend who joins plays on your side as a doubles team against the CPUs; the run/progress stays the host's. Challenge doubles matches use the buddy as your partner; Gauntlet rungs (and Challenge singles matches) are played as doubles when a buddy is in. No buddy joins: play goes on as now. Check: two 'hst' instances on one machine, host opens Gauntlet to online, guest joins by code, both are on the same team vs two CPUs and the match stays in sync to the end; same for a Challenge match. | files: crates/hst/src/play/main_menu/gauntlet.rs, crates/hst/src/play/main_menu/challenge_screen.rs, crates/hst/src/play/main_menu/challenge_match.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst-play/src/play/netplay.rs, RELEASE_NOTES.md | after: F25, F26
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
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
