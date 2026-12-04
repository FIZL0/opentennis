# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **F75** Drop-in players in local matches: from the pause menu (and the match-end Rematch/Next screen), a free controller can take over a computer player's seat, and a human can hand theirs back to a computer player. Takes effect at the next point start so the point in play is untouched; with nobody joining, a match plays exactly as before (replay tests stay bit-exact). Gauntlet doubles included (partner seat). Check: a hst-play test: CPU seat 1 -> human at point start, bots[1] false, inputs read from the joined device; and back. | files: crates/hst/src/play/menu.rs, crates/hst-play/src/play.rs, crates/hst-play/src/play/match_stats/next.rs, crates/hst/src/play/main_menu/gauntlet/step.rs | after: B904
- [ ] **B904** (follow-up, high) Gauntlet doubles with a second human: Play again / Next Match after a match launched the next match straight away with a computer player as my partner, instead of keeping 2P (or offering 2P to join again). Fix: the next rung keeps the human partner on its device (gauntlet.team / seats), and if 2P's device is gone, fall back to the partner join screen, not a silent CPU. Check: a test in gauntlet/tests_doubles.rs: a two-human doubles run, win, Next Match -> seats 0 and 1 still human, bots all false. | files: crates/hst/src/play/main_menu/gauntlet/step.rs, crates/hst/src/play/main_menu/gauntlet/partner.rs, crates/hst/src/play/main_menu/gauntlet/tests_doubles.rs, crates/hst-play/src/play/match_stats/next.rs
- [ ] **B903** Game set match screen: the ceremony camera (the clip, then the orbit behind the result page) moves in 60 Hz steps, so it judders on a 120/144 Hz display. ceremony::show sets the camera from Ceremony::view() at whole ticks (self.t) with no in-between frames. Blend between tick t and t+1 by the fixed-step overstep fraction (Time<Fixed>::overstep_fraction, or the same interpolation the match camera uses) for eye, rotation (slerp) and FOV; for the orbit, evaluate at a fractional k. Cosmetic only: no sim or RNG change, ceremony length and timing unchanged. Check: run at 144 Hz (or a --shot sequence at uncapped fps) and see the clip and orbit glide; tools/check.sh -p hst-play ceremony passes. | files: crates/hst-play/src/play/match_stats/ceremony.rs | test: ceremony — Careful: ceremony::tail stops the match clock by setting Time<Fixed> timestep to 2^20 s, so Time<Fixed>::overstep_fraction is useless once the ceremony runs; find what clock advances Ceremony.t and take the fraction from that (or keep its own accumulator).
- [ ] **B902** Character select: after moving P2's card, the cursor lands back on P2's card; it should go on to P3's empty slot so the player can add a computer player there (user play-test 2026-12-03). Reproduce on main with the keyboard, fix it, and add a test that the cursor moves to the next open slot after a card move. | files: crates/hst/src/play/main_menu/card_carry.rs, crates/hst/src/play/main_menu/menu_chars_step.rs
- [ ] **B901** Character select: after moving a player's card, every card shows Wendy (user play-test 2026-12-03 on a concept build: the 3P computer card with the ? Random tile picked said Wendy, and so did the others; shot context/notes/uploads/20261203-223647-image.png). Reproduce on main with the keyboard: add players and a CPU, move P2's card, see whether each card keeps its own character; fix it and add a test that each card shows its own pick after a move. | files: crates/hst/src/play/main_menu/card_carry.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/card.rs
- [ ] **B900** Online lobby Square mode menu (Team up popup): while it is open, the header button that shows/changes the mode (top right, e.g. 'Tournament') must not change, and the cursor must open on the current mode instead of jumping to the top entry (Gauntlet). The header updates only when a mode is confirmed; Cancel leaves it as it was. Check: in the lobby on Tournament, press Square: header still says Tournament, cursor on the current mode; Cancel: unchanged. | files: crates/hst/src/play/main_menu/online/popup_focus.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online.rs
- [ ] **F74** Online match code made once per game session: the code (and the party, when the player brings people) is created the first time the player opens any option in the Online menu and is kept until they quit the game; leaving the lobby, switching mode with Square (Team up menu: Gauntlet/Challenge/Daily challenge/Singles) or going back to the Online menu never makes a new code, so we don't spam the server with codes. Check: open the lobby, note the code, change mode with Square, back out and re-enter another Online option: same code; restart the game: new code. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst-base/src/net.rs
- [ ] **F73** Online lobby: the Tournament mode button opens a second menu to choose Singles or Doubles before starting a tournament (today it has no such choice). Check: in the online lobby pick Tournament, a Singles/Doubles popup appears, Back returns to the mode menu, and the chosen format is what the tournament plays. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**
- [ ] **B850a** (follow-up, high) New 3D menu hand, built cleanly from scratch to end the pink/mis-posed hand after quitting a match (4th report: B714, B830, B830a; latest after quitting a Challenge match, screenshot context/notes/uploads/20261203-221316-image.png). Keep it 3D (user: not a 2D image). Own mesh, material and textures shared with nothing, built fresh for the menu and on each return from a match, so match teardown can't reach it; simplest robust posing (fixed baked pose if the animation allows, not live skinning). One player in the menu: untinted, no player colour; colours only with several players. Check: --shot of the menu after quitting a Challenge match shows the clean hand; test that the hand image is unchanged after a match. | files: crates/hst/src/play/main_menu/cursor.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B850b** (follow-up, normal) Per-match debug report: the game writes one file per match and keeps it (not overwritten by --shot runs or relaunches), e.g. ~/.local/share/hst/match-debug/<time>.txt: mode, characters, court, how it ended (finished/quit, when), graphics settings, GPU/driver, mods, and on returning to the menu the menu hand's state (assets loaded, pose). Also keep a per-launch game log so shot runs can't overwrite a player's hst-log.txt. Check: play and quit a match, the report is there and readable. | files: crates/hst-play/src/mode.rs, crates/hst-play/src/debug_report.rs
- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 BLOCKED: Waits for the next release with the Adreno fix, then reply on issue 4 (asked 2026-12-03 17:58) BLOCKED: (until version:1.11.0) Reply on issue 4 once a release with the Adreno fix is out
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
