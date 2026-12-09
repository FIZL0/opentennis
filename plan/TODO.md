# TODO — open tasks, in order

Rules: `PLAN.md`. Finished tasks move to `plan/DONE.md` (`agent-runner plan tick <ID>`).

Each line ends in fields: `| files:` the files it touches (mode d keeps running tasks apart by them) · `| after:` ids done first · `| test:` tests · `| journal:` dir under `research/journal/`. Add with `agent-runner plan add P "text" --files a,b --after X`. Tests: hst-sim,
hst-data and hst-oracle in the crate's `tests/`; hst-base, hst-play and hst in-module (`#[cfg(test)]`), no `tests/` dir. Fixtures in `fixtures/` (`match_s05.bin` slot-5 bot match, `round1.bin` doubles,
`new_recording.bin` dives/smashes/collisions).

### Next (user priorities, in order)

- [ ] **B1028** (follow-up, critical) Instant replay changes the match score (user bug report 2026-12-09, iOS build 2.3.0 10f5ccf, context/bug-reports/20261209-042616/hst-log.txt lines 1700-1790, recordings/ for HST_REPLAY). Live point 3 ended team 1, score [3,0]; replay 3 (912 ticks) then re-ran a DIFFERENT rally that team 2 won ('point: team 2 ... [2,1]' at 04:25:48), and the match carried on from that: the next live point logged [2,2], so team 1's point was lost (40-0 became 30-15). The user saw the replay's cameras miss the action because it showed a rally that never happened. Suspects: B989 (rand no longer restored at replay start, so the re-sim diverges) and/or the live state not restored after the replay. Fix so the replay re-runs exactly the live point (per-tick state hash equal to the live recording) and the live match resumes untouched; regression test: a replay after a point leaves score and state hash as they were, and its re-run point ends with the same winner; keep B989's next-point seeds matching the original. Replay the bug recording to confirm. | files: crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/snapshot.rs, crates/hst-play/src/play.rs
- [ ] **P148** (follow-up, high) In-match stutter on iPhone after unpausing (user 2026-12-09, build 2.3.0 10f5ccf, phone cold, thermal nominal; context/bug-reports/20261209-042436/hst-log.txt lines 1371-1615). Before the pause, play held a clean 60 (slowest frame ~18 ms, 1% low 56 fps, 144-199 s). After unpausing (~276 s) every 5 s window had a dropped frame (33-41 ms), 1% low 35-40 fps and frame sd 1.1-1.8, until the log ends at 306 s. prep went 0.2-0.5 -> 0.9-1.8 ms and enc 0.47 -> 0.9-1.2 ms, the GPU stayed ~5 ms, and memory rose 20 MB at 279 s. Find what the pause/unpause leaves running or rebuilt (pause menu entities or camera still alive, render targets, pipeline or shader recompiles, culling state), fix it, and show with a pause -> unpause frame log on desktop (and iOS if needed) that post-unpause frame times match pre-pause. No sim or match-timing change. | files: crates/hst-play/src/play.rs, crates/hst-play/src/mode.rs, crates/hst-play/src/play/front_end.rs, crates/hst/src/play/menu.rs
- [ ] **B1027** Change-ends camera (user, iPhone 2026-12-09, build 2.3.0 10f5ccf): the smooth camera move while the players change sides breaks with the follow camera (alternate camera, 'alternate camera on' in context/bug-reports/20261209-042054/hst-log.txt line 1118) - it jumps instead of gliding; check the other camera choices too. Reproduce on desktop with the follow camera on through a change of ends, make the move glide as it does with the default camera, check by eye in a short capture. Presentation only: no sim RNG or match timing change. | files: crates/hst-play/src/play/change_ends.rs, crates/hst-play/src/play/alt_camera.rs, crates/hst-play/src/play/own_camera.rs
- [ ] **B1026** Court shadows flicker under the court (user, iPhone 2026-12-09, build 2.3.0 10f5ccf): on the court the user calls the 'love tennis' court - the bug report's match was court mod gag_c17_shadows on stage 4 (context/bug-reports/20261209-042054/, hst-log.txt line 943; the previous match was disc court 4), settings shadows=low, fewer_shadows=on, render_scale 67, msaa 2x. Something below/under the court surface flickers like shadow acne or z-fighting. Reproduce with the same court and settings (desktop + iOS if needed), find whether it is shadow-map acne/cascade swapping or two coplanar court-mod meshes fighting, fix and check by eye in a short capture. | files: crates/hst-base/src/court_mod.rs, crates/hst-base/src/shadow*.rs, crates/hst-play/src/stage.rs — Confirmed: 'Love Tennis Training Crt' is the court mod gag_c17_shadows (its store name).
- [ ] **B1025** (follow-up, high) Instant replay still broken on iPhone after B1022 (user bug report 2026-12-09, build 2.3.0 10f5ccf, iOS; files in context/bug-reports/20261209-042054/, hst-log.txt lines 1154-1180, recordings/ replay with HST_REPLAY). Replay 1 (822 ticks) ran only ~7.9 s wall: camera 0x6 -> 0x1d after 1.3 s -> 0x6 after 0.33 s, then close-up 0x38 held just 0.37 s before still shot 0x53, so the winning shot's slow motion was lost again (original: close-up slowed ~1.4-1.95 s); a 105 ms stall right at replay start (game stall: update 105.4 ms) likely banks clock like B1022's skip frame did. User also saw snap camera changes with very fast camera moves, and the replay's post-point ended on a black frame before the cut-away (0x66) - check cutaway_dissolve's held frame copy on iOS/Metal. Fix: replay the recording, make pacing robust to any long frame during the replay (not just the skip's last tick), no sub-0.5 s camera hops the original lacks, no black frame; check by eye vs PCSX2 slot 5 and a feel.rs test with a long frame mid-replay. Presentation only: no sim RNG or match timing change. | files: crates/hst-play/src/play/replay_pace.rs, crates/hst-play/src/play/instant_replay.rs, crates/hst-play/src/play/replay_camera.rs, crates/hst-play/src/play/replay_camera/feel.rs, crates/hst-play/src/play/cutaway_dissolve.rs — User 2026-12-09 adds: in the replay the server's celebration sound plays twice (once live, once again in the replay's post-point? or twice within the replay - check reaction_voices / the replay's sound cues against the original), and the replay seems to start too quickly after the point (compare the delay from point end to replay start with PCSX2 slot 5).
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

### Stretch

### Lowest priority (user 2026-10-07: creatures, NPCs, ball-hit obstacles after everything else)

Done tasks: one line each in `plan/REFERENCE.md` *Done*, full text in `plan/DONE.md`.

### Polish (at the end, user 2026-10-08)
