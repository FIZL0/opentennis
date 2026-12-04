# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B900** Online lobby Square mode menu (Team up popup): while it is open, the header button that shows/changes the mode (top right, e.g. 'Tournament') must not change, and the cursor must open on the current mode instead of jumping to the top entry (Gauntlet). The header updates only when a mode is confirmed; Cancel leaves it as it was. Check: in the lobby on Tournament, press Square: header still says Tournament, cursor on the current mode; Cancel: unchanged. | files: crates/hst/src/play/main_menu/online/popup_focus.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online.rs
- [ ] **F74** Online match code made once per game session: the code (and the party, when the player brings people) is created the first time the player opens any option in the Online menu and is kept until they quit the game; leaving the lobby, switching mode with Square (Team up menu: Gauntlet/Challenge/Daily challenge/Singles) or going back to the Online menu never makes a new code, so we don't spam the server with codes. Check: open the lobby, note the code, change mode with Square, back out and re-enter another Online option: same code; restart the game: new code. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**, crates/hst-base/src/net.rs
- [ ] **F73** Online lobby: the Tournament mode button opens a second menu to choose Singles or Doubles before starting a tournament (today it has no such choice). Check: in the online lobby pick Tournament, a Singles/Doubles popup appears, Back returns to the mode menu, and the chosen format is what the tournament plays. | files: crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/**
- [ ] **B850a** (follow-up, high) New 3D menu hand, built cleanly from scratch to end the pink/mis-posed hand after quitting a match (4th report: B714, B830, B830a; latest after quitting a Challenge match, screenshot context/notes/uploads/20261203-221316-image.png). Keep it 3D (user: not a 2D image). Own mesh, material and textures shared with nothing, built fresh for the menu and on each return from a match, so match teardown can't reach it; simplest robust posing (fixed baked pose if the animation allows, not live skinning). One player in the menu: untinted, no player colour; colours only with several players. Check: --shot of the menu after quitting a Challenge match shows the clean hand; test that the hand image is unchanged after a match. | files: crates/hst/src/play/main_menu/cursor.rs
- [ ] **B899** Challenge match: the pause menu's controller cards show the computer opponent's seat as open ('to join'), so a second pad can take over the opponent. Cause: challenge_launch sets bots = [false; 4], so assign_kind/can_join treat the CPU seats as free. Fix: mark the Challenge's computer seats (opponents, and the doubles partner) as computer players so their cards show COM and no pad can join them; check the match args/pads don't change. Test: a Challenge singles launch leaves seat 1 not joinable (assign_kind == Com, no 'to join'), doubles likewise for seats 1-3. | files: crates/hst/src/play/main_menu/challenge_match.rs, crates/hst/src/play/main_menu/assign.rs | test: challenge
- [ ] **B898** (follow-up, high) Alt camera fade: the human's eyes still show through their see-through head (user 2026-12-03, screenshot context/notes/uploads/20261203-220901-image.png; B860 did not fix it, it guessed a late-material cause and never reproduced the bug). Real cause: at full fade the body is at 0.5 alpha with no depth write, so the eye draws on the far side of the head show through the head from behind. The user wants no eyes visible at all while faded. Fix: while faded, draw nothing of the eyes/face-inside that sits behind the head from the camera, e.g. hide the eye draws (Visibility::Hidden) for the fade and restore after, or a depth-only prepass for the faded figure so only its nearest surface blends. Must keep left-handed mirror (B693) and split view. Check: reproduce first with a --shot from behind the faded human showing the eyes on main (before), then after showing none; a test in alt_camera.rs that asserts the eye draws are not drawn while faded and come back after. | files: crates/hst-play/src/play/alt_camera.rs | test: alt_camera
- [ ] **F71f** Human-like CPU part 6, skill dials and the choice at character select (concept K15 option A): a few dials (read delay, read noise, timing jitter, tactics depth, memory on/off) grouped into a couple of named levels, the sharpest able to beat the stock CPU without cheating; a Human-like CPU option at character select seats the new bot for a computer player (stock CPU stays the default and is untouched). Laid out for any aspect ratio. Screenshots at 4:3 and wide. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; this is the first playable round, so end it --blocked waiting on the user to try it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-play/src/play/ai_setup.rs, crates/hst/src/play/main_menu.rs | after: F71e — you said, on stuck (concept round 1 on concept/human-bot: waiting on the user): go ahead: round 1 approved; carry on (menu tap, reverse cycle, Ace-wins test left from review) — you said, on stuck (Try round 2 of the human-like CPU (tap or Shift+B its level, play Ace): concept round 2 on concept/human-bot): user: keep continuing - don't stop for a play-test after each round; finish the remaining F71 work and only block when there is something done to try — user hasn't play-tested yet: polish it until it's genuinely good (levels feel distinct, Ace beats stock CPU, menu choice works at 4:3 and wide), then block with the exact one-line command to build and launch the game from concept/human-bot so the user can try it
- [ ] **F71g** Human-like CPU part 7, balance pass (concept K15 option A): run many headless matches of each skill level against the stock CPU (and against itself), record win rates, rally lengths, unforced errors and how often its memory wrong-foots or gets wrong-footed; tune the dials so the levels are spaced sensibly and the sharpest wins more often than not. Write the numbers in the journal. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end it --blocked waiting on the user to play it. — Stock CPU and replay tests stay exact: the bot is only seated when chosen; run the replay tests on concept/human-bot before ending. | files: crates/hst-sim/src/bot/dials.rs, crates/hst-sim/src/bin/bot_balance.rs | after: F71f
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
