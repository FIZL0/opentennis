# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B813** (follow-up, high) Tile zoom into a mode page (F47/B810): make it one smooth continuous morph. Today the title tab pops in badly and jumps once it reaches its place, and things fade in/out abruptly. Wanted: the pressed tile itself becomes the inset slanted title tab, its position, size and shape eased continuously all the way to the exact resting place (no snap or jump on the last frame, no pop-in, no hard fades or cross-swaps of the tab). The text stays the same the whole way: the tile's own label, same words, it just moves and scales, and the page's tab keeps that same text and the tile's colour and look once landed (title tab matches the tile it came from). Back plays the same in reverse. Check: HST_SLIDE_SLOW=10 frame sequence through the zoom, no frame-to-frame jump in tab rect/text/colour, especially on the last frame; any aspect ratio. | files: crates/hst/src/play/main_menu/slide/zoom.rs, crates/hst/src/play/main_menu/slide.rs, crates/hst/src/play/main_menu/look.rs, crates/hst/src/play/main_menu/clubhouse/bar.rs, crates/hst/src/play/main_menu.rs | test: slide — Also (person's shot context/notes/uploads/20261201-153142-image.png, Settings tab): the bends of the inset slanted tab's white rim and dark outline are stepped/jaggy where the slant meets the flat parts; make them smooth, anti-aliased, slightly rounded joins at every window size. Check with a zoomed crop of the tab corners.
- [ ] **F50** Build the option a person approves on concept K11's page: Free human-made art: trophy and other menu art | files: crates/hst/src/play/main_menu/arena.rs, crates/hst/src/play/main_menu/tour_screen.rs — approved (https://claude.ai/artifact/B2jaMrpy4MRfqKZwMVsJ9k): Approved as shown on the round 2 page: the blurred, tinted NASA photos behind Challenge, Gauntlet and the tournament bracket, at the strengths the page shows, except the tournament bracket, which uses the medium blur. — Exact picks (top 'Your picks' section of the page): Challenge = Cloudscape Over the Philippine Sea at Soft; Gauntlet = Sunset from the ISS at Soft; Tournament bracket = ISS044-E-45215 Milky Way over Earth (the former Challenge night alternative, not ISS-41) at Mid strength (40% plum, 30% darker, clearly out of focus). Credit NASA in CREDITS.md, no NASA logo.
- [ ] **F53** Build the option a person approves on concept K10's page: Rework offline and online play menus into one, co-op vs computer offline too | files: crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/clubhouse/tiles.rs, crates/hst/src/play/main_menu/clubhouse/layout.rs, crates/hst/src/play/main_menu/clubhouse/player_card.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/team.rs — approved (https://claude.ai/artifact/3LLqwNKAysU24Cg5RV86jQ): Option 1: today's two columns, centred. Keep our current menu background as it is (make sure it still looks good); the concept page's background is too blurred, don't copy that. — Keep the F47 zoom transition from home tiles exactly as it is (person likes it). Each mode page's title tab keeps the tile colour and band, plus the who's-playing chip (Just me / Friends here / Online) as on the concept page. — Mode page title bars use B810's original-style shape (thick striped band, inset tab with slanted sides, white rim), not the flush-left tab drawn on the concept page; the zoom morphs into that inset tab as B810 made it.
- [ ] **F33** Local: 1P removes a player with □, like the online host (user 2026-12-01). On the local character select / Ready to play?, 1P hovering another player's card (human or computer) presses □ (keyboard/mouse/touch: the same ✕ button the online host's cards show) to remove that player: the slot goes back to open (a removed human's controller is freed and can press Start/✕ to join again; a removed computer leaves the slot free). Same rules, look and code as the online host's remove, shared not copied; 1P can't remove itself; legend shows □ Remove on a hovered card. □ is free locally since Singles/Doubles moved to Play's list. Check: main_menu test that 1P □ on 3P's card in doubles empties the slot and frees its device, and that a COM can be removed; --shot of the hover with the remove hint. Release note line. | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/card.rs, crates/hst/src/play/main_menu/menu_impl.rs, crates/hst/src/play/main_menu/assign.rs, crates/hst/src/play/main_menu/legend.rs, crates/hst/src/play/main_menu/pointer/point.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/tests.rs | after: F31 | test: main_menu
- [ ] **F31a** Local Ready to play? screen: the mouse and touch move players between slots like the controller screen's drag (assign_drag.rs, shared, not copied): press a player card and drag past a few px to lift it (its slot a dashed outline, the slot under the pointer it can swap with ringed gold), let go there to swap the two players (humans and COMs, either team, a human's controller follows its player; 1P's slot never left without a controller), let go elsewhere to put it back; a press that never moves is the plain click. Builds on F31's pad/keyboard carry (card_carry.rs: its swap rule and held-card look). Check: pointer test that a drag of 3P's card onto 2P's slot in doubles swaps them with their devices; any aspect ratio. | files: crates/hst/src/play/main_menu/pointer/point.rs, crates/hst/src/play/main_menu/pointer/system.rs, crates/hst/src/play/main_menu/pointer/tests.rs, crates/hst/src/play/main_menu/assign_drag.rs
- [ ] **F29** Gauntlet: mod characters as opponents (user 2026-12-01). Mixed into the rank ladder by their AI skill so the run still gets harder each win; an option on the Gauntlet start screen turns it on. Check: a run with the option on meets at least one mod character at a rung that fits its skill. | files: crates/hst/src/play/main_menu/gauntlet/step.rs | after: F28
- [ ] **F28** Gauntlet: Offbeat Rules, Handicap and mod characters (user 2026-12-01). Before a run, Gauntlet offers the same Offbeat Rules box and Handicap pills as Play's confirm screen (offbeat.rs, handicap.rs), kept for the whole run and saved with it; your pick can be any mod character, as in Play's character select. Opponents stay the disc's rank ladder. Check: start a run with an Offbeat rule, a handicap and a mod character; each rung's match gets them, and a resumed run keeps them. — User 2026-12-01: Gauntlet's pre-match screen gets the same bottom strip as Play's confirm screen, minus Court and Umpire (those stay random each rung): Sets and Games (Gauntlet today has only Games, one set), Handicap and Offbeat Rules, laid out the same way. Mod characters also come as opponents: see the follow-up task. | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet/draw.rs, crates/hst/src/play/main_menu/offbeat.rs, crates/hst/src/play/main_menu/handicap.rs | after: F26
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
