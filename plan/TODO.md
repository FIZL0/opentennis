# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B934** Select (offline, Just me, Singles): after switching hands (Select) and then moving 1P's cursor onto the computer player's (2P) card, 2P's 3D preview and text go stale. 2P's cursor sits on Random '?' but the 3D model, name and stats show Sonia ('Sonia Big Server', COM - Tier IV), with the costume pill 'Random' and 'Hand ?'. The preview must follow the hovered pick: Random shows the Random card/'?' look and Random's text, a character shows that character with its hand and costume. Bug report with a recording: context/notes/uploads/20261205-011844-bug-report-20261205-061836.zip (build 2.0.0 dc48082, about.txt + .hstrec); screenshot context/notes/uploads/20261205-011832-image.png. Check: a menu test that does a hand swap then moves a CPU seat onto Random and onto a character: its preview character/name/hand match the hovered pick; replay the recording to confirm. | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/previews.rs | test: roster
- [ ] **B933** Clubhouse page titles and Back from Continue. (1) Back out of the Continue screen (and out of a lobby opened from it) zooms back into the Continue tile on the Clubhouse, as Back does for the other tiles (F47 zoom, club_chose), not to another tile or a cut. (2) A page's top left shows only the name of the Clubhouse tile that opened it (e.g. 'Continue', 'Match', 'Tournament'). Drop what sits beside or under it: the 'Unfinished match 0-1 30-15 CPU to serve' chip, the 'From the save / Back' pill, and 'Online lobby' in place of the tile name. The save's score can stay where the Resume button and match strip show it. Check: menu tests: Back from Continue lands with the Continue tile chosen and the zoom running; a --shot of a resumed lobby opened from Continue shows only 'Continue' top left. | files: crates/hst/src/play/main_menu/continue_screen.rs, crates/hst/src/play/main_menu/online/lobby.rs, crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/clubhouse.rs | after: B931 | test: continue
- [ ] **B932** Resuming a saved match in an online lobby ('Continue' lobby, Resume button): 1P's card shows 'Press to join' but 1P can't rejoin its seat, and the saved players can't be changed. Seen: Doubles save, 1P empty, 2P-4P Computer showing Random '?' cards with Hand ? (the saved characters aren't shown either). New: the seats open filled with the save's players (their characters, costumes, hands, CPU tiers). The machine's pad rejoins 1P with ✕ ('Press to join' works). Any seat may change its character, costume and hand or swap human/CPU before Resume; the score, court, umpire and rules stay the save's. Check: online menu tests: open a doubles save in the lobby → seats show the saved characters, ✕ from the pad takes 1P, changing 2P's character before Resume plays the save with the new character at the saved score. | files: crates/hst/src/play/main_menu/online/open.rs, crates/hst/src/play/main_menu/online.rs, crates/hst/src/play/main_menu/continue_screen.rs | test: online
- [ ] **B931** Continue tile always opens the Continue screen (the list of saved matches to pick from), whatever the save count and whether Online is on. Today it can skip the list and drop straight into a resumed match lobby (seen with Online on: 'Continue' lobby, 'Unfinished match 0-1 30-15'). Check: menu tests: Continue with 1 save and with several, Online off and on, opens the Continue list first; picking a save there goes on as today. | files: crates/hst/src/play/main_menu/continue_screen.rs, crates/hst/src/play/main_menu/clubhouse.rs, crates/hst/src/play/main_menu/home.rs | test: continue
- [ ] **B930** Online Tournament from the Clubhouse (Online on): two popups stack up. First the cup's Singles/Doubles/Back popup (cup_format.rs, 'The matches the cup plays'), then right after it the lobby's 'Team up' mode popup (team.rs: Gauntlet/Challenge/Daily challenge/Tournament/Singles/Cancel) comes up as well. The user calls it broken. Show only one popup: the format pick, in the one shared popup look (popup_focus.rs). After Singles or Doubles you land in the lobby's cup with no second popup. The Team up popup opens only when the host picks Mode (△) in the lobby. Its 'Singles' row reads like a format, not a mode: name it for what it does (plain match). Check: online menu test: Clubhouse Tournament with Online on → one popup → pick Doubles → lobby cup, no Team up popup open; a --shot of each popup looks right at 16:9 and a phone aspect. | files: crates/hst/src/play/main_menu/online/cup_format.rs, crates/hst/src/play/main_menu/online/team.rs, crates/hst/src/play/main_menu/online/popup_focus.rs, crates/hst/src/play/main_menu/online.rs | test: online
- [ ] **B929** Online lobbies: keep the same lobby while the Clubhouse's Online toggle is on. Today ○ out of a lobby leaves it unless 'Keep open' is picked (B908), so every new online tile makes a fresh lobby and shows 'Connecting to the relay: friends can't join yet' again. New: ○ out of an online lobby or its select always keeps it (B908's keep_lobby path: home, lobby and network open, stepped away), with no prompt. Any online tile reopens it (reopen_kept). The lobby is left only when the Online toggle is switched off (with a Leave/Cancel ask when other humans are in it) or the game quits. Remove the leave prompt's 'Keep open' row and its text (arrange.rs KEEP_OPEN_ROWS, draw.rs). Also: 1P can't press ○ while a computer player sits in a seat and 1P's own seat is empty ('Press to join'): ○ must always back out, whoever is seated. Check: online menu tests: ○ out keeps the lobby (same code, no new relay connect), a second online tile reopens it, the toggle off leaves (asks with another human in), ○ works with a CPU seated and 1P empty; the legend says Back there, not Leave. | files: crates/hst/src/play/main_menu/online/arrange.rs, crates/hst/src/play/main_menu/online/kept.rs, crates/hst/src/play/main_menu/online/draw.rs, crates/hst/src/play/main_menu/clubhouse/switch.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/legend.rs | after: B927 | test: online
- [ ] **B927** Roster (character select): stop showing the pad's Start button as if it starts the match. Start still opens the name picker there and that stays. Find every roster hint that shows Start or its glyph and could read as starting the match, at least the card's naming hint (roster.rs: naming, the Start glyph by the name) and the legend entries for the select (legend.rs). Make each say it changes the name (e.g. 'Start Name'), or remove it. Leave the online lobby host's Start, which really starts the match. Check: the legend test still matches what is handled, and a --shot of the select shows no bare Start. | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/legend.rs | test: legend
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **B896** (follow-up, normal) Reply on GitHub issue 4 (players invisible on Adreno 740) once a release with B895 is out: ask the reporter to delete debug.txt and confirm the players show; close it when they do | files: research/journal/2026-12-03-b895-adreno-uniform-skins/README-FINAL.md | after: B895 — v2.0.0 is out and includes B895 BLOCKED: Waiting on the GitHub reporter to confirm players show in v2.0.0; close issue 4 when they do (asked 2026-12-05 00:46)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
