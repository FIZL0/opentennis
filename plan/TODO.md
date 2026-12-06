# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B953** (follow-up, critical) CI: `pages.yml` on main is red (failure, run 47597037847 on 82029b90, 2026-12-06 02:12 UTC): failed ci / test. Make it green; the log's FAIL lines and last lines are in this task's long form, the rest is `gh run view 47597037847 --log-failed`. While this is open no other CI task is filed for `pages.yml`; other failing tests are named here. (filed 2026-12-05) https://github.com/FIZL0/opentennis/actions/runs/47597037847
- [ ] **B952** (follow-up, high) Touch buttons sit badly on the online lobby/roster page on iPhone landscape (screenshot context/notes/uploads/20261205-211110-IMG_6987.PNG): the shoulder row (Costume, Hand, a blank button, Swap team) covers the 'Find a lobby' header, the Copy link/lobby pills and the cards' tops; the right-hand button shows two labels on top of each other ('Swap team' + 'Costume'); the face buttons and stick cover player cards 1 and 4, their Ready badges and the Downloading/Start bar; 'Back' is clipped. Lay the roster/lobby page out around the pad like the Clubhouse does (B924: touch_pad::row_box / face_left / pad_edges), one label per button, no blank buttons, every button fully on screen; any aspect ratio (PLAN.md). Check: a main_menu layout test on a phone size with safe insets asserting no card/pill/bar meets a pad button, and --shot of lobby-hosting with the pad on. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/**, crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/frame.rs, crates/hst/src/play/main_menu/legend.rs | after: C52a
- [ ] **C52** Remove chat entirely (split into C52a, C52b) | files: crates/hst-base/src/chat.rs, crates/hst-base/src/lib.rs, crates/hst-base/src/net.rs, crates/hst-base/src/net/thread.rs, crates/hst-base/src/net/tests.rs, crates/hst-base/src/seats.rs, crates/hst-base/src/web.rs, crates/hst-play/src/play/touch_pad.rs, crates/hst-play/src/play/legend.rs, crates/hst/src/main.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/**
- [ ] **C52a** Remove chat from the menus and touch controls: the lobby's chat (speech bubble) button, its touch pad button, legend hint, the chat settings row and every main_menu use of hst-base chat (osk hooks, chat draw/events). Old settings.txt with chat = on must still load. Check: tools/check.sh -p hst -p hst-play; --shot lobby shows no bubble. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst-play/src/play/legend.rs, crates/hst/src/main.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/**
- [ ] **C52b** Remove chat from hst-base once the menus no longer use it: delete chat.rs, its lib.rs export, chat net messages and handlers in net/thread/seats/web and their tests. Check: tools/check.sh -p hst-base -p hst; grep -rniw chat crates finds nothing left. | files: crates/hst-base/src/chat.rs, crates/hst-base/src/lib.rs, crates/hst-base/src/net.rs, crates/hst-base/src/net/thread.rs, crates/hst-base/src/net/tests.rs, crates/hst-base/src/seats.rs, crates/hst-base/src/web.rs | after: C52a
- [ ] **T38** (follow-up, critical) make the test `play::main_menu::drop_in::tests::join_and_hand_back_over_the_pause` robust: it failed under load in F90's merge gate and passed alone. Find what it races (wall-clock time, shared ports or files, other processes) and remove that, rather than widening a timeout (filed 2026-12-05) | test: play::main_menu::drop_in::tests::join_and_hand_back_over_the_pause
- [ ] **T39** (follow-up, critical) make the test `play::main_menu::pause::tests::reassign_in_a_match` robust: it failed under load in F90's merge gate and passed alone. Find what it races (wall-clock time, shared ports or files, other processes) and remove that, rather than widening a timeout (filed 2026-12-05) | test: play::main_menu::pause::tests::reassign_in_a_match
- [ ] **B950** (follow-up, high) Find a lobby with Online on doesn't show the open lobbies: on iPhone (build 2.0.1) the Find a lobby page shows the player's own hosted lobby (roster cards, code S4AK, 'Online, joinable') under the 'Find a lobby' title instead of the list of lobbies to join. Find a lobby must always open the lobby list (Screen::Lobbies), Online on or off; hosting your own lobby must not replace it. Screenshot: context/notes/uploads/20261205-211110-IMG_6987.PNG. Check: a main_menu test that turns Online on (hosting), opens Find a lobby from the clubhouse and asserts the lobby list shows the found lobbies; --shot of that state. | files: crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/hosts.rs, crates/hst/src/play/main_menu/step_sys.rs, crates/hst/src/play/main_menu.rs
- [ ] **B946** Tournament: after a match the result screen offers Rematch; it should offer Next Match (the cup's next match), and never Rematch while a cup is on. Check: a test on the result screen's choices in a tournament match. | files: crates/hst-play/src/play/match_stats/next.rs, crates/hst/src/play/main_menu/home_flow.rs
- [ ] **F89** Redo the trophy icon: the current drawn trophy looks poor. Draw a cleaner cup (bowl, two handles, stem, base) that reads at small sizes. Check: --shot of every screen that draws it, before/after in the journal. | files: crates/hst/src/play/main_menu/arena.rs
- [ ] **B945** Spamming emotes in the online lobby restarts them: a new emote must wait until the current one has finished, as in a match. Check: a test that a second flick during an emote is ignored (or queued) until it ends. | files: crates/hst/src/play/main_menu/plate_emote.rs, crates/hst/src/play/main_menu/previews.rs
- [ ] **B944** Instant replays cull the umpire stand, so the umpire floats in the air. Never cull the umpire stand while a replay plays (it goes with the umpire). Check: a test that the stand stays visible through a replay camera, plus a --shot of a replay. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-base/src/cull.rs
- [ ] **B943** Lob sound keeps going after a lob is hit following a fault: it repeats and plays oddly. Make the lob cue play once per lob and stop when the point ends or a new serve starts. Check: a test that a lob after a fault fires the cue once and nothing after the point ends. | files: crates/hst-play/src/play/smash_marker.rs, crates/hst-base/src/audio.rs
- [ ] **F87** Online mode pages flow like offline: with Online on, a mode tile (Daily, Gauntlet, Challenge, Local, Tournament) opens its options page first, as it does offline; the lobby roster with the invite code, seats and join bars shows only once players reach character select. On those pages, the who's-playing chip on the title band says 'Joinable: CODE' (the session's code) instead of 'Just me' / 'Online'. Check: tests that Online + each mode tile lands on its options page, not the lobby roster, and that the chip shows the code when Online is on. | files: crates/hst/src/play/main_menu/clubhouse/**, crates/hst/src/play/main_menu/online/mode_menu.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/daily_challenge/page.rs, crates/hst/src/play/main_menu/daily_challenge/duo.rs
- [ ] **F88** Build the option a person approves on concept K20's page: The new home menu lost the player name and the online settings (they used to be reachable from the old Online menu, online/settings.rs). Sketch 2-3 ways to bring them back on the home screen: e.g. a profile chip in a corner (name, flag, tap to edit) plus an Online settings row/link, an Online settings section inside Settings, or a profile card above the list. Mock each at phone and widescreen; recommend one. Keep it in step with F85's name prompt (one place to edit the name). | files: crates/hst/src/play/main_menu/home.rs, crates/hst/src/play/main_menu/online/settings.rs, crates/hst/src/play/main_menu/names.rs — approved (https://claude.ai/artifact/GDWS4HvbZ1B2dch3YRNHmf): A · Name chip in the top bar
- [ ] **F85** Daily challenge name: when the player's name is still the default 'Player', ask them to set a name (on-screen keyboard/typing) before their run goes on the leaderboard, and let them change it any time from the Daily page; the new name is saved and used for later posts (a re-post replaces their entry, same id). Check: a test that a default name prompts and a changed name is what gets posted. | files: crates/hst/src/play/main_menu/daily_challenge.rs, crates/hst/src/play/main_menu/daily_challenge/page.rs, crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/names.rs
- [ ] **F84** Daily challenge: winning every tier opens a celebration screen (trophy, confetti, the run's results: tiers, games won/lost, rank on today's board) instead of dropping back to the main menu; from it go to the leaderboard or the menu. Lays out at any aspect ratio. Check: a test that finishing the last tier goes to the celebration screen, not the main menu. | files: crates/hst/src/play/main_menu/daily_challenge/results.rs, crates/hst/src/play/main_menu/daily_challenge/page.rs, crates/hst/src/play/main_menu/daily_challenge/draw.rs, crates/hst/src/play/main_menu/home_flow.rs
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
