# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [~] **R28** (spare) Use spare limit: research one proposal for a yes or no, with the Claude usage left before the weekly reset. Check: one findings page that ends in one DECIDE with a recommendation. | files: docs/spare/** BLOCKED: DECIDE: Close the stuck phone character-select task (tap an open card to add a CPU), whose fix already landed? https://claude.ai/artifact/MwSrYVU1KPQrH3knAcfb23 (asked 2026-12-21 17:43)
- [~] **F148** Build the option a person approves on concept K34's page: Character select: one shared roster grid for all four players (SvR 2010 / HCTP style) | files: crates/hst/src/play/main_menu/roster.rs, crates/hst/src/play/main_menu/roster/** BLOCKED: waiting for your OK on /concept/K34 (asked 2026-12-14 00:04)
- [~] **T167** Agents test iOS work on the iOS Simulator (Xcode on the MacBook Air, ssh mba) instead of the user's iPhone 15 Pro, unless the check really needs the device (signing/install, GPU perf, controller). User rule 2026-12-12. Add that rule to AGENT.md (Ports or Never), plus a GUIDE.md how-to for building, installing and screenshotting the iOS build on the sim from this box. Check: AGENT.md has the line and the how-to works end to end with the mba online. | files: AGENT.md, plan/GUIDE.md, tools/** — you said, on BLOCKED Open the MacBook Air's lid or plug it in, so agents can test on its iPhone simulator: do this instead: User 2026-12-12: the iOS Simulator runs on this machine (omarchy-desktop), not the MacBook Air. Rework the rule (AGENT.md), the GUIDE.md iOS Simulator how-to and tools/ios-sim.sh to run the simulator locally instead of over ssh mba; find what simulator this box has before changing anything, and drop the Mac-sleep notes. Then verify end to end here: a screenshot of the game's own screen. BLOCKED: BLOCKED: Open the MacBook Air's lid or plug it in, so agents can test on its iPhone simulator — The game's own screen on the desktop's iOS Simulator waits on the fix for its Metal host crash (B1153) — back for you: B1153 landed (asked 2026-12-30 00:03)
- [~] **B1093a1** Check on a phone (iOS or Android) that the first point, first smash…: the rest of B1093a | files: crates/hst-play/src/play/touch_pad.rs, crates/hst-play/src/play/ceremony.rs, crates/hst-base/src/mid_match_load.rs BLOCKED: shelved: Done and committed on task/B1093a1 (reproduced and fixed on desktop with the touch pad on); the gate only fails on F135's clippy lint (touch_back_tests.rs:69): waits on F135 (asked 2026-12-10 17:21)
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [~] **F117** (follow-up, normal) Net-lob defence for the bot playstyles: a bot that comes in at the net chases lobs (concept/human-bot, after F112). A lob over its head reads as no meet and it stands still at the net, so the stock CPU lobs it every time (Serve-and-volley Ace 18–170 in 12 matches). Read a ball that will pass over its reach before bouncing, turn and run back to meet it after the bounce (or smash it when it can reach); a first try in F112 that only moved it toward the post-bounce meet spot didn't help (hands still wait for a volley at the contact line). Check: Serve-and-volley Ace wins at least 40% of its points against the stock CPU over 12 seeded matches; the other styles don't lose ground. Concept: code only on concept/human-bot. | files: crates/hst-sim/src/bot/**, crates/hst-play/tests/bot_style.rs | after: F112 | test: bot_ BLOCKED: Play a Serve-and-volley Human-like CPU on concept/human-bot and lob it: it now runs back. First push the branch from the main checkout and pick wip/F117-doubles-reset onto it (asked 2026-12-14 22:18)
- [~] **F137** (follow-up, normal) Drop the Classic touch layout (the diamond of face buttons) entirely, decided by the user 2026-12-10: Standard (the curve) becomes the only on-screen pad layout with no setting to go back. Remove the Touch Layout row from Settings > Touch Controls (options.rs TouchLayout: label, help text, Standard/Classic words), the touch_classic setting, the touch_pad::CLASSIC flag and Layout::of's classic branch, and the tests' classic loops. An old settings.txt line touch_layout = classic is read and ignored (loads as Standard) and is no longer written. The browser pad (web/touch.js) is not part of this task. | files: crates/hst-play/src/play/touch_pad.rs, crates/hst/src/play/main_menu.rs, crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/step_sys.rs | after: F133a | test: touch_pad BLOCKED: (after B1093a1) Done and committed on task/B1093a1; the gate only fails on F135's clippy lint (touch_back_tests.rs:69): waits on F135
- [ ] **V11a1** Release 2.5.0: the rest of V11: the rest of V11a — cancelled after 1 min: its work is on wip/V11a1, go on from there | after: all | held: yes | moved: yes
- [~] **F149** (follow-up, normal) Human-like computer partners in doubles: run for a return-of-serve lob over the net partner that bounces high and deep, instead of letting it drop because the run model says it is just out of reach (F112b journal: all 15 such lobs beside an idle person dropped) | files: crates/hst-sim/src/bot/partner.rs, crates/hst-play/tests/bot_doubles_switch.rs | after: F112b BLOCKED: Code is on local branch concept/human-bot-f149 (9972c0e7), not pushed, to merge into concept/human-bot (checked out in s1). Two chaotic count checks miss by one: bot_doubles_rally idle run 19/20 rally balls, bot_doubles_switch stock wide 2/3; the old code also fails 3 of 6 seed offsets. Unblocks: decide to assert over several seeds or lower those thresholds, then merge the branch. (asked 2026-12-14 23:28)
- [ ] **B1177** (follow-up, normal) tools/ios-sim.sh all misses the simulator's Metal host crash on newer x86sim builds: the 'was lost' line is no longer in the game log but in the device's data/var/log/x86sim-exit/opentennis.<pid>.log. Make all read that too and fail on it | files: tools/ios-sim.sh | after: B1153 — x86sim builds from 0.18.0-48 on write the exit log there; for logs newer than the launch, all exits 1. Check: with a new exit log in that folder, tools/ios-sim.sh all exits 1.
- [~] **T172** (follow-up, low) Run the check B1093 (In-match stutter on the first smash) skipped: On a real Android phone, play a match through: no stutter in play (why a person: no Android phone is reachable from here; the x86 emulator runs the game at 9-14 FPS on software GL, so it can't show a hitch, and it kept being killed; iPhone 15 Pro passed in T171). Try it with every machine you can reach (~/.claude/ACCESS.md, ~/.ssh/config, agent-runner hosts: NAS, Mac, simulator, VM); only what needs hands on a real device goes to a person, with why. Check: On a real Android phone, play a match through: no stutter in play (why a person: no Android phone is reachable from here; the x86 emulator runs the game at 9-14 FPS on software GL, so it can't show a hitch, and it kept being killed; iPhone 15 Pro passed in T171) | after: B1093 BLOCKED: CONFIRM: Play one doubles match on an Android phone and say if it ever hitches; no phone is reachable here (asked 2026-12-27 21:20) BLOCKED: CONFIRM: Please play one doubles match on an Android phone. Did the game ever stutter or freeze during it? [No stutter (recommended) / Yes, it stuttered / I can't test it right now] (asked 2026-12-27 21:38)
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
