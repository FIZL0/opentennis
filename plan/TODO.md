# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1068** Pause menu: only the player who paused controls it, for the whole pause (user 2026-12-09: today other players take over after F108's half-second guard). The menu's own pointing hand is drawn in the pauser's colour (1P pink, 2P orange, 3P blue, 4P green); drop the second hand and the 'P2 paused' pill over the dialog; the top bar's 'Paused' becomes 'P2 paused' in that colour. Other seats' presses (pads, and keyboard/pointer when they belong to another seat) do nothing while paused; online the same seat lock. One person in the match: unchanged ('Paused', plain hand). Check: test that a non-pauser's ✕/up/down after 1 s don't move or choose; --shot with HST_PAUSE_BY=2 shows the orange hand and 'P2 paused' top left, no pill | files: crates/hst/src/play/menu.rs, crates/hst/src/play/menu/pauser.rs | test: pauser
- [ ] **B1067** Joining a player mid-match while the alternate camera is on breaks the camera (user 2026-12-09): 1P vs CPU on the alternate camera, a 2P joins, and the screen splits but both halves show 1P's view, and Select no longer returns to the original camera (screenshot context/notes/uploads/20261209-162712-image.png). Fix: whenever the set of humans changes mid-match (a player joins or leaves), drop the alternate camera and any split and go back to the original shared camera; Select works from there as at match start. Check: a test in split_view.rs that starts 1P on the alternate camera, adds a 2P mid-match, and asserts the shared camera is back with no split, then Select splits with each half behind its own human | files: crates/hst-play/src/play/split_view.rs, crates/hst-play/src/play/alt_camera.rs, crates/hst-play/src/play.rs
- [~] **F125** Build the option a person approves on concept K29's page: Pause screen shows match conditions: court banner (gold name, cyan surface, speed/bounce meters) and chips for every non-default rule (shot markers off, handicap, Offbeat rules) | files: crates/hst/src/play/menu.rs, crates/hst/src/play/menu/rules_tab.rs, crates/hst/src/play/main_menu/court_picker.rs BLOCKED: waiting for your OK on https://claude.ai/artifact/Db166UdFcQvNxdoBuPsmtB (asked 2026-12-09 16:23)
- [ ] **F124** Player cards on the local Ready to play? screen and character select (F31/F31b card carry): a tap, a click or ✕ on a player's card now selects that player and opens their character pick, so they can choose a new character (today it picks the card up to move it). Moving cards between slots is by drag only (mouse or touch: press, drag past a few px, drop on the slot to swap, as on the controllers screen, assign_drag.rs). Check: a test in pointer/tests.rs that a tap on a card re-opens that player's pick and a drag swaps two slots; key/pad ✕ on a card re-opens the pick. | files: crates/hst/src/play/main_menu/card_carry.rs, crates/hst/src/play/main_menu/menu_chars_step.rs, crates/hst/src/play/main_menu/pointer.rs, crates/hst/src/play/main_menu/pointer/tests.rs | test: pointer
- [ ] **F123** Hint viewer in Options (user 2026-12-09): an Options row 'Loading hints' opens a page that shows the disc's 38 loading hints (MENU/WALL/WALLnn.XB0, the same images and texture-pack lookup the loading screen uses, so the HD pack's upscales show) one at a time on the loading screen's white pane, left/right (pad, keys, mouse, touch swipe) to page through, 'n / 38' under it, back returns to Options. All 38 browsable, seen or not; viewing marks nothing seen. Any aspect ratio, scaled uniformly. Check: --shot of the page at 16:9 and 4:3 with and without the HD pack; a unit test that paging wraps 1..38. | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/hints_page.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/loading.rs | after: F121 | test: hints_page | ui: yes
- [~] **F112** Human-like CPU revival, concept round 3 (concept K15 option A, concept/human-bot; user 2026-12-08 brought it back after the 2026-12-03 drop): merge main into concept/human-bot (1000+ commits behind), then fix positioning, which the user says looks like running almost at random. Give the bot playstyles that set where it stands: Baseliner (recovers behind the baseline middle, rarely comes in), Serve-and-volley / net rusher (follows serve and approach shots to a proper net spot, splits there), All-court (baseline by default, comes in behind a deep or short-forcing ball), Counterpuncher (deep and central, gets everything back). Each style has a home spot per phase (serving, returning, rally, at net) that bisects the opponent's possible angles from where they are hitting. After every shot the bot heads back to its home spot, and it only leaves for the ball once its eyes have a read. No drifting toward noisy early guesses: the read error may change where it runs to, never send it wandering; memory may only nudge the home spot. Pick the style from the character (or a sensible default per character) and show it on the computer player's card at character select. Check: a headless test runs matches per style and asserts the bot sits near its home spot at each opponent contact (median distance under a threshold), baseliners stay deep and net rushers reach the net after approaching, and distance run per point is no more than about 1.3x the stock CPU's; journal the numbers. Concept: code only on concept/human-bot, the task branch carries just the journal and plan; end --blocked waiting on the user to play it. Stock CPU and the replay tests stay exact. | files: crates/hst-sim/src/bot/**, crates/hst-sim/tests/bot_*.rs, crates/hst/src/play/main_menu/brain.rs, crates/hst/src/play/main_menu/roster.rs | test: bot_ BLOCKED: concept round 3 on concept/human-bot: waiting on the user (asked 2026-12-09 02:37)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **F117** (follow-up, normal) Net-lob defence for the bot playstyles: a bot that comes in at the net chases lobs (concept/human-bot, after F112). A lob over its head reads as no meet and it stands still at the net, so the stock CPU lobs it every time (Serve-and-volley Ace 18–170 in 12 matches). Read a ball that will pass over its reach before bouncing, turn and run back to meet it after the bounce (or smash it when it can reach); a first try in F112 that only moved it toward the post-bounce meet spot didn't help (hands still wait for a volley at the contact line). Check: Serve-and-volley Ace wins at least 40% of its points against the stock CPU over 12 seeded matches; the other styles don't lose ground. Concept: code only on concept/human-bot. | files: crates/hst-sim/src/bot/**, crates/hst-play/tests/bot_style.rs | after: F112 | test: bot_
- [ ] **B1066** (follow-up, normal) Post-point cut-aways on mod courts: a live cut-away camera after a point (not the replay) can sit behind a set piece and hide the players (seen on gag_c16_tvstudio, seed 1234 all-CPU singles, an orange set piece fills the view at the 'Space Replay' hint). Reuse B1062's replay sight check (replay_camera/sight.rs: eye in the court plan, eye->players line clear of opaque court triangles) to skip or swap a blocked cut-away; stock courts unchanged, no sim RNG use. | files: crates/hst-play/src/play/cutaway.rs, crates/hst-play/src/play/replay_camera/sight.rs | after: B1062
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
