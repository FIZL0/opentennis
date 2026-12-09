# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1025a** (follow-up, high) Instant replay's post-point ends on a black frame before the cut-away 0x66 on iPhone (B1025's report context/bug-reports/20261209-042054/): check cutaway_dissolve's held frame copy on iOS/Metal (is the copy pass drawn before it is held?), fix it, and check on the phone. B1025 could not check it without a device. | files: crates/hst-play/src/play/cutaway_dissolve.rs
- [ ] **B1026** Court shadows flicker under the court (user, iPhone 2026-12-09, build 2.3.0 10f5ccf): on the court the user calls the 'love tennis' court - the bug report's match was court mod gag_c17_shadows on stage 4 (context/bug-reports/20261209-042054/, hst-log.txt line 943; the previous match was disc court 4), settings shadows=low, fewer_shadows=on, render_scale 67, msaa 2x. Something below/under the court surface flickers like shadow acne or z-fighting. Reproduce with the same court and settings (desktop + iOS if needed), find whether it is shadow-map acne/cascade swapping or two coplanar court-mod meshes fighting, fix and check by eye in a short capture. | files: crates/hst-base/src/court_mod.rs, crates/hst-base/src/shadow*.rs, crates/hst-play/src/stage.rs
- [ ] **F110** Edit Touch Layout works from Settings > Touch Controls outside a match too, not only from the pause menu in a match. Today the row is locked ('In match') unless touch_pad::in_match() && shown(). Outside a match, Edit opens the editor over the menu backdrop (or a still court view) with the stick and buttons drawn, same drag/size/Reset/Done as in a match; Done saves to settings and returns to the Touch Controls page, Back undoes unsaved moves. Drop the locked help text. Check: options test that TouchEdit isn't locked on a touch screen with no match; a --shot of the editor opened from the menu on a phone-sized window; in-match editing from pause still works. | files: crates/hst/src/play/main_menu/options.rs, crates/hst/src/play/main_menu/pause.rs, crates/hst/src/play/main_menu.rs, crates/hst-play/src/play/touch_pad.rs
### Netplay and mobile (user 2026-10-09: right after the bugs/priority list, in this order)

### Match basics

### Shots

### Players

### AI

### Match

### Presentation

### Confirmations

### Follow-ups

- [ ] **B1034** (follow-up, normal) Instant replay: the server's celebration voice plays twice (user 2026-12-09, follow-up of B1025): once live and again in the replay's post-point, or twice within the replay. Compare the replay's sound cues (reaction voices, crowd) with the original's □ replay on PCSX2 slot 4 and play each cue as the original does. Presentation only: no sim RNG or match timing change. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/reaction_voices.rs
- [ ] **B1035** (follow-up, normal) Instant replay starts too soon after the point (user 2026-12-09, follow-up of B1025): measure the original's delay from the point's end to its own replay start on PCSX2 slot 5 (the bot match), and match it. B1025's capture of an asked □ replay on slot 4: post-point began v8050, its cut-away 0x66 at 8085, the replay began at 8097 after □. Presentation only. | files: crates/hst-play/src/play/instant_replay.rs
- [ ] **B1036** (follow-up, normal) Instant replay cuts the post-point's voice lines off mid-line when it ends (user 2026-12-09, context/bug-reports/20261209-043613/hst-log.txt lines 4703-4725: cut-away 0x68 at 04:36:04.58, replay ended ~1.9 s later): let them finish the way the original does (hold the replay's end, or let them play on into live play; compare with PCSX2). Presentation only. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/reaction_voices.rs
### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
